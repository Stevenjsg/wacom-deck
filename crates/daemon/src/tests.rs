//! El bucle del servicio con un registro en lugar del teclado virtual.
use super::*;
use std::{
    io::{BufRead, BufReader},
    sync::{Arc, Mutex},
    thread::JoinHandle,
};
use wacom_deck_core::engine::Action;

type Log = Arc<Mutex<Vec<String>>>;

struct Recorder {
    name: &'static str,
    log: Log,
    // Respuesta a una recarga: seguir igual, cambiar de teclado o fallar.
    next: Result<Option<&'static str>, String>,
    broken: bool,
}

impl Output for Recorder {
    fn replacement(&self, _: &Profiles) -> Result<Option<Self>, String> {
        Ok(self.next.clone()?.map(|name| Recorder {
            name,
            log: self.log.clone(),
            next: Ok(None),
            broken: false,
        }))
    }
    fn send(&mut self, actions: &[Action]) -> Result<(), String> {
        for action in actions {
            let (sign, key) = match action {
                Action::Press(key) => ('+', key),
                Action::Release(key) => ('-', key),
                _ => continue,
            };
            if self.broken {
                return Err("fallo".into());
            }
            let key = key.trim_start_matches("KEY_");
            self.log
                .lock()
                .unwrap()
                .push(format!("{}{sign}{key}", self.name));
        }
        Ok(())
    }
}

struct Service {
    tx: Sender,
    log: Log,
    client: BufReader<UnixStream>,
    last: String,
    handle: JoinHandle<Result<(), String>>,
}

