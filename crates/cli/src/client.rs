use std::{
    io::{BufRead, BufReader, Write},
    os::{fd::OwnedFd, unix::net::UnixStream},
    process::{Command, Stdio},
    time::Duration,
};
use wacom_deck_core::{
    lang::{self, tr},
    say,
};

const SUMMARY: &str = r#"
"Hyprland · " + (if .hyprland then ((.class // "Sin ventana") | @json) else "Sin conexión" end),
"Tableta · " + (if .connected then ((.device.code // "Conectada") + " " + (.transport // "")) else "Desconectada" end),
(if .battery then "Batería · \(.battery.percent) %" + (if .battery.charging then " · Cargando" else "" end) else empty end),
"Perfil · " + (.profile // "Sin perfil"),
"Atajos · " + (if .read_only then "Solo lectura" else "Rust (uinput)" end),
(if .settings then "Espera · ExpressKeys \(.settings.expresskeys.hold_ms) ms · Centro \((if .transport == "bluetooth" then .settings.bluetooth.hold_ms else null end) // .settings.ring.hold_ms) ms · Aviso \(.settings.ring.notification_ms) ms" else empty end),
(if .mode then (if .device.relative then "Dial \(.dial)" else "Touch Ring" end) + " · \(.mode)/\(.total) · \(.label)" else empty end),
(if .map_visible then "Mapa visible" else empty end),
(if .center_warning then "Suelta el centro · La tableta se va a desconectar" else empty end)
"#;

// Comparar la línea visible permite conservar las transiciones completas en --json.
const LIVE: &str = r#"
def summary:
[(if .hyprland then ((.class // "Sin ventana") | @json) else "Sin Hyprland" end),
(if .connected then ((.transport // "usb")|ascii_upcase) else "Sin tableta" end),
(if .battery then "Batería \(.battery.percent) %" + (if .battery.charging then " (cargando)" else "" end) else empty end),
(if .mode then "\(.profile) " + (if .device.relative then "Dial \(.dial) · " else "" end) + "\(.mode)/\(.total) · \(.label)" elif .profile then .profile else "Sin perfil" end),
(if .map_visible then "Mapa" else empty end),
(if .center_warning then "Suelta el centro" else empty end),
(if .menu then "Menú · " + (if .menu.selected then .menu.items[.menu.selected - 1].name else "Sin elegir" end) else empty end),
(.buttons[] | select(.touched or .pressed) | "\(.number) · \(.name)"),
(if .position != null then "Anillo \(.position)" else empty end)] | join(" · ");
foreach ((., inputs) | summary) as $line
    (null; {previous: .current, current: $line};
     select(.previous != .current) | .current)
"#;

// Textos de los filtros. Las frases largas van antes que las que contienen.
const WORDS: [(&str, &str); 24] = [
    ("Suelta el centro", "Release the center"),
    (
        "La tableta se va a desconectar",
        "The tablet is about to disconnect",
    ),
    ("Sin ventana", "No window"),
    ("Sin conexión", "Not connected"),
    ("Sin Hyprland", "No Hyprland"),
    ("Sin tableta", "No tablet"),
    ("Sin perfil", "No profile"),
    ("Sin elegir", "None chosen"),
    ("Tableta", "Tablet"),
    ("Desconectada", "Disconnected"),
    ("Conectada", "Connected"),
    ("Batería", "Battery"),
    ("Cargando", "Charging"),
    ("cargando", "charging"),
    ("Perfil", "Profile"),
    ("Atajos", "Shortcuts"),
    ("Solo lectura", "Read only"),
    ("Espera", "Delays"),
    ("Centro", "Center"),
    ("Aviso", "Notice"),
    ("Mapa visible", "Map visible"),
    ("Mapa", "Map"),
    ("Menú", "Menu"),
    ("Anillo", "Ring"),
];

fn localized(filter: &str, english: bool) -> String {
    if !english {
        return filter.into();
    }
    WORDS
        .iter()
        .fold(filter.into(), |text, (es, en)| text.replace(es, en))
}

pub fn read(watch: bool, json: bool) -> Result<(), String> {
    let path = wacom_deck_core::socket_path()?;
    // Type=exec puede devolver el control mientras el servicio aún carga los perfiles.
    let until = std::time::Instant::now() + Duration::from_secs(2);
    let stream = loop {
        match UnixStream::connect(&path) {
            Ok(stream) => break stream,
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::NotFound | std::io::ErrorKind::ConnectionRefused
                ) && std::time::Instant::now() < until =>
            {
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => {
                return Err(say!(
                    "No se puede consultar {}: {e}. Comprueba systemctl --user status wacom-deck.service",
                    "Cannot query {}: {e}. Check systemctl --user status wacom-deck.service",
                    path.display()
                ));
            }
        }
    };
    if watch && !json {
        let status = Command::new("jq")
            .args(["--unbuffered", "-r", &localized(LIVE, lang::english())])
            .stdin(Stdio::from(OwnedFd::from(stream)))
            .status()
            .map_err(|e| say!("No se pudo ejecutar jq: {e}", "Could not run jq: {e}"))?;
        return if status.success() {
            Ok(())
        } else {
            Err(tr(
                "Se interrumpió la lectura de estado",
                "Reading the state was interrupted",
            )
            .into())
        };
    }
    if !watch {
        stream
            .set_read_timeout(Some(Duration::from_secs(3)))
            .map_err(|e| e.to_string())?;
    }
    let mut out = std::io::stdout().lock();
    for line in BufReader::new(stream).lines() {
        let line = line.map_err(|e| e.to_string())?;
        if !json {
            let mut child = Command::new("jq")
                .args(["-r", &localized(SUMMARY, lang::english())])
                .stdin(Stdio::piped())
                .spawn()
                .map_err(|e| say!("No se pudo ejecutar jq: {e}", "Could not run jq: {e}"))?;
            child
                .stdin
                .take()
                .unwrap()
                .write_all(line.as_bytes())
                .map_err(|e| e.to_string())?;
            return if child.wait().map_err(|e| e.to_string())?.success() {
                Ok(())
            } else {
                Err(tr("Estado no válido", "Invalid state").into())
            };
        }
        if let Err(e) = writeln!(out, "{line}") {
            if e.kind() == std::io::ErrorKind::BrokenPipe {
                return Ok(());
            }
            return Err(e.to_string());
        }
        if !watch {
            return Ok(());
        }
    }
    Err(tr(
        "El servicio cerró la conexión",
        "The service closed the connection",
    )
    .into())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn render(filter: &str, data: &str) -> String {
        let mut child = Command::new("jq")
            .args(["--unbuffered", "-r", filter])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(data.as_bytes())
            .unwrap();
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success());
        String::from_utf8(output.stdout).unwrap()
    }

    #[test]
    fn watch_only_collapses_consecutive_identical_summaries() {
        let touch = r#"{"buttons":[{"number":3,"name":"Borrador","touched":true,"pressed":false}],"center":false}"#;
        let press = touch.replace(r#""pressed":false"#, r#""pressed":true"#);
        let center = touch.replace(r#""center":false"#, r#""center":true"#);
        let idle = r#"{"buttons":[]}"#;
        let data = [touch, &press, touch, &center, idle, idle, touch].join("\n");
        let text = render(LIVE, &data);
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 3);
        assert!(lines[0].contains("Borrador"));
        assert!(!lines[1].contains("Borrador"));
        assert_eq!(lines[0], lines[2]);
    }

    #[test]
    fn english_filters_translate_every_word() {
        let data = r#"{"connected":true,"hyprland":true,"battery":{"percent":18,"charging":true},"read_only":true,"center_warning":true,"map_visible":true,"position":4,"buttons":[],"menu":{"selected":null,"items":[]},"settings":{"expresskeys":{"hold_ms":700},"ring":{"hold_ms":500,"notification_ms":1500}}}"#;
        let status = render(&localized(SUMMARY, true), data);
        for text in [
            "\"No window\"",
            "Tablet · Connected",
            "Battery · 18 % · Charging",
            "Profile · No profile",
            "Shortcuts · Read only",
            "Delays · ExpressKeys 700 ms · Center 500 ms · Notice 1500 ms",
            "Release the center · The tablet is about to disconnect",
        ] {
            assert!(status.contains(text), "{text}: {status}");
        }
        let live = render(&localized(LIVE, true), data);
        assert!(live.contains("Battery 18 % (charging) · No profile · Map · Release the center · Menu · None chosen · Ring 4"));
        for (es, _) in WORDS {
            assert!(!localized(SUMMARY, true).contains(es) && !localized(LIVE, true).contains(es));
            assert!(SUMMARY.contains(es) || LIVE.contains(es), "sobra {es}");
        }
    }

    #[test]
    fn renders_status_and_live_updates() {
        let sample = r#"{"connected":true,"hyprland":true,"class":"krita","profile":"Krita","mode":2,"total":4,"label":"Zoom","map_visible":true,"position":0,"buttons":[{"number":3,"name":"Borrador","touched":true}]}"#;
        for (filter, expected) in [
            (SUMMARY, "Touch Ring · 2/4 · Zoom"),
            (LIVE, "Mapa · 3 · Borrador · Anillo 0"),
        ] {
            assert!(render(filter, sample).contains(expected));
            assert!(!render(filter, sample).contains("Batería"));
        }
        let settings = wacom_deck_core::profiles::Settings {
            bluetooth_center_ms: 1300,
            ..Default::default()
        };
        for (transport, expected) in [("usb", 500), ("bluetooth", 1300)] {
            let data = format!(
                r#"{{"transport":"{transport}","settings":{}}}"#,
                settings.json()
            );
            assert!(render(SUMMARY, &data).contains(&format!("Centro {expected} ms")));
        }
        let held = r#"{"connected":true,"center_warning":true,"buttons":[]}"#;
        assert!(render(LIVE, held).contains("Suelta el centro"));
        let menu =
            r#"{"menu":{"selected":2,"items":[{"name":"A"},{"name":"Guardar"}]},"buttons":[]}"#;
        assert!(render(LIVE, menu).contains("Menú · Guardar"));
        let battery = r#"{"connected":true,"battery":{"percent":18,"charging":true},"buttons":[]}"#;
        assert!(render(SUMMARY, battery).contains("Batería · 18 % · Cargando"));
        assert!(render(LIVE, battery).contains("Batería 18 % (cargando)"));
    }
}
