//! Solo el proceso de diagnóstico abre el lápiz. El servicio comunica si
//! está habilitado para la aplicación activa, sin recibir las coordenadas.
use std::{
    fs::File,
    io::{self, Read, Write},
    os::{fd::AsRawFd, unix::net::UnixStream},
    process::{Child, ChildStdout, Command, Stdio},
};
use wacom_deck_core::lang::tr;
use wacom_deck_core::{
    pen::PenReport,
    profiles::{Profiles, Settings},
    usb,
};

#[repr(C)]
struct PollFd {
    fd: i32,
    events: i16,
    revents: i16,
}

unsafe extern "C" {
    fn poll(fds: *mut PollFd, count: usize, timeout: i32) -> i32;
}

pub enum Event {
    Enabled(bool),
    Sample(PenReport),
}

pub struct Monitor {
    control: Option<(Child, ChildStdout)>,
    device: Option<File>,
    pub source: wacom_deck_core::model::Device,
    enabled: Option<bool>,
    fallback: bool,
    open: fn() -> Result<(File, wacom_deck_core::model::Device), String>,
}

// Consumir el mismo JSON que el panel. El filtro omite actualizaciones del
// pad que no cambian el permiso del monitor, incluso durante giros rápidos.
fn settings_stream(mut stream: impl Read + Send + 'static) -> Result<(Child, ChildStdout), String> {
    let filter = r#"
        foreach ((., inputs) | .settings.pen.enabled) as $enabled
            ({last:"initial"}; {prev:.last, last:$enabled};
             select(.last != .prev) |
             if .last == false then 0 elif .last == true then 1 else 2 end)
    "#;
    // Una tubería garantiza que jq recibe EOF también al cerrar Quickshell.
    let mut child = Command::new("jq")
        .args(["--unbuffered", "-r", filter])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    let mut input = child.stdin.take().unwrap();
    std::thread::spawn(move || {
        // io::copy usaría splice, que retiene la tubería mientras espera más
        // estado. jq no podría leer el anterior ni terminar al cerrarse.
        let mut data = [0; 4096];
        while let Ok(n @ 1..) = stream.read(&mut data) {
            if input.write_all(&data[..n]).is_err() {
                return;
            }
        }
    });
    let output = child.stdout.take().unwrap();
    Ok((child, output))
}

impl Monitor {
    pub fn new() -> Result<Self, String> {
        let path = Profiles::settings_path(&wacom_deck_core::profile_dir()?);
        let socket = wacom_deck_core::socket_path()
            .ok()
            .and_then(|p| UnixStream::connect(p).ok());
        let control = socket.map(settings_stream).transpose()?;
        let fallback = match Settings::load(&path) {
            Ok(settings) => settings.pen_enabled,
            Err(e) if control.is_none() => return Err(e),
            Err(_) => false, // El servicio mantiene el último estado válido.
        };
        Ok(Self {
            control,
            device: None,
            source: Default::default(),
            enabled: None,
            fallback,
            open: || usb::open_pad().map(|(_, file, device)| (file, device)),
        })
    }

    fn set_enabled(&mut self, enabled: bool) -> Result<Option<Event>, String> {
        if self.enabled == Some(enabled) {
            return Ok(None);
        }
        let first = self.enabled.is_none();
        self.enabled = Some(enabled);
        self.device = if enabled {
            let (file, source) = (self.open)()?;
            self.source = source;
            Some(file)
        } else {
            None
        };
        Ok((!first || !enabled).then_some(Event::Enabled(enabled)))
    }

