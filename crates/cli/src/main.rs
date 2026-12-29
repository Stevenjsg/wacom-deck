use wacom_deck_core::{lang::tr, say, tell};
mod area;
mod client;
mod editor;
mod monitor;
mod pen;
mod pen_control;
use std::{env, fs, path::PathBuf, process::ExitCode};
use wacom_deck_core::{
    Controls,
    engine::{Action, Engine},
    model::{Device, Model},
    pads,
    profiles::Profiles,
};

const INVENTORY: &str = "/proc/bus/input/devices";
const ISSUES: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/issues");
const HELP: &str = "Wacom Deck · Tabletas gráficas
Uso: wacom-deck init | --version
     wacom-deck devices [--catalog | --models]
     wacom-deck pen [--panel | --json] [--demo]
     wacom-deck area [--json]
     wacom-deck led
     wacom-deck output rust|python
     wacom-deck status [--json]
     wacom-deck watch [--json]
     wacom-deck preview [--ring|--menu] [CLASE] [--json]
     wacom-deck edit
     wacom-deck settings [CLASE]
     wacom-deck profiles [RUTA]
     wacom-deck show CLASE [RUTA]
     wacom-deck monitor CLASE [RUTA]
     wacom-deck simulate CLASE RUTA EVENTO...

RUTA puede ser un TOML o un directorio. Por defecto se usa
$XDG_CONFIG_HOME/wacom-deck/profiles o ~/.config/wacom-deck/profiles.

Eventos simulados: +1 a +8, -1 a -8, 0 a 71, lift, touch:1, leave:1, wait:MS, center:MS, focus:CLASE, reset.
Ejemplo: wacom-deck simulate krita Docs/krita.toml center:100 70 0 4
output cambia el emisor de atajos. monitor y simulate son de solo lectura.";
const HELP_EN: &str = "Wacom Deck · Pen tablets
Usage: wacom-deck init | --version
       wacom-deck devices [--catalog | --models]
       wacom-deck pen [--panel | --json] [--demo]
       wacom-deck area [--json]
       wacom-deck led
       wacom-deck output rust|python
       wacom-deck status [--json]
       wacom-deck watch [--json]
       wacom-deck preview [--ring|--menu] [CLASS] [--json]
       wacom-deck edit
       wacom-deck settings [CLASS]
       wacom-deck profiles [PATH]
       wacom-deck show CLASS [PATH]
       wacom-deck monitor CLASS [PATH]
       wacom-deck simulate CLASS PATH EVENT...

PATH can be a TOML file or a directory. The default is
$XDG_CONFIG_HOME/wacom-deck/profiles or ~/.config/wacom-deck/profiles.

Simulated events: +1 to +8, -1 to -8, 0 to 71, lift, touch:1, leave:1, wait:MS, center:MS, focus:CLASS, reset.
Example: wacom-deck simulate krita Docs/krita.toml center:100 70 0 4
output switches the shortcut emitter. monitor and simulate are read only.";

// En instalaciones de usuario y de sistema, bin y share comparten prefijo.
fn resources() -> Result<PathBuf, String> {
    let exe = env::current_exe().map_err(|e| e.to_string())?;
    if let Some(bin) = exe.parent().filter(|p| p.ends_with("bin"))
        && let Some(prefix) = bin.parent()
    {
        return Ok(prefix.join("share/wacom-deck"));
    }
    Ok(
        PathBuf::from(env::var_os("HOME").ok_or(tr("Falta HOME", "HOME is not set"))?)
            .join(".local/share/wacom-deck"),
    )
}

