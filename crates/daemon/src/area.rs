//! Mantiene la zona activa en su propio hilo para no retrasar la lectura del pad.
use std::{path::PathBuf, sync::mpsc, thread, time::Duration};
use wacom_deck_core::{
    area::{Saved, Tablet, sync},
    model::Model,
    warn,
};

#[derive(Debug, PartialEq)]
pub enum Event {
    /// Conexión con Hyprland, o su pérdida.
    Hyprland(Option<PathBuf>),
    /// Hyprland ha vuelto a los valores del usuario.
    Reloaded,
    Monitors,
    Settings(Tablet),
    Tablet(Model),
}
pub type Sender = mpsc::Sender<Event>;

/// Sin carpeta de sesión se ignoran los avisos y no se cambia nada.
pub fn start(runtime: Option<PathBuf>, mut tablet: Tablet) -> Sender {
    let (tx, rx) = mpsc::channel();
    let Some(runtime) = runtime else {
        return tx;
    };
    thread::spawn(move || {
        let mut instance = None;
        let mut model = None;
        let mut last_error = None;
        while let Ok(first) = rx.recv() {
            // Al conectar una pantalla llegan varios avisos seguidos.
            thread::sleep(Duration::from_millis(100));
            for event in std::iter::once(first).chain(rx.try_iter()) {
                match event {
                    Event::Hyprland(path) => instance = path,
                    Event::Reloaded => Saved::forget(&runtime),
                    Event::Monitors => (),
                    Event::Settings(new) => tablet = new,
                    Event::Tablet(new) => model = Some(new),
                }
            }
            let (Some(instance), Some(model)) = (&instance, model) else {
                continue;
            };
            match sync(&runtime, instance, &tablet, model) {
                Ok(change) => {
                    last_error = None;
                    if let Some(p) = change {
                        warn!(
                            "Zona activa · {} × {} mm · {}",
                            "Active area · {} × {} mm · {}", p.size.0, p.size.1, p.output
                        );
                    }
                }
                Err(e) if last_error.as_ref() != Some(&e) => {
                    warn!("Zona activa: {e}", "Active area: {e}");
                    last_error = Some(e);
                }
                Err(_) => (),
            }
        }
    });
    tx
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        fs,
        io::{Read, Write},
        os::unix::net::UnixListener,
    };
    use wacom_deck_core::{area::Fit, model::M};

    /// Hyprland simulado que siempre tiene los valores iniciales y avisa de cada cambio.
    fn hyprland(name: &str) -> (PathBuf, PathBuf, mpsc::Receiver<String>) {
        let runtime = std::env::temp_dir().join(format!("wdd-{name}-{}", std::process::id()));
        let instance = runtime.join("hypr/a");
        fs::create_dir_all(&instance).unwrap();
        let listener = UnixListener::bind(instance.join(".socket.sock")).unwrap();
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            for socket in listener.incoming() {
                let mut socket = socket.unwrap();
                let mut buffer = [0; 4096];
                let size = socket.read(&mut buffer).unwrap();
                let text = String::from_utf8_lossy(&buffer[..size]).into_owned();
                let answer: &[u8] = if text.starts_with("[[BATCH]]") {
                    br#"[{"name":"A","description":"","focused":true,"x":0,"y":0,"width":1000,"height":1000,"scale":1,"transform":0}]
                        {"str":"A"} {"vec2":[0,0]} {"int":0} {"vec2":[0,0]} {"vec2":[0,0]}"#
                } else {
                    tx.send(text).unwrap();
                    b"ok"
                };
                socket.write_all(answer).unwrap();
            }
        });
        (runtime, instance, rx)
    }

    #[test]
    fn applies_when_tablet_and_session_are_ready_and_after_each_reload() {
        let (runtime, instance, changes) = hyprland("zona");
        let tablet = |fit| Tablet { fit, output: None };
        let events = start(Some(runtime.clone()), tablet(Fit::Proportional));
        let quiet = Duration::from_millis(250);
        let soon = Duration::from_secs(5);
        events.send(Event::Tablet(M)).unwrap();
        assert!(changes.recv_timeout(quiet).is_err());
        events
            .send(Event::Hyprland(Some(instance.clone())))
            .unwrap();
        let first = changes.recv_timeout(soon).unwrap();
        assert!(first.contains("{ 148, 148 }"), "{first}");
        events.send(Event::Reloaded).unwrap();
        assert_eq!(changes.recv_timeout(soon).unwrap(), first);
        events.send(Event::Settings(tablet(Fit::Full))).unwrap();
        let full = changes.recv_timeout(soon).unwrap();
        assert!(full.contains("{ 224, 148 }"), "{full}");
        // Sin sesión de Hyprland se espera a la siguiente conexión.
        events.send(Event::Hyprland(None)).unwrap();
        events.send(Event::Reloaded).unwrap();
        assert!(changes.recv_timeout(quiet).is_err());
        // En modo de lectura no se pide nada.
        let ignored = start(None, tablet(Fit::Full));
        for event in [Event::Tablet(M), Event::Hyprland(Some(instance))] {
            let _ = ignored.send(event);
        }
        assert!(changes.recv_timeout(quiet).is_err());
        fs::remove_dir_all(runtime).unwrap();
    }
}
