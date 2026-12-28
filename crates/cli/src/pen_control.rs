//! Solo el proceso de diagnóstico abre el lápiz. El servicio comunica si
//! está habilitado para la aplicación activa, sin recibir las coordenadas.
use std::{
    fs::File,
    io::{self, Read},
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
        let _ = io::copy(&mut stream, &mut input);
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
        })
    }

    fn set_enabled(&mut self, enabled: bool) -> Result<Option<Event>, String> {
        if self.enabled == Some(enabled) {
            return Ok(None);
        }
        let first = self.enabled.is_none();
        self.enabled = Some(enabled);
        self.device = if enabled {
            let (_, file, source) = usb::open_pad()?;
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
                let n = file.read(&mut data).map_err(|e| e.to_string())?;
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
mod tests {
    use super::*;
    use std::io::Cursor;
    use wacom_deck_core::profiles::Settings;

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
        };
        assert!(matches!(monitor.next(), Ok(Event::Enabled(false))));
        assert!(monitor.device.is_none());
        assert!(monitor.next().is_err());
    }
}
