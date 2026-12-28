//! El ejecutable real contra un servicio simulado, sin tableta ni sesión.
use std::{
    env, fs,
    io::Write,
    os::unix::{fs::PermissionsExt, net::UnixListener},
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

struct Session(PathBuf);

impl Session {
    fn new(name: &str) -> Self {
        let root = env::temp_dir().join(format!("wacom-cli-{name}-{}", std::process::id()));
        fs::create_dir_all(root.join("wacom-deck/profiles")).unwrap();
        fs::write(
            root.join("wacom-deck/profiles/krita.toml"),
            include_str!("../../../Docs/krita.toml"),
        )
        .unwrap();
        Self(root)
    }
    fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new(env!("CARGO_BIN_EXE_wacom-deck"));
        command
            .args(args)
            .env("HOME", &self.0)
            .env("XDG_CONFIG_HOME", &self.0)
            .env("XDG_RUNTIME_DIR", &self.0)
            .env("WACOM_DECK_LANG", "es")
            .env_remove("WACOM_DECK_MODEL")
            .env_remove("WACOM_DECK_TRANSPORT")
            .stdin(Stdio::null());
        command
    }
    fn run(&self, args: &[&str]) -> Output {
        self.command(args).output().unwrap()
    }
    /// Salida de una orden que debe terminar bien.
    fn text(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert!(output.status.success(), "{args:?}: {output:?}");
        String::from_utf8(output.stdout).unwrap()
    }
    /// Mensaje de una orden que debe fallar.
    fn error(&self, args: &[&str]) -> String {
        let output = self.run(args);
        assert_eq!(output.status.code(), Some(1), "{args:?}: {output:?}");
        String::from_utf8(output.stderr).unwrap()
    }
    /// Atender una conexión con estas líneas y cerrarla pasado el tiempo indicado.
    fn serve(&self, delay: u64, lines: &'static str, hold: u64) -> JoinHandle<()> {
        let path = self.0.join("wacom-deck.sock");
        let _ = fs::remove_file(&path);
        let bind = move || UnixListener::bind(&path).unwrap();
        let ready = (delay == 0).then(&bind);
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(delay));
            let listener = ready.unwrap_or_else(bind);
            // Si la orden no llega a conectar, la prueba falla en vez de esperar.
            listener.set_nonblocking(true).unwrap();
            let end = Instant::now() + Duration::from_secs(10);
            let mut stream = loop {
                match listener.accept() {
                    Ok((stream, _)) => break stream,
                    Err(e) => assert!(Instant::now() < end, "sin conexión: {e}"),
                }
                thread::sleep(Duration::from_millis(10));
            };
            // El cliente puede cerrar antes de leerlo todo.
            let _ = stream.write_all(lines.as_bytes());
            thread::sleep(Duration::from_millis(hold));
        })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn status_reads_a_single_state() {
    let session = Session::new("status");
    let two = concat!("{\"connected\":false,\"buttons\":[]}\n", "{\"otro\":1}\n");
    let server = session.serve(0, two, 0);
    assert_eq!(
        session.text(&["status", "--json"]),
        "{\"connected\":false,\"buttons\":[]}\n"
    );
    server.join().unwrap();
    let server = session.serve(0, two, 0);
    assert_eq!(
        session.text(&["status"]),
        "Hyprland · Sin conexión\nTableta · Desconectada\nPerfil · Sin perfil\nAtajos · Rust (uinput)\n"
    );
    server.join().unwrap();
    let server = session.serve(0, "no es JSON\n", 0);
    assert!(session.error(&["status"]).contains("Estado no válido"));
    server.join().unwrap();
    let server = session.serve(0, "", 0);
    let error = session.error(&["status"]);
    assert_eq!(error, "El servicio cerró la conexión\n");
    server.join().unwrap();
}