fn main() -> ExitCode {
    let args: Vec<_> = env::args().skip(1).collect();
    match run(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}

fn run(args: &[String]) -> Result<(), String> {
    let Some((cmd, rest)) = args.split_first() else {
        println!("{}", tr(HELP, HELP_EN));
        return Ok(());
    };
    let (class, path, events) = match (cmd.as_str(), rest) {
        ("init", []) => return editor::init(),
        ("--version" | "-V", []) => {
            println!("wacom-deck {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        ("-h" | "--help", []) => {
            println!("{}", tr(HELP, HELP_EN));
            return Ok(());
        }
        ("output", [mode]) if matches!(mode.as_str(), "rust" | "python") => {
            use std::os::unix::process::CommandExt;
            let path = crate::resources()?.join("switch-output.sh");
            return Err(say!(
                "No se pudo iniciar el cambio: {}",
                "Could not start the switch: {}",
                std::process::Command::new(path)
                    .env("WACOM_DECK_LANG", wacom_deck_core::lang::code())
                    .env(
                        "WACOM_DECK_CLI",
                        env::current_exe().map_err(|e| e.to_string())?
                    )
                    .arg(mode)
                    .exec()
            ));
        }
        ("status", []) => return client::read(false, false),
        ("status", [flag]) if flag == "--json" => return client::read(false, true),
        ("watch", []) => return client::read(true, false),
        ("watch", [flag]) if flag == "--json" => return client::read(true, true),
        ("edit", args) => return editor::run(args),
        ("preview", args) => return preview(args),
        ("pen", args) => return pen::run(args),
        ("devices", []) => return devices(),
        ("devices", [flag]) if flag == "--models" => {
            for model in wacom_deck_core::model::MODELS {
                tell!(
                    "{} · {} · Teclas {} · Controles de giro {} · Modos {} · {}",
                    "{} · {} · Keys {} · Rotary controls {} · Modes {} · {}",
                    model.code,
                    wacom_deck_core::model::description(*model)
                        .as_deref()
                        .unwrap_or("Wacom"),
                    model.keys,
                    model.dials,
                    model.modes,
                    if model.bt.is_some() {
                        "USB / Bluetooth"
                    } else {
                        "USB"
                    }
                );
            }
            return Ok(());
        }
        ("devices", [flag]) if flag == "--catalog" => {
            println!("{}", wacom_deck_core::model::catalog());
            return Ok(());
        }
        ("area", []) => return area::show(),
        ("area", [flag]) if flag == "--json" => return area::json(),
        ("led", []) => return led(),
        ("settings", [] | [_]) => {
            let profiles = Profiles::load(&wacom_deck_core::profile_dir()?)?;
            let s = match rest.first() {
                None => profiles.settings,
                Some(class) => {
                    profiles
                        .find(class)
                        .ok_or_else(|| say!("Sin perfil para {class}", "No profile for {class}"))?
                        .settings
                }
            };
            println!(
                "[expresskeys]\nhold_ms = {}\n\n[ring]\nhold_ms = {}\nnotification_ms = {}\n\n[bluetooth]\nhold_ms = {}\n\n[pen]\nenabled = {}",
                s.expresskeys_ms,
                s.center_ms,
                s.notification_ms,
                s.bluetooth_center_ms,
                s.pen_enabled
            );
            return Ok(());
        }
        ("profiles", [] | [_]) => (None, rest.first(), &[][..]),
        ("show" | "monitor", [class] | [class, _]) => (Some(class), rest.get(1), &[][..]),
        ("simulate", [class, path, events @ ..]) if !events.is_empty() => {
            (Some(class), Some(path), events)
        }
        _ => return Err(tr(HELP, HELP_EN).into()),
    };
    let path = match path {
        Some(p) => PathBuf::from(p),
        None => wacom_deck_core::profile_dir()?,
    };
    let initial = (cmd == "monitor")
        .then(|| wacom_deck_core::config::stamp(&path))
        .transpose()?;
    let profiles = Profiles::load(&path)?;
    let Some(class) = class else {
        for profile in profiles.iter() {
            println!("{} · {}", profile.name, profile.applications.join(", "));
        }
        return Ok(());
    };
    let mut engine = Engine::new(profiles);
    engine.select(simulated_device()?);
    engine.focus(class);
    if let Some(initial) = initial {
        return monitor::run(&mut engine, path, initial);
    }
    if events.is_empty() {
        if engine.profile().is_none() {
            return Err(say!("Sin perfil para {class}", "No profile for {class}"));
        }
        show_map(&engine);
    } else {
        tell!(
            "Simulación sin salida de teclado",
            "Simulation without keyboard output"
        );
        status(&engine);
        let mut now = 0;
        for event in events {
            let previous = (engine.contacts(), engine.map_visible());
            let before = engine.menu().map(|(_, selected)| selected);
            let actions = simulate(&mut engine, event, &mut now)?;
            show_menu(&engine, before);
            render(&engine, actions);
            if previous.1 && engine.map_visible() && previous.0 != engine.contacts() {
                show_map(&engine);
            }
            if event.starts_with("focus:") {
                status(&engine);
            }
        }
    }
    Ok(())
}

fn show_map(engine: &Engine) {
    let Some(profile) = engine.profile() else {
        return;
    };
    status(engine);
    println!("{} · ExpressKeys", profile.name);
    for i in 0..engine.key_count() {
        let b = engine.assignment(i).unwrap();
        let mark = if engine.contacts() & (1 << i) != 0 {
            "●"
        } else {
            " "
        };
        if engine.opens_menu(i) {
            tell!("{mark} {}  Menú radial", "{mark} {}  Radial menu", i + 1);
            continue;
        }
        println!("{mark} {}  {} · {}", i + 1, b.name, b.keys.join(" + "));
    }
    if let Some(menu) = &profile.menu
        && (0..engine.key_count()).any(|i| engine.opens_menu(i))
    {
        tell!("Menú radial", "Radial menu");
        for (i, item) in menu.items.iter().enumerate() {
            println!("{}  {} · {}", i + 1, item.name, item.keys.join(" + "));
        }
    }
    if engine.total() == 0 {
        return;
    }
    if engine.device.raw() {
        tell!(
            "Apoyar el dedo {} ms en una ExpressKey o mantener pulsado el centro {} ms",
            "Rest a finger on an ExpressKey for {} ms or hold the center for {} ms",
            profile.settings.expresskeys_ms,
            profile.settings.center_hold(engine.device)
        );
    } else {
        tell!(
            "Mantener pulsado el centro {} ms para consultar el mapa",
            "Hold the center for {} ms to show the map",
            profile.settings.center_hold(engine.device)
        );
    }
    for dial in 0..engine.device.model.dials {
        if engine.device.model.relative {
            println!("Dial {}", dial + 1);
        } else {
            println!("Touch Ring");
        }
        for i in 0..engine.total() {
            if let Some(m) = engine.assigned_mode(dial, i) {
                println!(
                    "{}  {} · ↻ {} · ↺ {}",
                    i + 1,
                    m.name,
                    m.clockwise,
                    m.counterclockwise
                );
            }
        }
    }
}

fn show_menu(engine: &Engine, before: Option<Option<usize>>) {
    let current = engine.menu();
    if current.map(|(_, selected)| selected) == before {
        return;
    }
    match current {
        Some((menu, Some(i))) => tell!(
            "Menú · {} · {}",
            "Menu · {} · {}",
            i + 1,
            menu.items[i].name
        ),
        Some((_, None)) => tell!("Menú abierto", "Menu open"),
        None => tell!("Menú cerrado", "Menu closed"),
    }
}

fn render(engine: &Engine, actions: Vec<Action>) {
    for action in actions {
        match action {
            Action::Press(key) => println!("↓ {key}"),
            Action::Release(key) => println!("↑ {key}"),
            Action::ShowMap => show_map(engine),
            Action::HideMap => tell!("Ocultar mapa", "Hide map"),
            Action::ModeChanged(_) => status(engine),
        }
    }
}
fn status(engine: &Engine) {
    if let (Some(p), Some((n, m))) = (engine.profile(), engine.mode()) {
        println!("{} · {n}/{} · {}", p.name, engine.total(), m.name);
    } else if let Some(p) = engine.profile() {
        println!("{} · ExpressKeys", p.name);
    } else {
        tell!(
            "Sin perfil · atajos suspendidos",
            "No profile · shortcuts suspended"
        );
    }
}

fn simulate(engine: &mut Engine, event: &str, now: &mut u64) -> Result<Vec<Action>, String> {
    let invalid = || say!("Evento no válido: {event}", "Invalid event: {event}");
    if let Some(number) = event
        .strip_prefix("touch:")
        .or_else(|| event.strip_prefix("leave:"))
    {
        let n = number
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=engine.key_count()).contains(n))
            .ok_or_else(invalid)?;
        let bit = 1 << (n - 1);
        let mask = if event.starts_with("touch:") {
            engine.contacts() | bit
        } else {
            engine.contacts() & !bit
        };
        return Ok(engine.set_contacts(mask, *now));
    }
    for dial in 0..engine.device.model.dials {
        if let Some(raw) = event.strip_prefix(&format!("dial{}:", dial + 1)) {
            if raw == "center" {
                engine.dial_down(dial, *now);
                return Ok(engine.dial_up(dial, *now));
            }
            return Ok(engine.turn(dial, raw.parse().map_err(|_| invalid())?));
        }
    }
    if event == "lift" {
        engine.lift();
        return Ok(vec![]);
    }
    if event == "reset" {
        return Ok(engine.reset());
    }
    if let Some(class) = event.strip_prefix("focus:") {
        return Ok(engine.focus(class));
    }
    if let Some(ms) = event
        .strip_prefix("wait:")
        .or_else(|| event.strip_prefix("center:"))
    {
        let duration = ms.parse().map_err(|_| invalid())?;
        let center = event.starts_with("center:");
        if center {
            engine.center_down(*now);
        }
        *now = now.saturating_add(duration);
        let mut actions = engine.tick(*now);
        if center {
            actions.extend(engine.center_up(*now));
        }
        return Ok(actions);
    }
    if let Some(n) = event.strip_prefix(['+', '-']) {
        let n = n
            .parse()
            .ok()
            .filter(|n| (1..=engine.key_count()).contains(n))
            .ok_or_else(invalid)?;
        return Ok(engine.button(n, event.starts_with('+')));
    }
    let position = event.parse().ok().filter(|&p| p < 72).ok_or_else(invalid)?;
    Ok(engine.ring(position))
}

