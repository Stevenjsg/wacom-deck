//! Carga y validación de perfiles. Solo se consulta el disco al cargar o recargar.
use crate::area::{Fit, Tablet};
use crate::lang::{Language, tr};
use crate::say;
use std::{
    collections::{BTreeMap, HashSet},
    ffi::{CString, c_char, c_int, c_uint},
    fs::{self, File},
    path::{Path, PathBuf},
    process::Command,
    str::Lines,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
    pub expresskeys_ms: u64,
    pub center_ms: u64,
    /// Espera del centro por Bluetooth. Sin la regla de udev que fija el LED, la
    /// PTH-660 avisa de que se ha soltado con un segundo de retraso (INC-022).
    pub bluetooth_center_ms: u64,
    pub notification_ms: u64,
    pub pen_enabled: bool,
    pub language: Language,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            expresskeys_ms: 1000,
            center_ms: 500,
            bluetooth_center_ms: 500,
            notification_ms: 1500,
            pen_enabled: true,
            language: Language::Auto,
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Result<Self, String> {
        Self::load_all(path).map(|(settings, _)| settings)
    }

    /// Ajustes que heredan los perfiles y los que solo son globales.
    fn load_all(path: &Path) -> Result<(Self, Tablet), String> {
        if !path
            .try_exists()
            .map_err(|e| format!("{}: {e}", path.display()))?
        {
            return Ok(Default::default());
        }
        let parse = || {
            let data = decode(path, "settings")?;
            let mut fields = Fields(data.lines());
            let mut settings = fields.settings(Self::default())?;
            settings.language = match fields.text("ui.language")?.as_str() {
                "-" => Language::Auto,
                value => Language::parse(value).ok_or(tr(
                    "ui.language debe ser auto, es o en",
                    "ui.language must be auto, es or en",
                ))?,
            };
            let mut tablet = Tablet::default();
            match fields.text("tablet.area")?.as_str() {
                "-" => (),
                value => {
                    tablet.fit = Fit::parse(value).ok_or(tr(
                        "tablet.area debe ser hyprland, proportional o full",
                        "tablet.area must be hyprland, proportional or full",
                    ))?;
                }
            }
            tablet.output = Some(fields.text("tablet.output")?).filter(|s| s != "-" && s != "auto");
            Ok::<_, String>((settings, tablet))
        };
        parse().map_err(|e| format!("{}: {e}", path.display()))
    }

    /// Espera del centro que corresponde al transporte de la tableta.
    pub fn center_hold(self, device: crate::model::Device) -> u64 {
        if device.bluetooth {
            self.bluetooth_center_ms
        } else {
            self.center_ms
        }
    }

    pub fn json(self) -> String {
        format!(
            r#"{{"expresskeys":{{"hold_ms":{}}},"ring":{{"hold_ms":{},"notification_ms":{}}},"bluetooth":{{"hold_ms":{}}},"pen":{{"enabled":{}}},"ui":{{"language":"{}"}}}}"#,
            self.expresskeys_ms,
            self.center_ms,
            self.notification_ms,
            self.bluetooth_center_ms,
            self.pen_enabled,
            self.language.name()
        )
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Button {
    pub name: String,
    pub keys: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Mode {
    pub name: String,
    pub step: i32,
    pub clockwise: String,
    pub counterclockwise: String,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Layout {
    pub keys: Vec<usize>,
    pub dials: [Vec<usize>; 2],
}

/// Se abre con una ExpressKey y se recorre con el anillo o los diales.
#[derive(Debug, PartialEq, Eq)]
pub struct Menu {
    /// Índice de la acción de `buttons` que se sustituye.
    pub button: usize,
    pub items: Vec<Button>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Profile {
    pub name: String,
    pub applications: Vec<String>,
    pub buttons: Vec<Button>,
    pub settings: Settings,
    pub modes: Vec<Mode>,
    pub layouts: BTreeMap<String, Layout>,
    pub menu: Option<Menu>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Profiles {
    pub settings: Settings,
    pub tablet: Tablet,
    by_name: BTreeMap<String, Profile>,
    classes: BTreeMap<String, String>,
}

impl Profiles {
    pub fn settings_path(path: &Path) -> PathBuf {
        let dir = if path.is_dir() {
            path
        } else {
            path.parent().unwrap_or(Path::new("."))
        };
        if dir.ends_with("profiles") {
            dir.with_file_name("settings.toml")
        } else {
            dir.join("settings.toml")
        }
    }

    pub fn files(path: &Path) -> Result<Vec<PathBuf>, String> {
        let mut files = Vec::new();
        if path.is_dir() {
            for entry in fs::read_dir(path).map_err(|e| format!("{}: {e}", path.display()))? {
                let file = entry.map_err(|e| e.to_string())?.path();
                if file.extension().is_some_and(|ext| ext == "toml")
                    && !file.ends_with("settings.toml")
                    && !file.is_dir()
                {
                    files.push(file);
                }
            }
            files.sort();
        } else {
            files.push(path.to_owned());
        }
        Ok(files)
    }

    /// Acepta un archivo o todos los perfiles TOML del directorio.
    pub fn load(path: &Path) -> Result<Self, String> {
        Self::load_candidate(path, None)
    }

    /// Valida un cambio del editor junto con los demás perfiles antes de publicarlo.
    pub fn load_candidate(path: &Path, candidate: Option<(&Path, &Path)>) -> Result<Self, String> {
        let source = |file: &Path| match candidate {
            Some((target, temp)) if file == target => temp.to_owned(),
            _ => file.to_owned(),
        };
        let mut files = Self::files(path)?;
        if let Some((target, _)) = candidate
            && target.parent() == Some(path)
            && target != Self::settings_path(path)
            && !files.iter().any(|file| file == target)
        {
            // Los perfiles nuevos aún no figuran en el directorio.
            files.push(target.to_owned());
        }
        let (settings, tablet) = Settings::load_all(&source(&Self::settings_path(path)))?;
        if files.is_empty() {
            return Err(say!(
                "{}: no hay perfiles .toml",
                "{}: no .toml profiles",
                path.display()
            ));
        }
        let mut set = Self {
            settings,
            tablet,
            by_name: BTreeMap::new(),
            classes: BTreeMap::new(),
        };
        for file in files {
            let profile = read_profile(&source(&file), settings)
                .map_err(|e| format!("{}: {e}", file.display()))?;
            let id = profile.name.to_lowercase();
            if set.by_name.contains_key(&id) {
                return Err(say!(
                    "{}: perfil duplicado {}",
                    "{}: duplicate profile {}",
                    file.display(),
                    profile.name
                ));
            }
            for class in &profile.applications {
                if let Some(other) = set.classes.insert(class.to_lowercase(), id.clone()) {
                    return Err(say!(
                        "{}: clase duplicada {class} (ya asignada a {other})",
                        "{}: duplicate class {class} (already assigned to {other})",
                        file.display()
                    ));
                }
            }
            set.by_name.insert(id, profile);
        }
        Ok(set)
    }
    /// Todos los ajustes globales, como los guarda el editor.
    pub fn settings_json(&self) -> String {
        let mut json = self.settings.json();
        json.pop();
        format!(r#"{json},"tablet":{}}}"#, self.tablet.json())
    }
    pub fn iter(&self) -> impl Iterator<Item = &Profile> {
        self.by_name.values()
    }
    pub fn find(&self, class: &str) -> Option<&Profile> {
        self.by_name.get(self.classes.get(&class.to_lowercase())?)
    }
}

#[link(name = "evdev")]
unsafe extern "C" {
    fn libevdev_event_code_from_name(event_type: c_uint, name: *const c_char) -> c_int;
}

pub fn key_code(key: &str) -> Result<i32, String> {
    let name = CString::new(key).map_err(|e| e.to_string())?;
    // SAFETY: name es una cadena C válida durante la consulta. EV_KEY es 1 en Linux.
    let code = unsafe { libevdev_event_code_from_name(1, name.as_ptr()) };
    if !key.starts_with("KEY_") || code <= 0 || matches!(key, "KEY_MAX" | "KEY_CNT" | "KEY_UNKNOWN")
    {
        return Err(say!(
            "tecla desconocida o reservada: {key}",
            "unknown or reserved key: {key}"
        ));
    }
    Ok(code)
}

struct Fields<'a>(Lines<'a>);
impl Fields<'_> {
    fn text(&mut self, field: &str) -> Result<String, String> {
        let s = self
            .0
            .next()
            .ok_or_else(|| say!("falta {field}", "missing {field}"))?;
        if s.trim().is_empty() || s != s.trim() {
            return Err(say!(
                "{field}: campo vacío o con espacios en los extremos",
                "{field}: empty field or leading or trailing spaces"
            ));
        }
        Ok(s.to_owned())
    }
    fn number<T: std::str::FromStr>(&mut self, field: &str) -> Result<T, String> {
        self.text(field)?.parse().map_err(|_| {
            say!(
                "{field}: entero fuera de rango",
                "{field}: integer out of range"
            )
        })
    }
    fn delay(&mut self, field: &str, inherited: u64) -> Result<u64, String> {
        let raw = self.text(field)?;
        if raw == "-" {
            return Ok(inherited);
        }
        // QML Timer usa un entero con signo de 32 bits.
        raw.parse::<u64>()
            .ok()
            .filter(|n| (1..=i32::MAX as u64).contains(n))
            .ok_or_else(|| {
                say!(
                    "{field}: se esperan de 1 a {} ms",
                    "{field}: expected 1 to {} ms",
                    i32::MAX
                )
            })
    }

    fn settings(&mut self, inherited: Settings) -> Result<Settings, String> {
        Ok(Settings {
            expresskeys_ms: self.delay("expresskeys.hold_ms", inherited.expresskeys_ms)?,
            center_ms: self.delay("ring.hold_ms", inherited.center_ms)?,
            notification_ms: self.delay("ring.notification_ms", inherited.notification_ms)?,
            bluetooth_center_ms: self.delay("bluetooth.hold_ms", inherited.bluetooth_center_ms)?,
            pen_enabled: match self.text("pen.enabled")?.as_str() {
                "-" => inherited.pen_enabled,
                "True" => true,
                "False" => false,
                _ => {
                    return Err(tr(
                        "pen.enabled debe ser true o false",
                        "pen.enabled must be true or false",
                    )
                    .into());
                }
            },
            language: inherited.language,
        })
    }

    fn list(&mut self, field: &str) -> Result<Vec<String>, String> {
        let n: usize = self.number(field)?;
        if n == 0 {
            return Err(say!("{field}: lista vacía", "{field}: empty list"));
        }
        (0..n).map(|_| self.text(field)).collect()
    }
    fn buttons(&mut self, path: &str, count: usize) -> Result<Vec<Button>, String> {
        let mut buttons = Vec::new();
        for i in 1..=count {
            let name = self.text(&format!("{path}.{i}.name"))?;
            let keys = self.list(&format!("{path}.{i}.keys"))?;
            let mut seen = HashSet::new();
            for key in &keys {
                let code = key_code(key).map_err(|e| format!("{path}.{i}: {e}"))?;
                if !seen.insert(code) {
                    return Err(say!(
                        "{path}.{i}: tecla duplicada {key}",
                        "{path}.{i}: duplicate key {key}"
                    ));
                }
            }
            buttons.push(Button { name, keys });
        }
        Ok(buttons)
    }
    fn key(&mut self, field: &str) -> Result<String, String> {
        let key = self.text(field)?;
        key_code(&key).map_err(|e| format!("{field}: {e}"))?;
        Ok(key)
    }
}

fn decode(path: &Path, kind: &str) -> Result<String, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let out = Command::new("python3")
        .args(["-I", "-S", "-X", "utf8", "-c", include_str!("decode.py")])
        .arg(kind)
        .env("WACOM_DECK_LANG", crate::lang::code())
        .stdin(file)
        .output()
        .map_err(|e| {
            say!(
                "se requiere Python 3.11+ con tomllib: {e}",
                "Python 3.11+ with tomllib is required: {e}"
            )
        })?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).trim().to_owned());
    }
    String::from_utf8(out.stdout).map_err(|e| e.to_string())
}

fn read_profile(path: &Path, defaults: Settings) -> Result<Profile, String> {
    let data = decode(path, "profile")?;
    let mut fields = Fields(data.lines());
    let settings = fields.settings(defaults)?;
    let name = fields.text("profile.name")?;
    let applications = fields.list("profile.applications")?;
    let count = fields.number::<usize>("buttons")?;
    if !(1..=8).contains(&count) {
        return Err(tr(
            "Se admiten de 1 a 8 botones",
            "1 to 8 buttons are supported",
        )
        .into());
    }
    let buttons = fields.buttons("buttons", count)?;
    if fields.text("ring.button")? != "BTN_8" {
        return Err(tr("ring.button debe ser BTN_8", "ring.button must be BTN_8").into());
    }
    let count = fields.number::<usize>("ring.modes")?;
    if count > 16 {
        return Err(tr("Máximo de 16 modos", "At most 16 modes").into());
    }
    let mut modes = Vec::new();
    for i in 0..count {
        let path = format!("ring.modes[{i}]");
        let name = fields.text(&format!("{path}.name"))?;
        let step = fields.number(&format!("{path}.step"))?;
        if !(1..=72).contains(&step) {
            return Err(say!(
                "{path}.step debe estar entre 1 y 72",
                "{path}.step must be between 1 and 72"
            ));
        }
        modes.push(Mode {
            name,
            step,
            clockwise: fields.key(&format!("{path}.clockwise"))?,
            counterclockwise: fields.key(&format!("{path}.counterclockwise"))?,
        });
    }
    let mut layouts = BTreeMap::new();
    for _ in 0..fields.number::<usize>("devices")? {
        let code = fields.text("devices")?;
        let model = crate::model::Model::find(&code)
            .filter(|m| m.code == code)
            .ok_or(tr(
                "Modelo desconocido en devices",
                "Unknown model in devices",
            ))?;
        let mut indexes = |size: usize, limit: usize| -> Result<Vec<usize>, String> {
            let n = fields.number::<usize>("devices")?;
            if n > size {
                return Err(say!(
                    "Demasiados controles en {code}",
                    "Too many controls in {code}"
                ));
            }
            (0..n)
                .map(|_| {
                    let v = fields.number::<usize>("devices")?;
                    if v == 0 || v > limit {
                        return Err(say!(
                            "Asignación fuera de rango en {code}",
                            "Assignment out of range in {code}"
                        ));
                    }
                    Ok(v - 1)
                })
                .collect()
        };
        let keys = indexes(model.keys, buttons.len())?;
        let first = indexes(model.modes, modes.len())?;
        let second = indexes(if model.dials > 1 { model.modes } else { 0 }, modes.len())?;
        layouts.insert(
            code,
            Layout {
                keys,
                dials: [first, second],
            },
        );
    }
    let menu = match fields.number::<usize>("menu.items")? {
        0 => None,
        count => {
            let button = fields.number::<usize>("menu.button")?;
            if !(1..=buttons.len()).contains(&button) {
                return Err(say!(
                    "menu.button debe estar entre 1 y {}",
                    "menu.button must be between 1 and {}",
                    buttons.len()
                ));
            }
            Some(Menu {
                button: button - 1,
                items: fields.buttons("menu.items", count)?,
            })
        }
    };
    Ok(Profile {
        menu,
        name,
        applications,
        buttons,
        settings,
        modes,
        layouts,
    })
}