#[test]
fn watch_follows_until_the_service_closes() {
    let session = Session::new("watch");
    let lines = concat!(
        "{\"connected\":false,\"buttons\":[]}\n",
        "{\"connected\":false,\"buttons\":[],\"center\":true}\n",
        "{\"connected\":true,\"buttons\":[]}\n"
    );
    let server = session.serve(0, lines, 0);
    let output = session.run(&["watch", "--json"]);
    assert_eq!(String::from_utf8(output.stdout).unwrap(), lines);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(output.stderr, "El servicio cerró la conexión\n".as_bytes());
    server.join().unwrap();
    // El texto omite el cambio que no se ve.
    let server = session.serve(0, lines, 0);
    assert_eq!(
        session.text(&["watch"]),
        "Sin Hyprland · Sin tableta · Sin perfil\nSin Hyprland · USB · Sin perfil\n"
    );
    server.join().unwrap();
    let server = session.serve(0, "no es JSON\n", 0);
    assert!(
        session
            .error(&["watch"])
            .contains("Se interrumpió la lectura de estado")
    );
    server.join().unwrap();
}

#[test]
fn clients_wait_for_a_starting_service_but_not_forever() {
    let session = Session::new("espera");
    let line = concat!("{\"connected\":false}", "\n");
    let server = session.serve(500, line, 0);
    assert_eq!(session.text(&["status", "--json"]), line);
    server.join().unwrap();
    // El socket de un servicio terminado rechaza la conexión.
    let start = Instant::now();
    let error = session.error(&["status"]);
    let elapsed = start.elapsed().as_millis();
    assert!(error.contains("systemctl --user status"), "{error}");
    assert!((1900..8000).contains(&elapsed), "{elapsed} ms");
    // Otros errores no se arreglan esperando.
    let long = session.0.join("x".repeat(120));
    let start = Instant::now();
    let output = session
        .command(&["status"])
        .env("XDG_RUNTIME_DIR", long)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(start.elapsed() < Duration::from_millis(1900));
}