fn led() -> Result<(), String> {
    use wacom_deck_core::usb;
    let path = usb::led_selector(&usb::device()?).map_err(|e| {
        say!(
            "Selector LED no disponible: {e}",
            "LED selector unavailable: {e}"
        )
    })?;
    let selected = usb::selected_led(&path)
        .map_err(|e| say!("Lectura del LED: {e}", "Reading the LED: {e}"))?;
    let access = match fs::OpenOptions::new().write(true).open(&path) {
        Ok(_) => tr("Lectura y escritura", "Read and write"),
        Err(_) => tr("Solo lectura", "Read only"),
    };
    tell!(
        "LED físico · {selected}/4 · {access}\n{}",
        "Physical LED · {selected}/4 · {access}\n{}",
        path.display()
    );
    Ok(())
}

fn devices() -> Result<(), String> {
    let inventory = fs::read_to_string(INVENTORY).map_err(|e| {
        say!(
            "No se pudo leer {INVENTORY}: {e}",
            "Could not read {INVENTORY}: {e}"
        )
    })?;
    let mut devices = pads(&inventory).peekable();
    if devices.peek().is_none() {
        tell!(
            "Linux no muestra ningún pad del catálogo de Wacom Deck.",
            "Linux does not list any pad from the Wacom Deck catalog."
        );
    }
    for pad in devices {
        tell!(
            "{} · {} · 056a:{} · {} · /dev/input/{} · Teclas {} · Controles de giro {} · {} · {}",
            "{} · {} · 056a:{} · {} · /dev/input/{} · Keys {} · Rotary controls {} · {} · {}",
            pad.name,
            pad.device.model.code,
            pad.product,
            pad.device.bus(),
            pad.event,
            pad.device.model.keys,
            pad.device.model.dials,
            if pad.device.raw() { "hidraw" } else { "evdev" },
            if pad.device.verified() {
                tr("validado", "verified")
            } else if pad.device.allowed() {
                tr("experimental habilitado", "experimental enabled")
            } else {
                tr("experimental · solo lectura", "experimental · read only")
            }
        );
        if let Some(found) = pad.declared {
            println!(
                "{}",
                comparison(found, Controls::expected(pad.device.model))
            );
        }
    }
    Ok(())
}

