use super::pen_control::{Event, Monitor};
use std::{
    io::{self, IsTerminal, Write},
    os::unix::process::CommandExt,
    process::Command,
    time::{Duration, Instant},
};
use wacom_deck_core::pen::{PRESSURE_MAX, PenReport};
use wacom_deck_core::{lang::tr, say, warn};

const HELP: &str = "Uso: wacom-deck pen [--panel | --json] [--demo]
Lectura de la PTH-660 y PTH-860. Ctrl+C para terminar.
--panel  Indicador flotante sobre el lienzo
--json   Una muestra por línea al cambiar los valores
--demo   Secuencia simulada sin acceder al dispositivo";
const HELP_EN: &str = "Usage: wacom-deck pen [--panel | --json] [--demo]
Reads the PTH-660 and PTH-860 pen. Ctrl+C to stop.
--panel  Floating indicator over the canvas
--json   One sample per line when the values change
--demo   Simulated sequence without opening the device";

pub fn run(args: &[String]) -> Result<(), String> {
    let mut panel = false;
    let mut json = false;
    let mut demo = false;
    for arg in args {
        match arg.as_str() {
            "--panel" if !panel => panel = true,
            "--json" if !json => json = true,
            "--demo" if !demo => demo = true,
            "--help" | "-h" => {
                println!("{}", tr(HELP, HELP_EN));
                return Ok(());
            }
            _ => return Err(tr(HELP, HELP_EN).into()),
        }
    }
    if panel && json {
        return Err(tr(HELP, HELP_EN).into());
    }
    if panel {
        let path = crate::resources()?.join("ui/pen.qml");
        if !path.is_file() {
            return Err(tr(
                "Falta pen.qml. Ejecuta ./packaging/install-user.sh",
                "pen.qml is missing. Run ./packaging/install-user.sh",
            )
            .into());
        }
        let error = Command::new("qs")
            .arg("-p")
            .arg(path)
            .env("WACOM_DECK_LANG", wacom_deck_core::lang::code())
            .env(
                "WACOM_DECK_CLI",
                std::env::current_exe().map_err(|e| e.to_string())?,
            )
            .env("WACOM_DECK_DEMO", if demo { "1" } else { "0" })
            .exec();
        return Err(format!("Quickshell: {error}"));
    }

    let device = if demo { None } else { Some(Monitor::new()?) };
    let out = io::stdout().lock();
    let interactive = !json && out.is_terminal();
    if !json {
        warn!(
            "Wacom Deck · PTH-660 · {} · Ctrl+C para salir",
            "Wacom Deck · PTH-660 · {} · Ctrl+C to quit",
            if device.is_none() {
                tr("Simulación", "Simulation")
            } else {
                tr(
                    "Acerca el lápiz a la tableta",
                    "Bring the pen close to the tablet",
                )
            }
        );
    }
    show(device, json, interactive, out)
}