#[test]
fn only_status_gives_up_on_a_silent_service() {
    let session = Session::new("silencio");
    let server = session.serve(0, "", 9000);
    let start = Instant::now();
    session.error(&["status", "--json"]);
    let elapsed = start.elapsed().as_millis();
    assert!((2900..8000).contains(&elapsed), "{elapsed} ms");
    drop(server);
    let session = Session::new("reposo");
    let _server = session.serve(0, "", 9000);
    let mut child = session
        .command(&["watch", "--json"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    thread::sleep(Duration::from_millis(3800));
    let running = child.try_wait().unwrap().is_none();
    child.kill().unwrap();
    child.wait().unwrap();
    assert!(running, "watch terminó sin cambios de estado");
}

#[test]
fn a_closed_pipe_ends_the_output_without_an_error() {
    let session = Session::new("tuberia");
    let server = session.serve(0, concat!("{\"connected\":false}", "\n"), 0);
    for args in [&["watch", "--json"][..], &["pen", "--demo", "--json"]] {
        // La tubería ya está cerrada cuando empieza la orden.
        let (reader, writer) = std::io::pipe().unwrap();
        drop(reader);
        let output = session.command(args).stdout(writer).output().unwrap();
        assert!(output.status.success(), "{args:?}: {output:?}");
        assert!(output.stderr.is_empty(), "{args:?}: {output:?}");
    }
    server.join().unwrap();
    // Un disco lleno sí es un error.
    let server = session.serve(0, concat!("{\"connected\":false}", "\n"), 0);
    for args in [&["watch", "--json"][..], &["pen", "--demo", "--json"]] {
        let full = fs::OpenOptions::new().write(true).open("/dev/full");
        let output = session
            .command(args)
            .stdout(full.unwrap())
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(1), "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
    }
    server.join().unwrap();
}

#[test]
fn options_are_checked_before_acting() {
    let session = Session::new("opciones");
    for args in [
        &["status", "--otro"][..],
        &["watch", "--otro"],
        &["devices", "--otro"],
        &["output", "otro"],
        &["output"],
        &["simulate", "krita", "x.toml"],
        &["desconocida"],
    ] {
        assert!(
            session.error(args).contains("Uso: wacom-deck init"),
            "{args:?}"
        );
    }
    let usage = "Uso: wacom-deck pen [--panel | --json] [--demo]";
    for args in [
        &["--otro"][..],
        &["--panel", "--json"],
        &["--panel", "--panel"],
        &["--json", "--json"],
        &["--demo", "--demo"],
    ] {
        let args = [&["pen"][..], args].concat();
        assert!(session.error(&args).starts_with(usage), "{args:?}");
    }
    for flag in ["--help", "-h"] {
        assert!(session.text(&["pen", flag]).starts_with(usage));
    }
    let models = session.text(&["devices", "--models"]);
    assert!(models.contains("PTH-660 · "), "{models}");
    assert!(models.contains("USB / Bluetooth"), "{models}");
    let catalog = session.text(&["devices", "--catalog"]);
    assert!(catalog.starts_with(['[', '{']), "{catalog}");
}

#[test]
fn external_programs_receive_the_language_and_the_executable() {
    let session = Session::new("externos");
    // Con el ejecutable en bin, los recursos se buscan en el mismo prefijo.
    let bin = session.0.join("bin");
    let share = session.0.join("share/wacom-deck");
    fs::create_dir_all(&bin).unwrap();
    fs::create_dir_all(share.join("ui")).unwrap();
    let cli = bin.join("wacom-deck");
    // Copiar desde otro proceso evita que un hilo herede el archivo abierto para
    // escritura, porque Linux no ejecuta un archivo en ese estado.
    let install = |from: &Path, to: &Path| {
        let status = Command::new("install").arg(from).arg(to).status().unwrap();
        assert!(status.success());
    };
    install(Path::new(env!("CARGO_BIN_EXE_wacom-deck")), &cli);
    let script = "#!/bin/sh\necho \"$WACOM_DECK_LANG $WACOM_DECK_CLI $WACOM_DECK_DEMO $*\"\n";
    let source = session.0.join("guion");
    fs::write(&source, script).unwrap();
    install(&source, &bin.join("qs"));
    install(&source, &share.join("switch-output.sh"));
    let run = |args: &[&str]| {
        let mut command = Command::new(&cli);
        command
            .args(args)
            .env("HOME", &session.0)
            .env("XDG_CONFIG_HOME", &session.0)
            .env("WACOM_DECK_LANG", "en")
            .env_remove("WACOM_DECK_DEMO")
            .env("PATH", format!("{}:/usr/bin:/bin", bin.display()));
        let output = command.output().unwrap();
        let text = [output.stdout, output.stderr].concat();
        (output.status.success(), String::from_utf8(text).unwrap())
    };
    let cli = cli.display();
    for mode in ["rust", "python"] {
        assert_eq!(
            run(&["output", mode]),
            (true, format!("en {cli}  {mode}\n"))
        );
    }
    let panel = share.join("ui/pen.qml");
    let (ok, text) = run(&["pen", "--panel"]);
    assert!(!ok && text.contains("pen.qml is missing"), "{text}");
    fs::write(&panel, "").unwrap();
    let panel = panel.display();
    for (args, demo) in [
        (&["pen", "--panel"][..], 0),
        (&["pen", "--panel", "--demo"], 1),
    ] {
        assert_eq!(run(args), (true, format!("en {cli} {demo} -p {panel}\n")));
    }
}

#[test]
fn simulation_shows_contacts_and_the_map() {
    let session = Session::new("simulacion");
    let profile = session.0.join("wacom-deck/profiles/krita.toml");
    let profile = profile.to_str().unwrap();
    let simulate =
        |events: &[&str]| session.text(&[&["simulate", "krita", profile][..], events].concat());
    let marks = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|line| line.starts_with('●'))
            .map(|line| line.chars().skip(2).take(1).collect())
            .collect()
    };
    let start = "Simulación sin salida de teclado\nKrita · 1/4 · Tamaño de pincel\n";
    assert_eq!(simulate(&["lift"]), start);
    // El mapa marca los dedos apoyados y se repite cuando cambian.
    let held = simulate(&["touch:3", "wait:5000"]);
    assert_eq!(marks(&held), ["3"]);
    assert_eq!(
        marks(&simulate(&["touch:1", "touch:3", "wait:5000"])),
        ["1", "3"]
    );
    assert_eq!(
        marks(&simulate(&["touch:3", "touch:3", "wait:5000"])),
        ["3"]
    );
    assert_eq!(
        marks(&simulate(&["touch:3", "wait:5000", "touch:8"])),
        ["3", "3", "8"]
    );
    assert_eq!(
        marks(&simulate(&["touch:1", "touch:3", "wait:5000", "leave:1"])),
        ["1", "3", "3"]
    );
    // Sin cambios de contacto no se repite, ni se muestra antes de tiempo.
    assert_eq!(simulate(&["touch:3", "wait:5000", "wait:1"]), held);
    assert_eq!(simulate(&["touch:3"]), start);
    assert_eq!(simulate(&["touch:3", "touch:5"]), start);
    // El centro cambia de modo.
    let next = format!("{start}Krita · 2/4 · Zoom\n");
    assert_eq!(simulate(&["dial1:center"]), next);
    // Una tableta con anillo no recibe pasos de dial.
    assert_eq!(simulate(&["dial1:1"]), start);
    // Al cambiar de aplicación se muestra el estado nuevo.
    assert_eq!(
        simulate(&["focus:otra"]),
        format!("{start}Sin perfil · atajos suspendidos\n")
    );
    for event in ["72", "+0", "+9", "touch:0", "touch:9", "leave:x", "wait:x"] {
        let error = session.error(&["simulate", "krita", profile, event]);
        assert_eq!(error, format!("Evento no válido: {event}\n"));
    }
    simulate(&["71", "+8", "touch:8"]);
}