    pub fn next(&mut self) -> Result<Event, String> {
        if self.control.is_none() {
            if !self.fallback {
                return Err(tr(
                    "Monitor desactivado en settings.toml (pen.enabled = false)",
                    "Monitor disabled in settings.toml (pen.enabled = false)",
                )
                .into());
            }
            self.set_enabled(true)?;
            return usb::next_pen(self.device.as_mut().unwrap(), self.source).map(Event::Sample);
        }
        loop {
            let (_, output) = self.control.as_mut().unwrap();
            let mut fds = [
                output.as_raw_fd(),
                self.device.as_ref().map_or(-1, AsRawFd::as_raw_fd),
            ]
            .map(|fd| PollFd {
                fd,
                events: 1,
                revents: 0,
            });
            // SAFETY: el array de dos pollfd vive durante la llamada. Un fd
            // negativo se ignora mientras el perfil mantiene el monitor en pausa.
            if unsafe { poll(fds.as_mut_ptr(), fds.len(), -1) } < 0 {
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(error.to_string());
            }
            if fds[0].revents != 0 {
                let mut line = [0; 2];
                output.read_exact(&mut line).map_err(|_| {
                    tr(
                        "Se cerró la conexión de ajustes del lápiz",
                        "The pen settings connection was closed",
                    )
                })?;
                let enabled = match &line {
                    b"0\n" => false,
                    b"1\n" => true,
                    _ => self.fallback,
                };
                if let Some(event) = self.set_enabled(enabled)? {
                    return Ok(event);
                }
                continue;
            }
            if let Some(file) = self.device.as_mut() {
                let mut data = [0; 512];
                let n = file.read(&mut data).map_err(usb::read_error)?;
                if n == 0 {
                    return Err(tr("Tableta desconectada", "Tablet disconnected").into());
                }
                if let Some(p) = PenReport::decode_for(&data[..n], self.source) {
                    return Ok(Event::Sample(p));
                }
            }
        }
    }
}

