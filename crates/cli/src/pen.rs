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

    let mut device = if demo { None } else { Some(Monitor::new()?) };
    let mut out = io::stdout().lock();
    let interactive = !json && out.is_terminal();
    if !json {
        warn!(
            "Wacom Deck · PTH-660 · {} · Ctrl+C para salir",
            "Wacom Deck · PTH-660 · {} · Ctrl+C to quit",
            if demo {
                tr("Simulación", "Simulation")
            } else {
                tr(
                    "Acerca el lápiz a la tableta",
                    "Bring the pen close to the tablet",
                )
            }
        );
    }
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
