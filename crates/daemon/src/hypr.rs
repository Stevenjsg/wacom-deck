use super::{Message, Sender, area};
use std::{
    io::{self, BufRead, BufReader, Write},
    os::unix::net::UnixStream,
    path::Path,
    process::{Command, Stdio},
};
use wacom_deck_core::{
    area::{instance, request},
    lang::tr,
    say,
};

#[derive(Debug, Default, PartialEq, Eq)]
struct Window {
    class: String,
    address: Option<String>,
}

fn address(raw: &str) -> String {
    raw.trim().trim_start_matches("0x").to_ascii_lowercase()
}

fn window_from_json(json: &[u8]) -> io::Result<Window> {
    // jq solo se ejecuta al establecer la conexión. Los cambios se leen por eventos.
    let mut cmd = Command::new("jq")
        .args(["-er", r#"[.address // "", .class // ""] | join("\u0000")"#])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let written = cmd.stdin.take().unwrap().write_all(json);
    let result = cmd.wait_with_output()?;
    written?;
    if !result.status.success() {
        return Err(io::Error::other(tr(
            "Respuesta de activewindow no válida",
            "Invalid activewindow response",
        )));
    }
    let fields = String::from_utf8_lossy(&result.stdout);
    let (id, class) = fields.trim_end().split_once('\0').ok_or_else(|| {
        io::Error::other(tr(
            "Falta la clase de ventana",
            "The window class is missing",
        ))
    })?;
    Ok(Window {
        class: class.into(),
        address: Some(address(id)),
    })
}

fn current(root: &Path) -> io::Result<Window> {
    let data = request(root, "j/activewindow")?;
    window_from_json(&data)
}

/// Cambios que pueden afectar a la zona activa de la tableta.
fn desktop(line: &[u8]) -> Option<area::Event> {
    let name = line.split(|&c| c == b'>').next().unwrap_or_default();
    match name {
        b"configreloaded" => Some(area::Event::Reloaded),
        b"monitoradded" | b"monitorremoved" | b"focusedmon" => Some(area::Event::Monitors),
        _ => None,
    }
}

fn events(
    reader: impl BufRead,
    tx: &Sender,
    mut window: Window,
    screens: &area::Sender,
) -> io::Result<()> {
    for line in reader.split(b'\n') {
        let line = line?;
        if let Some(event) = desktop(&line) {
            let _ = screens.send(event);
            continue;
        }
        if let Some(rest) = line.strip_prefix(b"activewindow>>") {
            // El título puede cambiar durante un trazo. No se guarda ni se publica.
            let class =
                String::from_utf8_lossy(rest.split(|&v| v == b',').next().unwrap_or_default());
            if class == window.class {
                continue;
            }
            // Suspender el perfil anterior de inmediato, incluso si falta el segundo evento.
            window.class = class.into_owned();
            window.address = None;
        } else if let Some(rest) = line.strip_prefix(b"activewindowv2>>") {
            let id = address(&String::from_utf8_lossy(rest));
            // Tras un cambio de clase solo queda asociar la dirección. En una
            // misma clase, otra dirección sí exige soltar las teclas pendientes.
            let changed = window
                .address
                .as_ref()
                .is_some_and(|previous| previous != &id);
            window.address = Some(id);
            if !changed {
                continue;
            }
        } else {
            continue;
        }
        if tx.send(Message::Focus(Some(window.class.clone()))).is_err() {
            return Ok(());
        }
    }
    Err(io::Error::other(tr(
        "Se cerró la conexión de eventos",
        "The event connection was closed",
    )))
}

pub fn listen(runtime: &Path, tx: &Sender, screens: &area::Sender) -> Result<(), String> {
    let root = instance(runtime).map_err(|e| say!("Sesión: {e}", "Session: {e}"))?;
    // Suscribirse antes de tomar la primera instantánea evita perder un cambio de foco.
    let stream = UnixStream::connect(root.join(".socket2.sock"))
        .map_err(|e| say!("Eventos: {e}", "Events: {e}"))?;
    let stream = wacom_deck_core::resume::SessionReader::new(stream);
    let window = current(&root).map_err(|e| say!("Ventana activa: {e}", "Active window: {e}"))?;
    tx.send(Message::Focus(Some(window.class.clone())))
        .map_err(|e| e.to_string())?;
    let _ = screens.send(area::Event::Hyprland(Some(root)));
    let result = events(BufReader::new(stream), tx, window, screens);
    let _ = screens.send(area::Event::Hyprland(None));
    result.map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn initial_window_without_title() {
        let initial =
            window_from_json(br#"{"title":"secret","class":"org.kde.krita","address":"0xABCD"}"#)
                .unwrap();
        assert_eq!(initial.class, "org.kde.krita");
        assert_eq!(initial.address.as_deref(), Some("abcd"));
        assert_eq!(window_from_json(b"{}").unwrap().class, "");
        assert!(window_from_json(b"no json").is_err());
    }

    fn changes(initial: Window, stream: &[u8]) -> Vec<String> {
        let (tx, rx) = std::sync::mpsc::sync_channel(32);
        let (screens, _) = std::sync::mpsc::channel();
        assert!(events(BufReader::with_capacity(2, stream), &tx, initial, &screens).is_err());
        rx.try_iter()
            .map(|message| match message {
                Message::Focus(Some(c)) => c,
                _ => panic!("evento inesperado"),
            })
            .collect()
    }

    #[test]
    fn fragmented_events_and_empty_window() {
        let stream=b"workspace>>1\nactivewindow>>krita,file,extra\nactivewindowv2>>abcd\nactivewindow>>,\nactivewindowv2>>\nactivewindow>>browser,title\n";
        assert_eq!(changes(Window::default(), stream), ["krita", "", "browser"]);
    }

    #[test]
    fn only_desktop_changes_review_the_active_area() {
        let (tx, _rx) = std::sync::mpsc::sync_channel(32);
        let (screens, seen) = std::sync::mpsc::channel();
        let stream = b"workspace>>2\nconfigreloaded>>\nmonitoraddedv2>>1,DP-1,x\nmonitoradded>>DP-1\nfocusedmon>>DP-1,2\nmonitorremoved>>DP-1\nactivewindow>>configreloaded,>>\n";
        assert!(
            events(
                BufReader::new(&stream[..]),
                &tx,
                Window::default(),
                &screens
            )
            .is_err()
        );
        drop(screens);
        use area::Event::{Monitors, Reloaded};
        let seen: Vec<_> = seen.iter().collect();
        assert_eq!(seen, [Reloaded, Monitors, Monitors, Monitors]);
    }

    #[test]
    fn titles_preserve_input_but_another_krita_window_resets_it_once() {
        let initial = window_from_json(br#"{"class":"krita","address":"0xabc"}"#).unwrap();
        let titles = b"activewindow>>krita,doc *\nactivewindowv2>>abc\nactivewindow>>krita,doc 2\n";
        assert!(changes(initial, titles).is_empty());
        let stream = b"activewindow>>krita,a\nactivewindowv2>>abc\nactivewindow>>krita,dialog\nactivewindowv2>>def\nactivewindow>>krita,b\nactivewindowv2>>def\n";
        assert_eq!(changes(Window::default(), stream), ["krita", "krita"]);
    }

    #[test]
    fn held_modifier_and_partial_turn_survive_only_a_title_change() {
        use wacom_deck_core::{engine::Action, hid::PadReport, profiles::Profiles, state::State};

        let profile = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Docs/krita.toml");
        let mut state = State::new(Profiles::load(&profile).unwrap());
        state.connect(true);
        state.focus(Some("krita".into()));
        let mut pad = PadReport {
            pressed: 1 << 5,
            ring: Some(0),
            ..Default::default()
        };
        assert_eq!(state.report(pad, 0), [Action::Press("KEY_LEFTCTRL".into())]);
        pad.ring = Some(2);
        assert!(state.report(pad, 10).is_empty());
        let initial = window_from_json(br#"{"class":"krita","address":"0xabc"}"#).unwrap();
        let updates = changes(
            initial,
            b"activewindow>>krita,file *\nactivewindowv2>>abc\n",
        );
        for class in updates {
            assert!(state.focus(Some(class)).is_empty());
        }
        pad.ring = Some(3);
        assert_eq!(
            state.report(pad, 20),
            [
                Action::Press("KEY_RIGHTBRACE".into()),
                Action::Release("KEY_RIGHTBRACE".into()),
            ]
        );
        let initial = window_from_json(br#"{"class":"krita","address":"0xabc"}"#).unwrap();
        let dialog = changes(
            initial,
            b"activewindow>>krita,dialog\nactivewindowv2>>def\n",
        );
        let released = dialog
            .into_iter()
            .flat_map(|class| state.focus(Some(class)))
            .collect::<Vec<_>>();
        assert_eq!(released, [Action::Release("KEY_LEFTCTRL".into())]);
    }
}