/// Escribir las muestras de la tableta, o las simuladas si no se indica ninguna.
fn show(
    mut device: Option<Monitor>,
    json: bool,
    interactive: bool,
    mut out: impl Write,
) -> Result<(), String> {
    let mut last: Option<PenReport> = None;
    let mut drawn = Instant::now();
    for frame in 0.. {
        let p = if let Some(monitor) = device.as_mut() {
            match monitor.next()? {
                Event::Sample(p) => p,
                Event::Enabled(enabled) => {
                    last = None;
                    if json {
                        writeln!(out, r#"{{"version":1,"enabled":{enabled}}}"#)
                            .map_err(|e| e.to_string())?;
                        out.flush().map_err(|e| e.to_string())?;
                    } else {
                        eprintln!(
                            "{}",
                            if enabled {
                                tr("Monitor activo", "Monitor active")
                            } else {
                                tr(
                                    "Monitor en pausa (pen.enabled = false)",
                                    "Monitor paused (pen.enabled = false)",
                                )
                            }
                        );
                    }
                    continue;
                }
            }
        } else {
            if frame > 160 {
                break;
            }
            if json || interactive {
                std::thread::sleep(Duration::from_millis(40));
            }
            sample(frame)
        };
        if let Some(prev) = last {
            if prev == p {
                continue;
            }
            if interactive
                && drawn.elapsed() < Duration::from_millis(33)
                && (
                    prev.proximity,
                    prev.in_range,
                    prev.contact,
                    prev.button,
                    prev.eraser,
                ) == (p.proximity, p.in_range, p.contact, p.button, p.eraser)
                && !((p.pressure == 0 || p.pressure == PRESSURE_MAX) && p.pressure != prev.pressure)
            {
                continue;
            }
        }
        let text = if json {
            p.json_for(device.as_ref().map(|m| m.source).unwrap_or_default())
        } else {
            summary(p, interactive)
        };
        let back = if interactive && last.is_some() {
            "\x1b[5A"
        } else {
            ""
        };
        if let Err(e) = writeln!(out, "{back}{text}").and_then(|_| out.flush()) {
            if e.kind() == io::ErrorKind::BrokenPipe {
                return Ok(());
            }
            return Err(e.to_string());
        }
        last = Some(p);
        drawn = Instant::now();
    }
    Ok(())
}

fn summary(p: PenReport, interactive: bool) -> String {
    let tool = if !p.proximity {
        tr("Fuera de alcance", "Out of range")
    } else if !p.in_range {
        tr("En proximidad", "In proximity")
    } else if p.eraser {
        tr("Goma", "Eraser")
    } else {
        tr("Lápiz", "Pen")
    };
    let contact = if p.contact {
        tr("Contacto", "Contact")
    } else if p.in_range {
        tr("En el aire", "Hovering")
    } else {
        "—"
    };
    let button = if p.button == 0 {
        "—".to_string()
    } else {
        p.button.to_string()
    };
    let n = (p.percent() * 0.24).round() as usize;
    let meter = format!("{}{}", "█".repeat(n), "░".repeat(24 - n));
    let axes = if p.in_range {
        say!(
            "X {:5}    Y {:5}    Distancia {}/63",
            "X {:5}    Y {:5}    Distance {}/63",
            p.x,
            p.y,
            p.distance
        )
    } else {
        tr("X —    Y —    Distancia —", "X —    Y —    Distance —").into()
    };
    let tilt = if p.in_range {
        format!("X {:+}°    Y {:+}°", p.tilt_x, p.tilt_y)
    } else {
        "X —    Y —".into()
    };
    let lines = [
        format!("{tool} · {contact}"),
        say!(
            "Presión     {meter} {:5.1}%  ({}/{PRESSURE_MAX})",
            "Pressure    {meter} {:5.1}%  ({}/{PRESSURE_MAX})",
            p.percent(),
            p.pressure
        ),
        say!("Posición    {axes}", "Position    {axes}"),
        say!("Inclinación {tilt}", "Tilt        {tilt}"),
        say!("Botón lateral  {button}", "Side button    {button}"),
    ];
    if interactive {
        format!("\x1b[2K{}", lines.join("\n\x1b[2K"))
    } else {
        lines.join(" · ")
    }
}

fn sample(i: u32) -> PenReport {
    if !(5..155).contains(&i) {
        return PenReport::default();
    }
    let height = 15u32.saturating_sub(i).max(i.saturating_sub(144));
    let t = (i.saturating_sub(15).min(130) % 65) as f64 / 65.0;
    let pressure = (f64::from(PRESSURE_MAX) * (std::f64::consts::PI * t).sin()).round() as u16;
    PenReport {
        proximity: true,
        in_range: true,
        contact: pressure > 0,
        eraser: i >= 120,
        button: match i {
            30..=45 => 1,
            90..=105 => 2,
            _ => 0,
        },
        x: 5000 + i * 200,
        y: 14000,
        pressure,
        tilt_x: ((i as i16 - 80) / 3) as i8,
        tilt_y: -16,
        distance: height as u8,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pen_control::tests::{monitor, packet, permit, tablet};
    use std::os::unix::net::UnixStream;

    fn shown(device: Monitor, json: bool, interactive: bool) -> (String, String) {
        let mut out = Vec::new();
        let error = show(Some(device), json, interactive, &mut out).unwrap_err();
        (String::from_utf8(out).unwrap(), error)
    }

    #[test]
    fn repeated_samples_are_shown_once() {
        let pen = tablet();
        for pressure in [300, 300, 400, 400, 300] {
            pen.send(&packet(pressure)).unwrap();
        }
        pen.send(&[]).unwrap();
        let (text, error) = shown(monitor(None, true), true, false);
        assert_eq!(error, tr("Tableta desconectada", "Tablet disconnected"));
        let pressures: Vec<_> = text
            .lines()
            .map(|line| line.split("\"pressure\":").nth(1).unwrap())
            .map(|line| line.split(',').next().unwrap())
            .collect();
        assert_eq!(pressures, ["300", "400", "300"]);
        // La muestra lleva los límites de la tableta conectada.
        assert_eq!(text.matches(r#""model":"PTH-860""#).count(), 3);
    }

    #[test]
    fn pausing_is_reported_and_forgets_the_last_sample() {
        let (mut service, stream) = UnixStream::pair().unwrap();
        permit(&mut service, false);
        permit(&mut service, true);
        let pen = tablet();
        pen.send(&packet(300)).unwrap();
        pen.send(&[]).unwrap();
        let (text, _) = shown(monitor(Some(stream), true), true, false);
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 3, "{text}");
        assert_eq!(lines[0], r#"{"version":1,"enabled":false}"#);
        assert_eq!(lines[1], r#"{"version":1,"enabled":true}"#);
        assert!(lines[2].contains(r#""pressure":300"#));
    }

    /// Presiones que llegan a la terminal cuando se envían seguidas.
    fn drawn(samples: &[[u8; 27]]) -> usize {
        let pen = tablet();
        for sample in samples {
            pen.send(sample).unwrap();
        }
        pen.send(&[]).unwrap();
        let (text, _) = shown(monitor(None, true), false, true);
        let count = text.lines().count();
        assert_eq!(count % 5, 0, "{text:?}");
        // Cada dibujo sustituye al anterior, menos el primero.
        assert_eq!(text.matches("\x1b[5A").count(), count / 5 - 1);
        assert!(!text.starts_with("\x1b[5A"));
        count / 5
    }

    #[test]
    fn the_terminal_skips_only_small_quick_changes() {
        let with = |index: usize, value: u8| {
            let mut data = packet(300);
            data[index] = value;
            data
        };
        assert_eq!(drawn(&[packet(300), packet(310), packet(320)]), 1);
        // Los cambios de estado y los extremos de presión se dibujan siempre.
        for change in [
            with(1, 0),
            with(1, 0x40),
            with(1, 0x60),
            with(1, 0x63),
            with(1, 0x71),
            packet(0),
            packet(PRESSURE_MAX),
        ] {
            assert_eq!(drawn(&[packet(300), change]), 2, "{change:?}");
        }
        // Mover el lápiz con la presión en un extremo no es un cambio de estado.
        let mut moved = packet(PRESSURE_MAX);
        moved[2] = 9;
        assert_eq!(drawn(&[packet(PRESSURE_MAX), moved]), 1);
    }

    #[test]
    fn the_terminal_draws_slower_changes() {
        let pen = tablet();
        let writer = std::thread::spawn(move || {
            for pressure in [300, 310, 320] {
                pen.send(&packet(pressure)).unwrap();
                std::thread::sleep(Duration::from_millis(80));
            }
            pen.send(&[]).unwrap();
        });
        let (text, _) = shown(monitor(None, true), false, true);
        writer.join().unwrap();
        assert_eq!(text.lines().count(), 15);
    }

    #[test]
    fn summary_describes_each_state() {
        let air = PenReport {
            proximity: true,
            in_range: true,
            x: 7,
            y: 14000,
            tilt_x: 5,
            tilt_y: -16,
            distance: 9,
            ..Default::default()
        };
        let line = |p| summary(p, false);
        let text = line(air);
        assert_eq!(
            text,
            say!(
                "Lápiz · En el aire · Presión     {}   0.0%  (0/8191) · Posición    X     7    Y 14000    Distancia 9/63 · Inclinación X +5°    Y -16° · Botón lateral  —",
                "Pen · Hovering · Pressure    {}   0.0%  (0/8191) · Position    X     7    Y 14000    Distance 9/63 · Tilt        X +5°    Y -16° · Side button    —",
                "░".repeat(24)
            )
        );
        let contact = PenReport {
            contact: true,
            eraser: true,
            button: 2,
            pressure: PRESSURE_MAX / 2,
            ..air
        };
        let text = line(contact);
        assert!(text.starts_with(tr("Goma · Contacto", "Eraser · Contact")));
        assert!(text.contains(&format!("{}{}", "█".repeat(12), "░".repeat(12))));
        assert!(text.contains(" 50.0%") && text.ends_with("  2"), "{text}");
        let near = PenReport {
            proximity: true,
            ..Default::default()
        };
        assert!(line(near).starts_with(tr("En proximidad · —", "In proximity · —")));
        let away = line(PenReport::default());
        assert!(away.starts_with(tr("Fuera de alcance · —", "Out of range · —")));
        assert_eq!(away.matches("X —    Y —").count(), 2);
        // En la terminal cada línea borra la que sustituye.
        assert_eq!(summary(air, true).matches("\x1b[2K").count(), 5);
        assert_eq!(summary(air, true).lines().count(), 5);
    }

    #[test]
    fn the_demo_approaches_writes_and_leaves() {
        for i in [0, 4, 155, 160] {
            assert_eq!(sample(i), PenReport::default());
        }
        // Se acerca, escribe dos trazos y se aleja.
        for (i, distance) in [(5, 10), (14, 1), (15, 0), (144, 0), (145, 1), (154, 10)] {
            assert_eq!(sample(i).distance, distance, "{i}");
        }
        for (i, contact) in [(15, false), (16, true), (79, true), (80, false), (81, true)] {
            assert_eq!(sample(i).contact, contact, "{i}");
        }
        assert!(sample(47).pressure > 8180 && sample(112).pressure > 8180);
        assert!(sample(144).contact && !sample(145).contact);
        for (i, button) in [
            (29, 0),
            (30, 1),
            (45, 1),
            (46, 0),
            (89, 0),
            (90, 2),
            (105, 2),
            (106, 0),
        ] {
            assert_eq!(sample(i).button, button, "{i}");
        }
        assert!(!sample(119).eraser && sample(120).eraser);
        let (a, b) = (sample(20), sample(140));
        assert_eq!((a.x, b.x, a.y), (9000, 33000, 14000));
        assert_eq!((a.tilt_x, b.tilt_x, a.tilt_y), (-20, 20, -16));
    }
}
