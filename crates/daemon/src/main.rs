use wacom_deck_core::{lang::tr, say, tell, warn};
mod activity;
mod area;
mod hypr;
mod keyboard;
mod led;
use keyboard::{Keyboard, Output};

use std::{
    env,
    fs::{self, File, OpenOptions, Permissions},
    io::{self, Read, Write},
    os::unix::{
        fs::{FileTypeExt, OpenOptionsExt, PermissionsExt},
        net::{UnixListener, UnixStream},
    },
    path::{Path, PathBuf},
    process::ExitCode,
    sync::mpsc::{self, Receiver, RecvTimeoutError, SyncSender},
    thread,
    time::{Duration, Instant},
};
use wacom_deck_core::{config, state::State};
use wacom_deck_core::{hid::PadReport, input::Reader, model::Device, profiles::Profiles};

enum Message {
    Client(UnixStream),
    Config(Profiles),
    Focus(Option<String>),
    Pad(Option<(PathBuf, Device)>),
    Report(PadReport, Instant),
}
type Sender = SyncSender<Message>;

fn read_pad(tx: &Sender, area: &area::Sender) -> Result<(), String> {
    let mut reader = Reader::open()?;
    warn!(
        "Pad conectado · {} · {}",
        "Pad connected · {} · {}",
        reader.device.model.code,
        reader.device.bus()
    );
    tx.send(Message::Pad(Some((reader.path.clone(), reader.device))))
        .map_err(|e| e.to_string())?;
    let _ = area.send(area::Event::Tablet(reader.device.model));
    let mut activity = activity::Activity::new(Instant::now());
    loop {
        let report = match reader.report() {
            Ok(report) => report,
            Err(e) => {
                if reader.device.bluetooth {
                    eprintln!("{}", activity.summary(Instant::now()));
                }
                return Err(e);
            }
        };
        activity.record(&report, Instant::now());
        tx.send(Message::Report(report, Instant::now()))
            .map_err(|e| e.to_string())?;
    }
}

fn worker(
    name: &'static str,
    tx: Sender,
    source: impl Fn(&Sender) -> Result<(), String> + Send + 'static,
    offline: fn() -> Message,
) {
    thread::spawn(move || {
        let mut last_error = None;
        while let Err(e) = source(&tx) {
            if last_error.as_ref() != Some(&e) {
                warn!(
                    "{name}: {e}. Reintento en 2 s.",
                    "{name}: {e}. Retrying in 2 s."
                );
                last_error = Some(e);
            }
            if tx.send(offline()).is_err() {
                break;
            }
            thread::sleep(Duration::from_secs(2));
        }
    });
}

fn bind(path: &Path) -> io::Result<(File, UnixListener)> {
    // Conservar el bloqueo mientras se usa el socket, incluso tras un reinicio de systemd.
    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .open(path.with_extension("lock"))?;
    lock.try_lock().map_err(|e| {
        io::Error::other(say!(
            "Ya hay una instancia o no se pudo bloquear: {e}",
            "Another instance is running or the lock failed: {e}"
        ))
    })?;
    if let Ok(meta) = fs::symlink_metadata(path) {
        if !meta.file_type().is_socket() {
            return Err(io::Error::other(tr(
                "La ruta está ocupada por un archivo ajeno",
                "The path is taken by an unrelated file",
            )));
        }
        fs::remove_file(path)?;
    }
    let listener = UnixListener::bind(path)?;
    fs::set_permissions(path, Permissions::from_mode(0o600))?;
    Ok((lock, listener))
}