impl Drop for Monitor {
    fn drop(&mut self) {
        if let Some((child, _)) = self.control.as_mut() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::{
        cell::RefCell,
        io::Cursor,
        os::{fd::OwnedFd, unix::net::UnixDatagram},
        time::{Duration, Instant},
    };
    use wacom_deck_core::profiles::Settings;

    thread_local! {
        static DEVICES: RefCell<Vec<File>> = const { RefCell::new(Vec::new()) };
    }

    /// Informe USB del lápiz sobre la tableta, con esta presión.
    pub fn packet(pressure: u16) -> [u8; 27] {
        let mut data = [0; 27];
        data[0] = 0x10;
        data[1] = 0x60 | u8::from(pressure > 0);
        data[8..10].copy_from_slice(&pressure.to_le_bytes());
        data
    }

    /// Tableta simulada. Un paquete vacío equivale a desconectarla.
    pub fn tablet() -> UnixDatagram {
        let (ours, theirs) = UnixDatagram::pair().unwrap();
        // Una lectura que no debe ocurrir falla en vez de bloquear la prueba.
        theirs
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let file = File::from(OwnedFd::from(theirs));
        DEVICES.with_borrow_mut(|devices| devices.insert(0, file));
        ours
    }

    /// Monitor con un servicio simulado, o sin servicio.
    pub fn monitor(service: Option<UnixStream>, fallback: bool) -> Monitor {
        Monitor {
            control: service.map(|stream| settings_stream(stream).unwrap()),
            device: None,
            source: Default::default(),
            enabled: None,
            fallback,
            open: || {
                let file = DEVICES.with_borrow_mut(Vec::pop);
                let device = wacom_deck_core::model::Device {
                    model: wacom_deck_core::model::Model::find("PTH-860").unwrap(),
                    ..Default::default()
                };
                file.map(|file| (file, device)).ok_or("sin tableta".into())
            },
        }
    }

    pub fn permit(service: &mut UnixStream, enabled: bool) {
        writeln!(
            service,
            r#"{{"settings":{{"pen":{{"enabled":{enabled}}}}}}}"#
        )
        .unwrap();
    }

    fn pressure(event: Result<Event, String>) -> u16 {
        match event {
            Ok(Event::Sample(p)) => p.pressure,
            Ok(Event::Enabled(enabled)) => panic!("cambio a {enabled}"),
            Err(e) => panic!("{e}"),
        }
    }

    #[test]
    fn without_a_service_the_settings_file_decides() {
        let error = monitor(None, false).next().err().unwrap();
        assert!(error.contains("pen.enabled = false"), "{error}");
        assert_eq!(monitor(None, true).next().err().unwrap(), "sin tableta");
        let pen = tablet();
        let mut monitor = monitor(None, true);
        for value in [300, 400] {
            pen.send(&packet(value)).unwrap();
            assert_eq!(pressure(monitor.next()), value);
        }
        assert_eq!(monitor.source.model.code, "PTH-860");
    }

    #[test]
    fn the_service_pauses_and_resumes_the_pen() {
        let (mut service, stream) = UnixStream::pair().unwrap();
        let mut monitor = monitor(Some(stream), false);
        let first = tablet();
        permit(&mut service, true);
        // El primer permiso no se anuncia. Los informes ajenos se omiten.
        first.send(&[0x11; 9]).unwrap();
        first.send(&packet(300)).unwrap();
        assert_eq!(pressure(monitor.next()), 300);
        permit(&mut service, false);
        assert!(matches!(monitor.next(), Ok(Event::Enabled(false))));
        // En pausa la tableta queda cerrada y se vuelve a abrir al reanudar.
        assert!(monitor.device.is_none());
        // Un proceso que se esté iniciando en otra prueba puede retener la copia.
        let end = Instant::now() + Duration::from_secs(5);
        while first.send(&packet(1)).is_ok() {
            assert!(Instant::now() < end, "la tableta sigue abierta");
            std::thread::sleep(Duration::from_millis(10));
        }
        let second = tablet();
        permit(&mut service, true);
        assert!(matches!(monitor.next(), Ok(Event::Enabled(true))));
        second.send(&packet(500)).unwrap();
        assert_eq!(pressure(monitor.next()), 500);
        second.send(&[]).unwrap();
        assert_eq!(
            monitor.next().err().unwrap(),
            tr("Tableta desconectada", "Tablet disconnected")
        );
        // Sin el servicio no se sabe si el monitor sigue permitido.
        drop(service);
        let error = monitor.next().err().unwrap();
        assert_eq!(
            error,
            tr(
                "Se cerró la conexión de ajustes del lápiz",
                "The pen settings connection was closed"
            )
        );
    }

    #[test]
    fn unplugging_the_tablet_gives_a_clear_message() {
        // Leer la dirección 0 de la memoria propia falla con EIO, igual que
        // hidraw al desconectar el cable.
        let unplug = || {
            let file = File::open("/proc/self/mem").unwrap();
            DEVICES.with_borrow_mut(|devices| devices.push(file));
        };
        let gone = tr("Tableta desconectada", "Tablet disconnected");
        unplug();
        assert_eq!(monitor(None, true).next().err().unwrap(), gone);
        unplug();
        let (mut service, stream) = UnixStream::pair().unwrap();
        permit(&mut service, true);
        assert_eq!(monitor(Some(stream), true).next().err().unwrap(), gone);
    }

    #[test]
    fn an_older_service_without_the_setting_uses_the_file() {
        for fallback in [true, false] {
            let (mut service, stream) = UnixStream::pair().unwrap();
            let mut monitor = monitor(Some(stream), fallback);
            writeln!(service, "{{}}").unwrap();
            if fallback {
                assert_eq!(monitor.next().err().unwrap(), "sin tableta");
            } else {
                assert!(matches!(monitor.next(), Ok(Event::Enabled(false))));
            }
        }
    }

    #[test]
    fn closing_the_monitor_ends_its_filter() {
        let (_service, stream) = UnixStream::pair().unwrap();
        let monitor = monitor(Some(stream), true);
        let pid = monitor.control.as_ref().unwrap().0.id();
        let process = std::path::PathBuf::from(format!("/proc/{pid}"));
        assert!(process.exists());
        drop(monitor);
        assert!(!process.exists());
    }

    #[test]
    fn stream_only_changes_when_pen_enabled_changes() {
        let mut lines = String::new();
        for pen_enabled in [true, true, false, false, true] {
            let settings = Settings {
                pen_enabled,
                ..Default::default()
            };
            lines.push_str(&format!("{{\"settings\":{}}}\n", settings.json()));
        }
        let (mut child, mut stream) = settings_stream(Cursor::new(lines)).unwrap();
        let mut result = String::new();
        stream.read_to_string(&mut result).unwrap();
        assert!(child.wait().unwrap().success());
        assert_eq!(result, "1\n0\n1\n");
    }

    #[test]
    fn disabled_profile_waits_without_accessing_hidraw() {
        let control =
            settings_stream(br#"{"settings":{"pen":{"enabled":false}}}"#.as_slice()).unwrap();
        let mut monitor = Monitor {
            control: Some(control),
            device: None,
            source: Default::default(),
            enabled: None,
            fallback: true,
            open: || unreachable!("tableta abierta en pausa"),
        };
        assert!(matches!(monitor.next(), Ok(Event::Enabled(false))));
        assert!(monitor.device.is_none());
        assert!(monitor.next().is_err());
    }
}
