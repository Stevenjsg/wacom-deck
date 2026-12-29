//! Zona activa contra un Hyprland simulado que conserva las opciones.
use std::{
    fs,
    io::{Read, Write},
    os::unix::net::UnixListener,
    path::PathBuf,
    sync::{Arc, Mutex},
    thread,
};
use wacom_deck_core::{
    area::{Desk, Fit, Monitor, Pair, Placement, Saved, Tablet, apply, fit, query, sync},
    model::{M, Model},
};

type Options = Arc<Mutex<Placement>>;

struct Session {
    runtime: PathBuf,
    instance: PathBuf,
    options: Options,
    requests: Arc<Mutex<Vec<String>>>,
}

fn numbers(text: &str) -> Pair {
    let mut parts = text
        .split([',', ' '])
        .filter(|s| !s.is_empty())
        .map(|s| s.parse().unwrap());
    (parts.next().unwrap(), parts.next().unwrap())
}

impl Session {
    /// Con `lua` responde como la configuración nueva. Sin él, como la clásica.
    fn new(name: &str, lua: bool, user: Placement) -> Self {
        let runtime = std::env::temp_dir().join(format!("wd-area-{name}-{}", std::process::id()));
        let instance = runtime.join("hypr/prueba");
        fs::create_dir_all(&instance).unwrap();
        let listener = UnixListener::bind(instance.join(".socket.sock")).unwrap();
        let options: Options = Arc::new(Mutex::new(user));
        let requests = Arc::new(Mutex::new(Vec::new()));
        let (state, seen) = (options.clone(), requests.clone());
        thread::spawn(move || {
            for socket in listener.incoming() {
                let mut socket = socket.unwrap();
                let mut buffer = [0; 4096];
                let size = socket.read(&mut buffer).unwrap();
                let text = String::from_utf8_lossy(&buffer[..size]).into_owned();
                let mut now = state.lock().unwrap();
                let answer = answer(&text, lua, &mut now);
                if !text.starts_with("[[BATCH]]") {
                    seen.lock().unwrap().push(text);
                }
                socket.write_all(answer.as_bytes()).unwrap();
            }
        });
        Self {
            runtime,
            instance,
            options,
            requests,
        }
    }
    fn sync(&self, fit: Fit, output: Option<&str>) -> Option<Placement> {
        let tablet = Tablet {
            fit,
            output: output.map(str::to_owned),
        };
        sync(&self.runtime, &self.instance, &tablet, M).unwrap()
    }
    fn now(&self) -> Placement {
        self.options.lock().unwrap().clone()
    }
    fn requests(&self) -> usize {
        self.requests.lock().unwrap().len()
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.runtime);
    }
}