/// Comparar lo que declara Linux con el catálogo que usa el lector.
fn comparison(found: Controls, expected: Controls) -> String {
    let list = |c: Controls| {
        say!(
            "Botones {} · Anillos {} · Diales {}",
            "Buttons {} · Rings {} · Dials {}",
            c.buttons,
            c.rings,
            c.dials
        )
    };
    let shown = list(found);
    if found == expected {
        return say!(
            "  Linux declara · {shown} · Coincide con el catálogo",
            "  Linux declares · {shown} · Matches the catalog"
        );
    }
    let wanted = list(expected);
    say!(
        "  Linux declara · {shown}\n  No coincide con el catálogo · {wanted}\n  Los atajos pueden salir cambiados. Copia estas líneas en {ISSUES}",
        "  Linux declares · {shown}\n  Does not match the catalog · {wanted}\n  Shortcuts may be mixed up. Copy these lines to {ISSUES}"
    )
}

fn simulated_device() -> Result<Device, String> {
    let mut device = Device::default();
    if let Ok(code) = env::var("WACOM_DECK_MODEL") {
        device.model = Model::find(&code).ok_or(tr(
            "Modelo desconocido. Consulta devices --catalog",
            "Unknown model. See devices --catalog",
        ))?;
    }
    match env::var("WACOM_DECK_TRANSPORT").as_deref() {
        Ok("bluetooth") if device.model.bt.is_some() => device.bluetooth = true,
        Ok("usb") | Err(_) => (),
        _ => {
            return Err(tr(
                "Transporte no disponible para este modelo",
                "Transport not available for this model",
            )
            .into());
        }
    }
    Ok(device)
}