fn profiles() -> Profiles {
    Profiles::load(&Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Docs/krita.toml")).unwrap()
}

fn bluetooth() -> Device {
    Device::identify("0005", "0360").unwrap()
}

impl Service {
    fn new(
        next: Result<Option<&'static str>, String>,
        broken: bool,
        allowed: fn(Device) -> bool,
    ) -> Self {
        let log = Log::default();
        let output = Recorder {
            name: "",
            log: log.clone(),
            next,
            broken,
        };
        let (tx, rx) = mpsc::sync_channel(128);
        let handle = thread::spawn(move || {
            let mut state = State::new(profiles());
            state.set_native(true);
            serve(state, Some(output), allowed, rx, Instant::now())
        });
        let mut service = Self {
            client: BufReader::new(connect(&tx)),
            tx,
            log,
            last: String::new(),
            handle,
        };
        service.wait("\"connected\":false");
        service.send(Message::Focus(Some("krita".into())));
        service
    }
    fn send(&self, message: Message) {
        self.tx.send(message).unwrap();
    }
    fn plug(&mut self, device: Device) {
        self.send(Message::Pad(Some(("sin-tableta".into(), device))));
        self.wait("\"connected\":true");
    }
    /// Pulsar las teclas de la máscara, o soltar todas con cero.
    fn press(&self, pressed: u8) {
        let report = PadReport {
            pressed,
            ..Default::default()
        };
        self.send(Message::Report(report, Instant::now()));
    }
    /// Leer estados publicados hasta que uno contenga el texto.
    fn wait(&mut self, text: &str) {
        loop {
            self.last.clear();
            let size = self.client.read_line(&mut self.last);
            assert!(
                size.is_ok_and(|n| n > 0),
                "no se publicó {text}: {}",
                self.last
            );
            if self.last.contains(text) {
                return;
            }
        }
    }
    /// Cerrar el servicio y devolver las teclas emitidas en orden.
    fn finish(self) -> (Vec<String>, Result<(), String>) {
        drop(self.tx);
        let result = self.handle.join().unwrap();
        (self.log.lock().unwrap().clone(), result)
    }
}

fn connect(tx: &Sender) -> UnixStream {
    let (ours, theirs) = UnixStream::pair().unwrap();
    ours.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    tx.send(Message::Client(theirs)).unwrap();
    ours
}

const UNDO: [&str; 4] = ["+LEFTCTRL", "+Z", "-Z", "-LEFTCTRL"];

#[test]
fn shortcuts_are_sent_and_released_on_focus_loss_and_disconnection() {
    let mut s = Service::new(Ok(None), false, |_| true);
    s.plug(Device::default());
    assert!(s.last.contains("\"read_only\":false"));
    s.press(1);
    s.press(0);
    s.press(1);
    s.send(Message::Focus(None));
    s.press(0);
    s.send(Message::Focus(Some("krita".into())));
    s.press(1);
    s.send(Message::Pad(None));
    s.wait("\"connected\":false");
    // Desconectada no emite nada más.
    s.press(1);
    let (keys, result) = s.finish();
    assert_eq!(keys, UNDO.repeat(3));
    // Sin emisores de mensajes el servicio termina con error para que systemd lo reinicie.
    assert!(result.is_err());
}

#[test]
fn devices_without_permission_never_emit() {
    let mut s = Service::new(Ok(None), false, Device::verified);
    s.plug(bluetooth());
    assert!(s.last.contains("\"read_only\":true"));
    s.press(1);
    s.wait("\"pressed\":true");
    s.press(0);
    s.send(Message::Pad(None));
    s.wait("\"connected\":false");
    assert!(s.log.lock().unwrap().is_empty());
    // El permiso se vuelve a consultar en cada conexión.
    s.plug(Device::default());
    s.press(1);
    s.press(0);
    s.send(Message::Pad(None));
    s.wait("\"connected\":false");
    s.plug(bluetooth());
    s.press(1);
    assert_eq!(s.finish().0, UNDO);
}

#[test]
fn reload_releases_held_keys_on_the_old_keyboard() {
    let mut s = Service::new(Ok(Some("nuevo")), false, |_| true);
    s.plug(Device::default());
    s.press(1);
    s.send(Message::Config(profiles()));
    // La tecla que seguía pulsada no se repite en el teclado nuevo.
    s.press(1);
    s.press(0);
    s.press(1);
    s.press(0);
    let mut expected = UNDO.map(String::from).to_vec();
    expected.extend(UNDO.map(|key| format!("nuevo{key}")));
    assert_eq!(s.finish().0, expected);
}

#[test]
fn failed_keyboard_change_keeps_the_previous_configuration() {
    let mut s = Service::new(Err("sin uinput".into()), false, |_| true);
    s.plug(Device::default());
    s.press(1);
    let dir = env::temp_dir().join(format!("wacom-deck-serve-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let text = include_str!("../../../Docs/krita.toml").replace("\"Krita\"", "\"Otro\"");
    fs::write(dir.join("krita.toml"), text).unwrap();
    let other = Profiles::load(&dir);
    fs::remove_dir_all(&dir).unwrap();
    s.send(Message::Config(other.unwrap()));
    s.press(0);
    s.wait("\"pressed\":true");
    s.wait("\"profile\":\"Krita\"");
    assert_eq!(s.finish().0, UNDO);
}

#[test]
fn write_errors_stop_the_service() {
    let mut s = Service::new(Ok(None), true, |_| true);
    s.plug(Device::default());
    s.press(1);
    assert_eq!(s.handle.join().unwrap(), Err("fallo".into()));
}

#[test]
fn held_center_opens_the_map_without_new_reports() {
    let mut s = Service::new(Ok(None), false, |_| true);
    s.plug(Device::default());
    let report = PadReport {
        center: true,
        ..Default::default()
    };
    let start = Instant::now();
    s.send(Message::Report(report, start));
    s.wait("\"map_visible\":true");
    assert!(start.elapsed() >= Duration::from_millis(500));
}

#[test]
fn closed_clients_leave_room_and_the_limit_holds() {
    let s = Service::new(Ok(None), false, |_| true);
    let answered = |client: UnixStream| {
        let mut text = String::new();
        BufReader::new(client).read_line(&mut text).unwrap() > 0
    };
    for _ in 0..100 {
        assert!(answered(connect(&s.tx)));
    }
    // Uno de los 64 lugares ya es del cliente del servicio.
    let open: Vec<_> = (0..63).map(|_| connect(&s.tx)).collect();
    assert!(!answered(connect(&s.tx)));
    assert!(open.into_iter().all(answered));
    assert!(answered(connect(&s.tx)));
}
