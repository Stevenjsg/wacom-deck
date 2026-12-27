use super::{render, status};
use std::{
    sync::mpsc::{self, RecvTimeoutError},
    time::{Duration, Instant},
};
use wacom_deck_core::input::Reader;
use wacom_deck_core::{config, engine::Engine, hid::PadReport, profiles::Profiles};

enum Update {
    Pad(PadReport, Duration),
    Config(Profiles),
}

pub fn run(
    engine: &mut Engine,
    profiles: std::path::PathBuf,
    initial: config::Stamp,
) -> Result<(), String> {
    engine
        .profile()
        .ok_or("El monitor necesita una clase con perfil")?;
    let mut reader = Reader::open()?;
    engine.select(reader.device);
    println!(
        "{} · Solo lectura · Ctrl+C para terminar",
        reader.path.display()
    );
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
            let item = reader
                .report()
                .map(|report| Update::Pad(report, start.elapsed()));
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
                    _ => "Fin del lector de la tableta".into(),
                });
            }
        };
        if deadline.is_some_and(|end| elapsed >= end) {
            let actions = engine.tick(elapsed.as_millis() as u64);
            render(engine, actions);
        }
        if report.second != last.second || report.turns != [0, 0] {
            println!("Centro 2 · {} · Pasos {:?}", report.second, report.turns);
        }
        if report.center != last.center {
            println!(
                "Centro · {}",
                if report.center { "pulsado" } else { "suelto" }
            );
        }
        if report.ring != last.ring {
            match report.ring {
                Some(position) => println!("Anillo · {position}/71"),
                None => println!("Anillo · dedo levantado"),
            }
        }
        for i in 0..engine.key_count() {
            if (report.pressed ^ last.pressed) & (1 << i) != 0 {
                println!(
                    "Botón {} · {}",
                    i + 1,
                    if report.pressed & (1 << i) != 0 {
                        "pulsado"
                    } else {
                        "suelto"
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