fn preview(args: &[String]) -> Result<(), String> {
    let ring = args.first().is_some_and(|s| s == "--ring");
    let menu = args.first().is_some_and(|s| s == "--menu");
    let args = &args[usize::from(ring || menu)..];
    let json = args.last().is_some_and(|s| s == "--json");
    let class = match &args[..args.len() - usize::from(json)] {
        [] => "krita",
        [class] => class.as_str(),
        _ => {
            return Err(tr(
                "Uso: wacom-deck preview [--ring|--menu] [CLASE] [--json]",
                "Usage: wacom-deck preview [--ring|--menu] [CLASS] [--json]",
            )
            .into());
        }
    };
    let profiles = Profiles::load(&wacom_deck_core::profile_dir()?)?;
    if profiles.find(class).is_none() {
        return Err(say!("Sin perfil para {class}", "No profile for {class}"));
    }
    let profile = profiles.find(class).unwrap();
    let modes = profile.modes.len();
    let sectors = profile.menu.as_ref().map_or(0, |m| m.items.len());
    let mut state = wacom_deck_core::state::State::new(profiles);
    state.focus(Some(class.to_owned()));
    let device = simulated_device()?;
    state.select(device);
    use wacom_deck_core::hid::{Battery, PadReport};
    let sample = if menu {
        let key = state.menu_key().ok_or(tr(
            "El perfil no tiene un menú radial para este modelo. Configúralo en wacom-deck edit",
            "The profile has no radial menu for this model. Set it up in wacom-deck edit",
        ))?;
        let held = PadReport {
            pressed: 1 << key,
            ..Default::default()
        };
        state.report(held, 0);
        let mut frames = state.snapshot();
        for i in 0..sectors {
            let report = if device.model.relative {
                PadReport {
                    turns: [1, 0],
                    ..held
                }
            } else {
                PadReport {
                    ring: Some(((18 + i * 72 / sectors) % 72) as u8),
                    ..held
                }
            };
            state.report(report, 0);
            frames += &state.snapshot();
        }
        state.report(PadReport::default(), 0);
        frames + &state.snapshot()
    } else if ring {
        // El motor simulado solo produce JSON. No se abre el teclado ni el pad.
        state.set_native(true);
        let mut pairs = Vec::new();
        let total = device.model.modes.min(modes);
        if total < 2 {
            return Err(tr(
                "Este modelo no cambia de modo",
                "This model does not switch modes",
            )
            .into());
        }
        for ms in 0..total as u64 {
            state.report(
                PadReport {
                    center: true,
                    ..Default::default()
                },
                ms,
            );
            let down = state.snapshot();
            state.report(PadReport::default(), ms);
            pairs.push(down + &state.snapshot());
        }
        pairs.rotate_right(1);
        pairs.concat()
    } else {
        state.report(
            PadReport {
                contacts: u8::from(device.raw()),
                pressed: u8::from(!device.raw()),
                battery: device.bluetooth.then_some(Battery {
                    percent: 80,
                    charging: false,
                }),
                ..Default::default()
            },
            0,
        );
        if let Some(deadline) = state.deadline() {
            state.tick(deadline);
        }
        state.snapshot()
    };
    if json {
        print!("{sample}");
        return Ok(());
    }
    let path = crate::resources()?.join("ui/preview.qml");
    if !path.is_file() {
        return Err(tr(
            "Falta el panel. Ejecuta ./packaging/install-user.sh",
            "The panel is missing. Run ./packaging/install-user.sh",
        )
        .into());
    }
    let status = std::process::Command::new("qs")
        .arg("-p")
        .arg(path)
        .env("WACOM_DECK_PREVIEW", sample)
        .env("WACOM_DECK_PREVIEW_KIND", if menu { "menu" } else { "" })
        .status()
        .map_err(|e| format!("Quickshell: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(tr(
            "No se pudo mostrar la vista previa",
            "Could not show the preview",
        )
        .into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn devices_say_whether_the_tablet_matches_the_catalog() {
        let expected = Controls::expected(Model::find("PTK670").unwrap());
        let shown = tr(
            "  Linux declara · Botones 10 · Anillos 0 · Diales 2",
            "  Linux declares · Buttons 10 · Rings 0 · Dials 2",
        );
        let line = comparison(expected, expected);
        let end = tr(" · Coincide con el catálogo", " · Matches the catalog");
        assert_eq!(line, format!("{shown}{end}"));
        // Una diferencia muestra las dos listas y dónde comunicarla.
        let other = Controls::expected(Model::find("PTH-460").unwrap());
        let text = comparison(expected, other);
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines.len(), 3, "{text}");
        assert_eq!(lines[0], shown);
        let wanted = tr(
            "Botones 7 · Anillos 1 · Diales 0",
            "Buttons 7 · Rings 1 · Dials 0",
        );
        assert!(lines[1].ends_with(wanted), "{text}");
        assert!(lines[2].ends_with("github.com/Stevenjsg/wacom-deck/issues"));
    }
}
