use super::{render, status};
use std::{
    sync::mpsc::{self, RecvTimeoutError},
    time::{Duration, Instant},
};
use wacom_deck_core::input::Reader;
use wacom_deck_core::{config, engine::Engine, hid::PadReport, profiles::Profiles};
use wacom_deck_core::{lang::tr, tell};

enum Update {
    Pad(PadReport, Duration),
    Config(Profiles),
}

pub fn run(
    engine: &mut Engine,
    profiles: std::path::PathBuf,
    initial: config::Stamp,
) -> Result<(), String> {
    engine.profile().ok_or(tr(
        "El monitor necesita una clase con perfil",
        "The monitor needs a class with a profile",
    ))?;
    let mut reader = Reader::open()?;
    engine.select(reader.device);
    tell!(
        "{} · Solo lectura · Ctrl+C para terminar",
        "{} · Read only · Ctrl+C to stop",
        reader.path.display()
    );
    follow(engine, profiles, initial, move || reader.report())
}

/// Mostrar cada cambio hasta que la lectura falle.
fn follow(
    engine: &mut Engine,
    profiles: std::path::PathBuf,
    initial: config::Stamp,
    mut read: impl FnMut() -> Result<PadReport, String> + Send + 'static,
) -> Result<(), String> {
    status(engine);
    let start = Instant::now();
    let (tx, rx) = mpsc::sync_channel(64);
    let reload = tx.clone();
    config::watch(profiles, initial, move |p| {
        reload.send(Ok(Update::Config(p))).is_ok()
    });
    // El lector se bloquea en hidraw sin impedir que venza la espera del mapa.
    std::thread::spawn(move || {
        loop {
            let item = read().map(|report| Update::Pad(report, start.elapsed()));
            let failed = item.is_err();
            if tx.send(item).is_err() || failed {
                return;
            }
        }
    });
    let mut last = PadReport::default();
    loop {
        let deadline = engine.deadline().map(Duration::from_millis);
        let result = match deadline {
            Some(end) => rx.recv_timeout(end.saturating_sub(start.elapsed())),
            None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        let (report, elapsed) = match result {
            Ok(Ok(Update::Pad(report, at))) => (report, at),
            Ok(Ok(Update::Config(profiles))) => {
                let actions = engine.replace(profiles);
                render(engine, actions);
                status(engine);
                continue;
            }
            Err(RecvTimeoutError::Timeout) => {
                let actions = engine.tick(start.elapsed().as_millis() as u64);
                render(engine, actions);
                continue;
            }
            error => {
                let actions = engine.reset();
                render(engine, actions);
                return Err(match error {
                    Ok(Err(message)) => message,
                    _ => tr("Fin del lector de la tableta", "The tablet reader ended").into(),
                });
            }
        };
        if deadline.is_some_and(|end| elapsed >= end) {
            let actions = engine.tick(elapsed.as_millis() as u64);
            render(engine, actions);
        }
        if report.second != last.second || report.turns != [0, 0] {
            tell!(
                "Centro 2 · {} · Pasos {:?}",
                "Center 2 · {} · Steps {:?}",
                report.second,
                report.turns
            );
        }
        if report.center != last.center {
            tell!(
                "Centro · {}",
                "Center · {}",
                if report.center {
                    tr("pulsado", "pressed")
                } else {
                    tr("suelto", "released")
                }
            );
        }
        if report.ring != last.ring {
            match report.ring {
                Some(position) => tell!("Anillo · {position}/71", "Ring · {position}/71"),
                None => tell!("Anillo · dedo levantado", "Ring · finger lifted"),
            }
        }
        for i in 0..engine.key_count() {
            if (report.pressed ^ last.pressed) & (1 << i) != 0 {
                tell!(
                    "Botón {} · {}",
                    "Button {} · {}",
                    i + 1,
                    if report.pressed & (1 << i) != 0 {
                        tr("pulsado", "pressed")
                    } else {
                        tr("suelto", "released")
                    }
                );
            }
        }
        let was_visible = engine.map_visible();
        let menu = engine.menu().map(|(_, selected)| selected);
        let actions = report.apply(last, engine, elapsed.as_millis() as u64);
        super::show_menu(engine, menu);
        render(engine, actions);
        if was_visible && engine.map_visible() && report.contacts != last.contacts {
            super::show_map(engine);
        }
        last = report;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{env, fs, path::PathBuf, process::Command, thread::sleep};

    fn folder() -> PathBuf {
        PathBuf::from(env::var_os("MONITOR_TEST").unwrap())
    }

    fn start(steps: Vec<(u64, PadReport)>, before: impl Fn(usize) + Send + 'static) {
        let path = folder();
        let initial = config::stamp(&path).unwrap();
        let mut engine = Engine::new(Profiles::load(&path).unwrap());
        engine.focus("krita");
        let mut steps = steps.into_iter().enumerate();
        let result = follow(&mut engine, path, initial, move || {
            let (i, (ms, report)) = steps.next().ok_or("fin")?;
            sleep(Duration::from_millis(ms));
            before(i);
            Ok(report)
        });
        println!("= {result:?}");
    }

    /// Ejecutar un guion en otro proceso para comparar todo lo que escribe.
    fn output(script: &str) -> String {
        let dir = env::temp_dir().join(format!("wacom-monitor-{script}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("krita.toml"),
            include_str!("../../../Docs/krita.toml"),
        )
        .unwrap();
        let output = Command::new(env::current_exe().unwrap())
            .args(["--ignored", "--exact", "--nocapture", "--test-threads=1"])
            .arg(format!("monitor::tests::{script}"))
            .env("MONITOR_TEST", &dir)
            .env("WACOM_DECK_LANG", "es")
            .output()
            .unwrap();
        fs::remove_dir_all(dir).unwrap();
        assert!(output.status.success(), "{output:?}");
        let text = String::from_utf8(output.stdout).unwrap();
        let start = text.find("Krita ·").unwrap();
        let end = text.find("\n= ").unwrap();
        let line = text[end + 1..].lines().next().unwrap();
        format!("{}{line}", &text[start..=end])
    }

    #[test]
    #[ignore = "guion de reports_every_change"]
    fn controls() {
        let idle = PadReport::default();
        let pressed = |pressed| PadReport { pressed, ..idle };
        let ring = |position| PadReport {
            ring: Some(position),
            ..idle
        };
        let center = PadReport {
            center: true,
            ..idle
        };
        let second = PadReport {
            second: true,
            ..idle
        };
        let turns = PadReport {
            turns: [0, 2],
            ..idle
        };
        let steps = [
            pressed(0b100),
            pressed(0b1100),
            pressed(0b1000),
            idle,
            center,
            idle,
            ring(10),
            ring(10),
            ring(11),
            idle,
            second,
            idle,
            turns,
            turns,
            idle,
        ];
        start(steps.map(|report| (0, report)).to_vec(), |_| ());
    }

    #[test]
    fn reports_every_change() {
        let expected = "Krita · 1/4 · Tamaño de pincel
Botón 3 · pulsado
↓ KEY_E
Botón 4 · pulsado
↓ KEY_B
Botón 3 · suelto
↑ KEY_E
Botón 4 · suelto
↑ KEY_B
Centro · pulsado
Centro · suelto
Krita · 2/4 · Zoom
Anillo · 10/71
Anillo · 11/71
Anillo · dedo levantado
Centro 2 · true · Pasos [0, 0]
Centro 2 · false · Pasos [0, 0]
Centro 2 · false · Pasos [0, 2]
Centro 2 · false · Pasos [0, 2]
= Err(\"fin\")";
        assert_eq!(output("controls"), expected);
    }

    #[test]
    #[ignore = "guion de map_appears_while_the_tablet_is_idle"]
    fn map() {
        let touch = |contacts| PadReport {
            contacts,
            ..Default::default()
        };
        // El mapa aparece durante la segunda espera, sin informes nuevos.
        let steps = vec![
            (0, touch(1)),
            (2000, touch(0b11)),
            // Repetir el mismo contacto no vuelve a mostrar el mapa.
            (0, touch(0b11)),
            (0, touch(0b11)),
            (0, touch(0)),
            // El segundo contacto termina antes de cumplir la espera.
            (0, touch(1)),
            (0, touch(0)),
            (1200, touch(0)),
        ];
        start(steps, |i| println!("# {i}"));
    }

    #[test]
    fn map_appears_while_the_tablet_is_idle() {
        let text = output("map");
        let steps: Vec<_> = text.split("# ").collect();
        let marks = |step: &str| step.lines().filter(|line| line.starts_with('●')).count();
        // El lector avanza sin esperar a que se escriba cada informe.
        let shown = text.find("● 1").expect("sin mapa");
        assert!(text.find("# 0").unwrap() < shown && shown < text.find("# 1").unwrap());
        assert_eq!(marks(steps[1]), 1, "{text}");
        assert_eq!(marks(&text), 3, "{text}");
        assert_eq!(text.matches("Ocultar mapa").count(), 1, "{text}");
    }

    #[test]
    #[ignore = "guion de profile_changes_apply_while_running"]
    fn reload() {
        let press = PadReport {
            pressed: 1,
            ..Default::default()
        };
        let steps = vec![
            (0, Default::default()),
            (2000, press),
            (0, Default::default()),
        ];
        start(steps, |i| {
            if i == 0 {
                let path = folder().join("krita.toml");
                let text = fs::read_to_string(&path).unwrap();
                let text = text.replace("\"KEY_LEFTCTRL\", \"KEY_Z\"", "\"KEY_F5\"");
                fs::write(path, text.replace("Tamaño de pincel", "Tamaño nuevo")).unwrap();
            }
        });
    }

    #[test]
    fn profile_changes_apply_while_running() {
        let expected = "Krita · 1/4 · Tamaño de pincel
Krita · 1/4 · Tamaño nuevo
Botón 1 · pulsado
↓ KEY_F5
Botón 1 · suelto
↑ KEY_F5
= Err(\"fin\")";
        assert_eq!(output("reload"), expected);
    }

    #[test]
    #[ignore = "guion de held_keys_are_released_on_disconnect"]
    fn disconnect() {
        let press = PadReport {
            pressed: 1,
            ..Default::default()
        };
        start(vec![(0, press)], |_| ());
    }

    #[test]
    fn held_keys_are_released_on_disconnect() {
        let expected = "Krita · 1/4 · Tamaño de pincel
Botón 1 · pulsado
↓ KEY_LEFTCTRL
↓ KEY_Z
↑ KEY_Z
↑ KEY_LEFTCTRL
= Err(\"fin\")";
        assert_eq!(output("disconnect"), expected);
    }
}