fn answer(text: &str, lua: bool, now: &mut Placement) -> String {
    if text.starts_with("[[BATCH]]") {
        let output = if now.output.is_empty() {
            "[[EMPTY]]"
        } else {
            &now.output
        };
        return [
            r#"[{"name":"eDP-1","description":"Panel A","focused":true,"x":0,"y":0,"width":1920,"height":1080,"scale":1.0,"transform":0,"mirrorOf":"none"},
              {"name":"DP-1","description":"Marca \"B\"","focused":false,"x":1920,"y":0,"width":2560,"height":1440,"scale":2.0,"transform":1,"mirrorOf":"none"},
              {"name":"DP-2","description":"Copia","focused":false,"x":9000,"y":0,"width":800,"height":600,"scale":1.0,"transform":0,"mirrorOf":"0"}]"#
                .to_owned(),
            format!(r#"{{"option":"input:tablet:output","str":"{output}","set":true}}"#),
            r#"{"option":"input:tablet:region_size","vec2":[0,0],"set":false}"#.to_owned(),
            r#"{"option":"input:tablet:transform","int":0,"set":false}"#.to_owned(),
            format!(r#"{{"vec2":[{},{}]}}"#, now.size.0, now.size.1),
            format!(r#"{{"vec2":[{},{}]}}"#, now.position.0, now.position.1),
        ]
        .join("\n\n\n");
    }
    if let Some(code) = text.strip_prefix("/eval ") {
        if !lua {
            return "eval is only supported with the lua config manager".into();
        }
        let after = |key: &str| code.split_once(&format!("{key} = ")).unwrap().1;
        let braces = |key| numbers(after(key).split(['{', '}']).nth(1).unwrap());
        now.output = after("output").split('"').nth(1).unwrap().to_owned();
        now.size = braces("active_area_size");
        now.position = braces("active_area_position");
        return "ok".into();
    }
    assert!(!lua, "keyword no existe con Lua: {text}");
    let rest = text.strip_prefix("/keyword input:tablet:").unwrap();
    let (option, value) = rest.split_once(' ').unwrap();
    match option {
        "output" => now.output = value.replace("[[EMPTY]]", ""),
        "active_area_size" => now.size = numbers(value),
        "active_area_position" => now.position = numbers(value),
        _ => return "invalid option".into(),
    }
    "ok".into()
}

fn placement(output: &str, size: Pair, position: Pair) -> Placement {
    Placement {
        output: output.into(),
        size,
        position,
    }
}

#[test]
fn the_area_keeps_the_aspect_ratio_inside_the_tablet() {
    assert_eq!(fit((224.0, 148.0), 16.0 / 9.0), (224.0, 126.0));
    // Una pantalla vertical limita el ancho.
    assert_eq!(fit((224.0, 148.0), 9.0 / 16.0), (83.25, 148.0));
    for model in wacom_deck_core::model::MODELS {
        for aspect in [9.0 / 16.0, 4.0 / 3.0, 16.0 / 10.0, 16.0 / 9.0, 43.0 / 18.0] {
            let (full, area) = (model.mm(), fit(model.mm(), aspect));
            assert!(area.0 <= full.0 && area.1 <= full.1);
            assert!(area.0 == full.0 || area.1 == full.1);
            assert!((area.0 / area.1 / aspect - 1.0).abs() < 0.001);
        }
    }
}

#[test]
fn hyprland_state_uses_logical_sizes_and_ignores_mirrors() {
    let s = Session::new("estado", true, placement("", (0.0, 0.0), (0.0, 0.0)));
    let desk = query(&s.instance).unwrap();
    assert_eq!(desk.monitors.len(), 2);
    // Girada y con escala 2.
    assert_eq!(desk.monitor("DP-1").unwrap().size, (720.0, 1280.0));
    assert_eq!(desk.monitor("current").unwrap().name, "eDP-1");
    assert_eq!(desk.monitor("desc:Marca").unwrap().name, "DP-1");
    assert_eq!(desk.current.output, "");
    assert_eq!(desk.mapped("DP-1"), Some((720.0, 1280.0)));
    // Sin pantalla asignada cuenta el rectángulo que las contiene a todas.
    assert_eq!(desk.mapped(""), Some((2640.0, 1280.0)));
    assert_eq!(desk.mapped("desconectada"), Some((2640.0, 1280.0)));
}

#[test]
fn region_and_rotation_change_the_result() {
    let monitor = Monitor {
        name: "eDP-1".into(),
        description: String::new(),
        focused: true,
        position: (0.0, 0.0),
        size: (1920.0, 1080.0),
    };
    let mut desk = Desk {
        monitors: vec![monitor],
        ..Desk::default()
    };
    let tablet = Tablet {
        fit: Fit::Proportional,
        output: None,
    };
    let place = |desk: &Desk| desk.place(&tablet, M, &Placement::default()).unwrap();
    assert_eq!(place(&desk).size, (224.0, 126.0));
    desk.region = (500.0, 500.0);
    assert_eq!(place(&desk).size, (148.0, 148.0));
    assert_eq!(place(&desk).position, (38.0, 0.0));
    desk.region = (0.0, 0.0);
    desk.transform = 1;
    assert_eq!(place(&desk).size, (148.0, 83.25));
    assert_eq!(place(&desk).position, (0.0, 70.38));
    // Sin pantallas no hay proporción que calcular.
    assert!(
        Desk::default()
            .place(&tablet, M, &Placement::default())
            .is_none()
    );
}

#[test]
fn nothing_is_requested_by_default() {
    let s = Session::new(
        "inicial",
        true,
        placement("eDP-1", (224.0, 126.0), (0.0, 11.0)),
    );
    assert_eq!(s.sync(Fit::Hyprland, Some("DP-1")), None);
    assert_eq!(s.requests(), 0);
    // Si el usuario ya tiene esa zona tampoco hay nada que cambiar.
    assert_eq!(s.sync(Fit::Proportional, None), None);
    assert_eq!(s.requests(), 0);
}

#[test]
fn user_values_come_back() {
    for lua in [true, false] {
        let user = placement("eDP-1", (100.0, 50.5), (3.25, 4.0));
        let s = Session::new(if lua { "lua" } else { "clasica" }, lua, user.clone());
        assert!(s.sync(Fit::Proportional, None).is_some());
        assert_eq!(s.now(), placement("eDP-1", (224.0, 126.0), (0.0, 11.0)));
        // Un segundo cambio no confunde los valores propios con los del usuario.
        s.sync(Fit::Full, Some("DP-1"));
        assert_eq!(s.now(), placement("DP-1", (224.0, 148.0), (0.0, 0.0)));
        s.sync(Fit::Full, None);
        assert_eq!(s.now().output, "eDP-1");
        // Una pantalla desconectada equivale a la del usuario.
        assert_eq!(s.sync(Fit::Full, Some("HDMI-A-1")), None);
        assert_eq!(s.sync(Fit::Hyprland, None), Some(user.clone()));
        assert_eq!(s.now(), user);
        assert_eq!(s.sync(Fit::Hyprland, None), None);
    }
}

#[test]
fn an_empty_area_is_restored_through_the_full_tablet() {
    let s = Session::new("ceros", true, Placement::default());
    s.sync(Fit::Proportional, Some("eDP-1"));
    let before = s.requests();
    s.sync(Fit::Hyprland, None);
    assert_eq!(s.now(), Placement::default());
    // Hyprland conserva el recorte anterior si solo recibe ceros.
    let requests = s.requests.lock().unwrap();
    assert_eq!(requests.len(), before + 2);
    assert!(requests[before].contains("active_area_size = { 224, 148 }"));
    assert!(requests[before + 1].contains("active_area_size = { 0, 0 }"));
}

#[test]
fn a_reload_brings_new_user_values() {
    let s = Session::new("recarga", true, Placement::default());
    s.sync(Fit::Proportional, Some("eDP-1"));
    let edited = placement("DP-1", (90.0, 60.0), (1.0, 2.0));
    *s.options.lock().unwrap() = edited.clone();
    assert!(Saved::load(&s.runtime, &s.instance, &edited).is_none());
    s.sync(Fit::Proportional, Some("eDP-1"));
    assert_eq!(s.now().size, (224.0, 126.0));
    s.sync(Fit::Hyprland, None);
    assert_eq!(s.now(), edited);
    // Lo guardado en otra sesión de Hyprland no sirve en esta.
    let saved = Saved {
        original: Placement::default(),
        applied: edited.clone(),
    };
    saved
        .store(&s.runtime, &s.runtime.join("hypr/otra"))
        .unwrap();
    assert!(Saved::load(&s.runtime, &s.instance, &edited).is_none());
    s.sync(Fit::Hyprland, None);
    assert_eq!(s.now(), edited);
}

#[test]
fn output_names_are_quoted_and_errors_reported() {
    let s = Session::new("nombres", true, Placement::default());
    apply(&s.instance, &placement("a\\b\n", (1.0, 1.0), (0.0, 0.0))).unwrap();
    assert!(s.requests.lock().unwrap()[0].contains(r#"output = "a\\b","#));
    let missing = s.runtime.join("hypr/cerrada");
    assert!(query(&missing).is_err());
    let tablet = Tablet {
        fit: Fit::Full,
        output: None,
    };
    let model = Model::find("PTK670").unwrap();
    assert!(sync(&s.runtime, &missing, &tablet, model).is_err());
}