#[test]
fn preview_shows_the_requested_profile() {
    let session = Session::new("vista");
    let second = include_str!("../../../Docs/krita.toml")
        .replace("[\"krita\", \"org.kde.krita\"]", "[\"otra\"]")
        .replace("\"Krita\"", "\"Otra\"");
    fs::write(session.0.join("wacom-deck/profiles/otra.toml"), second).unwrap();
    let field = |args: &[&str], filter: &str| {
        let json = session.text(&[&["preview"][..], args, &["--json"]].concat());
        let mut jq = Command::new("jq")
            .args(["-c", filter])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        jq.stdin.take().unwrap().write_all(json.as_bytes()).unwrap();
        let output = jq.wait_with_output().unwrap();
        assert!(output.status.success(), "{json}");
        String::from_utf8(output.stdout).unwrap().replace('\n', " ")
    };
    assert_eq!(field(&[], ".profile"), "\"Krita\" ");
    assert_eq!(field(&["otra"], ".profile"), "\"Otra\" ");
    assert_eq!(
        field(&["--ring"], "[.center, .mode]"),
        "[true,4] [false,1] [true,1] [false,2] [true,2] [false,3] [true,3] [false,4] "
    );
    assert!(
        session
            .error(&["preview", "nada"])
            .contains("Sin perfil para nada")
    );
}

