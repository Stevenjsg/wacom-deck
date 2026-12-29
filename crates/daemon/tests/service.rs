//! El ejecutable real en modo de lectura, con un Hyprland simulado y sin tableta.
use std::{
    env, fs,
    io::{BufRead, BufReader, Read, Write},
    os::unix::{
        fs::PermissionsExt,
        net::{UnixListener, UnixStream},
    },
    path::PathBuf,
    process::{Child, Command, Output, Stdio},
    thread,
    time::{Duration, Instant},
};

struct Session {
    root: PathBuf,
    events: UnixListener,
    children: Vec<Child>,
}

impl Session {
    fn new(name: &str) -> Self {
        let root = env::temp_dir().join(format!("wacom-deck-{name}-{}", std::process::id()));
        let hypr = root.join("hypr/prueba");
        fs::create_dir_all(&hypr).unwrap();
        fs::create_dir_all(root.join("wacom-deck/profiles")).unwrap();
        fs::write(
            root.join("wacom-deck/profiles/krita.toml"),
            include_str!("../../../Docs/krita.toml"),
        )
        .unwrap();
        let events = UnixListener::bind(hypr.join(".socket2.sock")).unwrap();
        // La ventana inicial es siempre la misma. Los cambios llegan como eventos.
        let queries = UnixListener::bind(hypr.join(".socket.sock")).unwrap();
        thread::spawn(move || {
            for socket in queries.incoming() {
                let mut socket = socket.unwrap();
                let mut request = [0; 14];
                socket.read_exact(&mut request).unwrap();
                // Sin --session tampoco se consulta la zona de la tableta.
                assert_eq!(&request, b"j/activewindow");
                socket
                    .write_all(br#"{"class":"terminal","address":"0x1"}"#)
                    .unwrap();
            }
        });
        Self {
            root,
            events,
            children: Vec::new(),
        }
    }
    fn command(&self) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_wacom-deckd"));
        command
            .env("HOME", &self.root)
            .env("XDG_CONFIG_HOME", &self.root)
            .env("XDG_RUNTIME_DIR", &self.root)
            .env("HYPRLAND_INSTANCE_SIGNATURE", "prueba")
            // Ninguna tableta conectada al equipo coincide con esta conexión.
            .env("WACOM_DECK_TRANSPORT", "ninguno")
            .env("WACOM_DECK_LANG", "es")
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        command
    }
    fn start(&mut self, args: &[&str]) {
        let child = self.command().args(args).stderr(Stdio::null()).spawn();
        self.children.push(child.unwrap());
    }
    /// Esperar a que el servicio se suscriba a los eventos de Hyprland.
    fn subscriber(&self) -> UnixStream {
        self.events.set_nonblocking(true).unwrap();
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            match self.events.accept() {
                Ok((stream, _)) => return stream,
                Err(e) => assert!(Instant::now() < end, "sin suscripción: {e}"),
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
    fn stop(&mut self) {
        for mut child in self.children.drain(..) {
            let _ = child.kill();
            child.wait().unwrap();
        }
    }
    /// Ejecutar una orden que debe terminar por sí sola.
    fn output(&self, args: &[&str]) -> Output {
        let mut child = self.command().args(args).spawn().unwrap();
        let end = Instant::now() + Duration::from_secs(5);
        while child.try_wait().unwrap().is_none() {
            if Instant::now() > end {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("{args:?} no termina");
            }
            thread::sleep(Duration::from_millis(10));
        }
        child.wait_with_output().unwrap()
    }
    fn client(&self) -> Client {
        let end = Instant::now() + Duration::from_secs(5);
        loop {
            match UnixStream::connect(self.root.join("wacom-deck.sock")) {
                Ok(stream) => {
                    stream
                        .set_read_timeout(Some(Duration::from_secs(5)))
                        .unwrap();
                    return Client(BufReader::new(stream));
                }
                Err(e) => assert!(Instant::now() < end, "el servicio no responde: {e}"),
            }
            thread::sleep(Duration::from_millis(10));
        }
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        for child in &mut self.children {
            let _ = child.kill();
            let _ = child.wait();
        }
        let _ = fs::remove_dir_all(&self.root);
    }
}

struct Client(BufReader<UnixStream>);

impl Client {
    fn wait(&mut self, texts: &[&str]) {
        let mut line = String::new();
        loop {
            line.clear();
            let size = self.0.read_line(&mut line);
            assert!(size.is_ok_and(|n| n > 0), "no se publicó {texts:?}: {line}");
            if texts.iter().all(|text| line.contains(text)) {
                return;
            }
        }
    }
}

#[test]
fn focus_and_profile_changes_reach_the_clients() {
    let mut s = Session::new("cambios");
    // El permiso de salida solo cuenta con --session.
    fs::write(s.root.join("wacom-deck/native"), "").unwrap();
    s.start(&[]);
    let mut events = s.subscriber();
    let mut client = s.client();
    client.wait(&["\"class\":\"terminal\"", "\"read_only\":true"]);
    let mode = fs::metadata(s.root.join("wacom-deck.sock")).unwrap();
    assert_eq!(mode.permissions().mode() & 0o777, 0o600);

    events.write_all(b"activewindow>>krita,dibujo\n").unwrap();
    client.wait(&["\"profile\":\"Krita\"", "\"connected\":false"]);
    let profile = s.root.join("wacom-deck/profiles/krita.toml");
    let text = fs::read_to_string(&profile).unwrap();
    fs::write(&profile, text.replace("\"Krita\"", "\"Otro\"")).unwrap();
    client.wait(&["\"profile\":\"Otro\""]);

    // Al cerrarse Hyprland el servicio sigue y vuelve a conectarse.
    drop(events);
    client.wait(&["\"hyprland\":false", "\"profile\":null"]);
    let _events = s.subscriber();
    client.wait(&["\"hyprland\":true", "\"class\":\"terminal\""]);
}

#[test]
fn session_without_marker_is_read_only_and_runs_once() {
    let mut s = Session::new("sesion");
    s.start(&["--session"]);
    s.client().wait(&["\"read_only\":true"]);
    let second = s.output(&["--session"]);
    assert!(!second.status.success());
    assert!(String::from_utf8_lossy(&second.stderr).contains("Ya hay una instancia"));
    // La segunda no debe romper el socket de la primera.
    s.client().wait(&["\"read_only\":true"]);
    // Tras un cierre brusco el socket abandonado no impide arrancar.
    s.stop();
    assert!(s.root.join("wacom-deck.sock").exists());
    s.start(&["--session"]);
    s.client().wait(&["\"read_only\":true"]);
}

#[test]
fn arguments_are_checked_before_starting() {
    let s = Session::new("argumentos");
    let help = s.output(&["--help"]);
    assert!(help.status.success());
    assert!(String::from_utf8_lossy(&help.stdout).starts_with("Uso: wacom-deckd"));
    assert_eq!(s.output(&["-h"]).stdout, help.stdout);
    for args in [&["--session", "otro"][..], &["no-existe"]] {
        let failed = s.output(args);
        assert!(!failed.status.success() && !failed.stderr.is_empty());
    }
    // Un archivo ajeno en la ruta del socket no se borra.
    let path = s.root.join("wacom-deck.sock");
    fs::write(&path, "ajeno").unwrap();
    let taken = s.output(&[]);
    assert!(!taken.status.success());
    assert_eq!(fs::read_to_string(&path).unwrap(), "ajeno");
}

#[test]
fn a_profile_path_replaces_the_default_one() {
    let mut s = Session::new("ruta");
    let other = s.root.join("otros");
    fs::create_dir(&other).unwrap();
    let text = include_str!("../../../Docs/krita.toml").replace("\"Krita\"", "\"Prestado\"");
    fs::write(other.join("krita.toml"), text).unwrap();
    s.start(&[other.to_str().unwrap()]);
    let mut events = s.subscriber();
    events.write_all(b"activewindow>>krita,dibujo\n").unwrap();
    s.client().wait(&["\"profile\":\"Prestado\""]);
}