fn serve(
    mut state: State,
    mut keyboard: Option<impl Output>,
    allowed: fn(Device) -> bool,
    rx: Receiver<Message>,
    start: Instant,
) -> Result<(), String> {
    let mut led = None;
    let mut emitting = keyboard.is_some();
    let mut clients: Vec<UnixStream> = Vec::new();
    let mut snapshot = state.snapshot();
    let now = || start.elapsed().as_millis() as u64;
    loop {
        let next = match state.deadline() {
            Some(ms) => rx.recv_timeout(Duration::from_millis(ms.saturating_sub(now()))),
            None => rx.recv().map_err(|_| RecvTimeoutError::Disconnected),
        };
        let actions = match next {
            Ok(Message::Client(mut stream)) => {
                // Retirar consultas de una sola lectura sin esperar otro cambio de foco.
                clients.retain_mut(
                    |s| matches!(s.read(&mut [0]),Err(e) if e.kind()==io::ErrorKind::WouldBlock),
                );
                if clients.len() < 64
                    && stream.set_nonblocking(true).is_ok()
                    && stream.write_all(snapshot.as_bytes()).is_ok()
                {
                    clients.push(stream);
                }
                Vec::new()
            }
            Ok(Message::Config(profiles)) => {
                let replacement = match keyboard
                    .as_ref()
                    .map(|k| k.replacement(&profiles))
                    .transpose()
                {
                    Ok(next) => next.flatten(),
                    Err(e) => {
                        warn!(
                            "Se conserva la configuración anterior. {e}",
                            "Keeping the previous configuration. {e}"
                        );
                        continue;
                    }
                };
                if let Some(next) = replacement {
                    // Soltar las teclas en el dispositivo donde se pulsaron.
                    if let Some(old) = keyboard.as_mut() {
                        old.send(&state.reset_input())?;
                    }
                    keyboard = Some(next);
                }
                let actions = state.replace(profiles);
                warn!(
                    "Wacom Deck · Configuración recargada",
                    "Wacom Deck · Configuration reloaded"
                );
                actions
            }
            Ok(Message::Focus(class)) => state.focus(class),
            Ok(Message::Pad(Some((path, device)))) => {
                emitting = keyboard.is_some() && allowed(device);
                state.set_native(emitting);
                led = if emitting && device.verified() {
                    led::Sync::open(&path)
                } else {
                    None
                };
                state.select(device)
            }
            Ok(Message::Pad(None)) => {
                led = None;
                state.connect(false)
            }
            Ok(Message::Report(report, at)) => {
                state.report(report, at.duration_since(start).as_millis() as u64)
            }
            Err(RecvTimeoutError::Timeout) => Vec::new(),
            Err(RecvTimeoutError::Disconnected) => {
                return Err(tr("Se interrumpió el servicio", "The service was interrupted").into());
            }
        };
        if emitting && let Some(output) = keyboard.as_mut() {
            output.send(&actions)?;
        }
        if let Some(sync) = led.as_mut() {
            sync.update(state.led_mode());
        }
        state.tick(now());
        let updated = state.snapshot();
        if updated != snapshot {
            snapshot = updated;
            // Un lector lento puede reconectar y recuperar el estado sin bloquear la tableta.
            clients.retain_mut(|c| c.write_all(snapshot.as_bytes()).is_ok());
        }
    }
}

fn run() -> Result<(), String> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args == ["--help"] || args == ["-h"] {
        tell!(
            "Uso: wacom-deckd [--session | RUTA_DE_PERFILES]\nSolo lectura por defecto. --session aplica el modo de salida configurado.",
            "Usage: wacom-deckd [--session | PROFILE_PATH]\nRead only by default. --session applies the configured output mode."
        );
        return Ok(());
    }
    let session = args == ["--session"];
    let profiles = match args.as_slice() {
        [_] if session => wacom_deck_core::profile_dir()?,
        [] => wacom_deck_core::profile_dir()?,
        [path] => PathBuf::from(path),
        _ => {
            return Err(tr(
                "Uso: wacom-deckd [--session | RUTA_DE_PERFILES]",
                "Usage: wacom-deckd [--session | PROFILE_PATH]",
            )
            .into());
        }
    };
    let native = session && profiles.with_file_name("native").is_file();
    let config_path = profiles;
    let initial = config::stamp(&config_path)?;
    let profiles = Profiles::load(&config_path)?;
    let runtime = wacom_deck_core::runtime_dir()?;
    let path = wacom_deck_core::socket_path()?;
    let (_lock, listener) = bind(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let output = if native {
        Some(Keyboard::open(&profiles)?)
    } else {
        None
    };
    let tablet = profiles.tablet.clone();
    let mut state = State::new(profiles);
    state.set_native(output.is_some());
    let (tx, rx) = mpsc::sync_channel(128);
    // En modo de lectura el servicio tampoco cambia Hyprland.
    let screens = area::start(session.then(|| runtime.clone()), tablet);
    let start = Instant::now();
    let reload = tx.clone();
    let changed = screens.clone();
    config::watch(config_path, initial, move |p| {
        let _ = changed.send(area::Event::Settings(p.tablet.clone()));
        reload.send(Message::Config(p)).is_ok()
    });
    let found = screens.clone();
    worker(
        "Pad",
        tx.clone(),
        move |sender| read_pad(sender, &found),
        || Message::Pad(None),
    );
    worker(
        "Hyprland",
        tx.clone(),
        move |sender| hypr::listen(&runtime, sender, &screens),
        || Message::Focus(None),
    );
    thread::spawn(move || {
        for socket in listener.incoming() {
            match socket {
                Ok(stream) => {
                    if tx.send(Message::Client(stream)).is_err() {
                        break;
                    }
                }
                Err(e) => {
                    warn!("Cliente: {e}", "Client: {e}");
                    thread::sleep(Duration::from_secs(1));
                }
            }
        }
    });
    eprintln!(
        "Wacom Deck · {} · {}",
        if native {
            tr("teclado Rust", "Rust keyboard")
        } else {
            tr("solo lectura", "read only")
        },
        path.display()
    );
    serve(state, output, Device::allowed, rx, start)
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