#[test]
fn preview_adapts_to_the_model() {
    let session = Session::new("modelos");
    let preview = |model: &str, args: &[&str]| {
        let output = session
            .command(&[&["preview"][..], args, &["--json"]].concat())
            .env("WACOM_DECK_MODEL", model)
            .output()
            .unwrap();
        let text = [output.stdout, output.stderr].concat();
        (output.status.success(), String::from_utf8(text).unwrap())
    };
    // Sin contacto en las teclas, el mapa se muestra con una pulsada.
    for (model, pressed) in [("PTK670", true), ("PTH-660", false)] {
        let (ok, text) = preview(model, &[]);
        assert!(ok, "{text}");
        assert_eq!(text.contains(r#""pressed":true"#), pressed, "{text}");
    }
    let message = "Este modelo no cambia de modo\n";
    let (ok, text) = preview("CTL-4100", &["--ring"]);
    assert!(!ok && text == message, "{text}");
    // Dos modos ya se pueden alternar. Uno no.
    let path = session.0.join("wacom-deck/profiles/krita.toml");
    let full = "format = 2\n".to_owned() + &fs::read_to_string(&path).unwrap();
    for (count, valid) in [(2, true), (1, false)] {
        let modes: Vec<_> = full.split("[[ring.modes]]").take(count + 1).collect();
        fs::write(&path, modes.join("[[ring.modes]]")).unwrap();
        let (ok, text) = preview("PTH-660", &["--ring"]);
        assert_eq!(ok, valid, "{text}");
        assert!(valid || text == message, "{text}");
    }
}

#[test]
fn pen_demo_covers_every_state() {
    let session = Session::new("demo");
    // El panel muestra la demostración a 25 muestras por segundo.
    let start = Instant::now();
    let samples = session.text(&["pen", "--demo", "--json"]);
    assert!(start.elapsed() > Duration::from_secs(6));
    let lines: Vec<_> = samples.lines().collect();
    assert!(lines.windows(2).all(|pair| pair[0] != pair[1]));
    for text in [
        r#""in_range":false"#,
        r#""tool":"pen""#,
        r#""tool":"eraser""#,
        r#""button":1"#,
        r#""button":2"#,
        r#""percent":99.9"#,
    ] {
        assert!(samples.contains(text), "falta {text}");
    }
    let output = session.run(&["pen", "--demo"]);
    assert!(output.status.success());
    // Sin terminal, cada muestra ocupa una línea sin códigos de color.
    let text = String::from_utf8(output.stdout).unwrap();
    assert_eq!(text.lines().count(), lines.len());
    assert!(!text.contains('\x1b'));
    assert!(
        String::from_utf8(output.stderr)
            .unwrap()
            .contains("Simulación")
    );
}

#[test]
fn the_editor_prepares_missing_profiles() {
    let session = Session::new("editor");
    let root = session.0.join("wacom-deck");
    fs::remove_dir_all(&root).unwrap();
    assert!(session.error(&["edit"]).contains("Falta el editor"));
    assert!(root.join("settings.toml").is_file());
    let profile = root.join("profiles/krita.toml");
    assert_eq!(
        fs::read_to_string(&profile).unwrap(),
        include_str!("../../../Docs/krita.toml")
    );
    // Abrirlo de nuevo, o repetir init, respeta lo que ya existe.
    let changed = fs::read_to_string(&profile).unwrap() + "# Propio\n";
    fs::write(&profile, &changed).unwrap();
    fs::remove_file(root.join("settings.toml")).unwrap();
    session.error(&["edit"]);
    assert!(!root.join("settings.toml").exists());
    session.text(&["init"]);
    session.text(&["init"]);
    assert_eq!(fs::read_to_string(&profile).unwrap(), changed);
    // Una carpeta sin permiso de escritura es un error, no un archivo existente.
    fs::remove_file(root.join("settings.toml")).unwrap();
    fs::set_permissions(&root, fs::Permissions::from_mode(0o500)).unwrap();
    let error = session.error(&["init"]);
    fs::set_permissions(&root, fs::Permissions::from_mode(0o700)).unwrap();
    assert!(error.contains("settings.toml"), "{error}");
    for args in [&["edit", "--otro"][..], &["edit", "--otro", "a.toml"]] {
        assert_eq!(session.error(args), "Uso: wacom-deck edit\n");
    }
}

#[test]
fn profile_names_have_a_length_limit() {
    let session = Session::new("nombres");
    for (length, limit) in [(128, false), (129, true)] {
        let name = "a".repeat(length) + ".toml";
        // La petición no es válida: solo importa si se llega a leer.
        let error = session.error(&["edit", "--create", "krita.toml", &name]);
        assert_eq!(error.contains("Nombre de archivo"), limit, "{error}");
    }
}

#[test]
fn read_only_commands_answer_without_a_service() {
    let session = Session::new("consultas");
    for flag in ["--version", "-V"] {
        let version = concat!("wacom-deck ", env!("CARGO_PKG_VERSION"), "\n");
        assert_eq!(session.text(&[flag]), version);
    }
    let help = session.text(&[]);
    assert!(help.contains("Uso: wacom-deck init"));
    for flag in ["--help", "-h"] {
        assert_eq!(session.text(&[flag]), help);
    }
    assert_eq!(
        session.text(&["profiles"]),
        "Krita · krita, org.kde.krita\n"
    );
    let settings = session.text(&["settings", "krita"]);
    assert!(
        settings.starts_with("[expresskeys]\nhold_ms = "),
        "{settings}"
    );
    assert_eq!(session.text(&["settings"]), settings);
    let error = "Sin perfil para nada\n";
    assert_eq!(session.error(&["settings", "nada"]), error);
    assert_eq!(session.error(&["show", "nada"]), error);
    let error = session.error(&["monitor", "nada"]);
    assert_eq!(error, "El monitor necesita una clase con perfil\n");
    assert!(session.text(&["show", "krita"]).contains("KEY_E"));
    // El resultado depende de si hay una tableta conectada al equipo.
    for command in ["devices", "led"] {
        let output = session.run(&[command]);
        let text = String::from_utf8([output.stdout, output.stderr].concat()).unwrap();
        assert!(!text.is_empty() && !text.contains("Uso:"), "{text}");
    }
}
