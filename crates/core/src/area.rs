//! Zona útil de la tableta. Hyprland la recorta y la asigna a una pantalla. Aquí
//! se calcula para que el trazo conserve la proporción y se aplica en marcha, sin
//! editar la configuración del usuario.
use crate::{lang::tr, model::Model, say};
use std::{
    env, fs,
    io::{self, Read, Write},
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Fit {
    /// No tocar lo que tenga Hyprland.
    #[default]
    Hyprland,
    Proportional,
    Full,
}

impl Fit {
    pub fn parse(name: &str) -> Option<Self> {
        Some(match name {
            "hyprland" => Self::Hyprland,
            "proportional" => Self::Proportional,
            "full" => Self::Full,
            _ => return None,
        })
    }
    pub fn name(self) -> &'static str {
        match self {
            Self::Hyprland => "hyprland",
            Self::Proportional => "proportional",
            Self::Full => "full",
        }
    }
}

/// Sección `[tablet]` de los ajustes globales.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Tablet {
    pub fit: Fit,
    /// Pantalla elegida. Sin ella se respeta la de Hyprland.
    pub output: Option<String>,
}

impl Tablet {
    pub fn json(&self) -> String {
        format!(
            r#"{{"area":"{}","output":{}}}"#,
            self.fit.name(),
            crate::state::quoted(self.output.as_deref().unwrap_or("auto"))
        )
    }
}

pub type Pair = (f64, f64);

/// Opciones `input:tablet` de Hyprland. Las medidas están en milímetros.
#[derive(Debug, Default, Clone, PartialEq)]
pub struct Placement {
    pub output: String,
    pub size: Pair,
    pub position: Pair,
}

impl Placement {
    /// Hyprland devuelve decimales, así que se admite una centésima de diferencia.
    pub fn same(&self, other: &Self) -> bool {
        let near = |a: Pair, b: Pair| (a.0 - b.0).abs() < 0.011 && (a.1 - b.1).abs() < 0.011;
        self.output == other.output
            && near(self.size, other.size)
            && near(self.position, other.position)
    }
}

/// Rectángulo lógico de una pantalla, ya girado y escalado.
#[derive(Debug, Clone, PartialEq)]
pub struct Monitor {
    pub name: String,
    pub description: String,
    pub focused: bool,
    pub position: Pair,
    pub size: Pair,
}

#[derive(Debug, Default, Clone, PartialEq)]
pub struct Desk {
    pub monitors: Vec<Monitor>,
    pub current: Placement,
    pub region: Pair,
    pub transform: i32,
}

impl Desk {
    pub fn monitor(&self, output: &str) -> Option<&Monitor> {
        self.monitors.iter().find(|m| match output {
            "current" => m.focused,
            _ => match output.strip_prefix("desc:") {
                Some(text) => m.description.starts_with(text.trim()),
                None => m.name == output,
            },
        })
    }
    /// Tamaño de la zona de pantalla que cubre la tableta. Sin una pantalla
    /// asignada, Hyprland usa el rectángulo que las contiene a todas.
    pub fn mapped(&self, output: &str) -> Option<Pair> {
        if self.region.0 > 0.0 && self.region.1 > 0.0 {
            return Some(self.region);
        }
        if let Some(monitor) = self.monitor(output) {
            return Some(monitor.size);
        }
        let first = self.monitors.first()?;
        let mut low = first.position;
        let mut high = low;
        for m in &self.monitors {
            low = (low.0.min(m.position.0), low.1.min(m.position.1));
            high = (
                high.0.max(m.position.0 + m.size.0),
                high.1.max(m.position.1 + m.size.1),
            );
        }
        Some((high.0 - low.0, high.1 - low.1))
    }
    /// Medidas de la tableta en los ejes que usa Hyprland.
    pub fn tablet(&self, model: Model) -> Pair {
        let (w, h) = model.mm();
        // Los giros de 90 y 270 grados tienen índice impar.
        if self.transform % 2 == 1 {
            (h, w)
        } else {
            (w, h)
        }
    }
    /// Lo que hay que pedir a Hyprland, a partir de los valores del usuario.
    pub fn place(&self, tablet: &Tablet, model: Model, original: &Placement) -> Option<Placement> {
        // Si la pantalla elegida está desconectada se usa la del usuario.
        let output = tablet
            .output
            .as_deref()
            .filter(|name| self.monitor(name).is_some())
            .unwrap_or(&original.output);
        let full = self.tablet(model);
        let size = match tablet.fit {
            Fit::Hyprland => return None,
            Fit::Full => full,
            Fit::Proportional => {
                let (w, h) = self.mapped(output)?;
                if w <= 0.0 || h <= 0.0 {
                    return None;
                }
                fit(full, w / h)
            }
        };
        Some(Placement {
            output: output.to_owned(),
            size,
            position: (
                hundredths((full.0 - size.0) / 2.0),
                hundredths((full.1 - size.1) / 2.0),
            ),
        })
    }
}

fn hundredths(mm: f64) -> f64 {
    (mm * 100.0).round() / 100.0
}

/// Mayor rectángulo con esa proporción que cabe en la tableta.
pub fn fit((w, h): Pair, aspect: f64) -> Pair {
    if w / h > aspect {
        (hundredths(h * aspect), h)
    } else {
        (w, hundredths(w / aspect))
    }
}

/// Carpeta de la sesión de Hyprland con sus dos sockets.
pub fn instance(runtime: &Path) -> io::Result<PathBuf> {
    let root = runtime.join("hypr");
    if let Some(sig) = env::var_os("HYPRLAND_INSTANCE_SIGNATURE") {
        let path = root.join(sig);
        if path.join(".socket2.sock").exists() {
            return Ok(path);
        }
    }
    // El gestor de usuario puede arrancar antes de que Hyprland importe su entorno.
    let mut paths = fs::read_dir(root)?
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.join(".socket2.sock").exists());
    let path = paths
        .next()
        .ok_or_else(|| io::Error::other(tr("Sin sesión de Hyprland", "No Hyprland session")))?;
    if paths.next().is_some() {
        return Err(io::Error::other(tr(
            "Varias sesiones de Hyprland sin firma activa",
            "Several Hyprland sessions and no active signature",
        )));
    }
    Ok(path)
}

pub fn request(instance: &Path, text: &str) -> io::Result<Vec<u8>> {
    let mut socket = UnixStream::connect(instance.join(".socket.sock"))?;
    let timeout = Some(Duration::from_secs(2));
    socket.set_read_timeout(timeout)?;
    socket.set_write_timeout(timeout)?;
    socket.write_all(text.as_bytes())?;
    let mut data = Vec::new();
    socket.take(1024 * 1024).read_to_end(&mut data)?;
    Ok(data)
}

const QUERY: &str = "[[BATCH]]j/monitors;j/getoption input:tablet:output;\
j/getoption input:tablet:region_size;j/getoption input:tablet:transform;\
j/getoption input:tablet:active_area_size;j/getoption input:tablet:active_area_position";

// Una línea con tabuladores por pantalla y otra por opción, en ese orden.
const FILTER: &str = r#"(.[0][] | select((.mirrorOf // "none") == "none")
  | (if .transform % 2 == 1 then [.height, .width] else [.width, .height] end) as $s
  | ["monitor", .name, .description, .focused, .x, .y, $s[0] / .scale, $s[1] / .scale]),
 ["output", .[1].str], ["region", .[2].vec2[]], ["transform", .[3].int],
 ["size", .[4].vec2[]], ["position", .[5].vec2[]] | @tsv"#;

pub fn query(instance: &Path) -> Result<Desk, String> {
    let data = request(instance, QUERY).map_err(|e| say!("Hyprland: {e}", "Hyprland: {e}"))?;
    parse(&data).ok_or_else(|| {
        tr(
            "Hyprland no indica la zona de la tableta",
            "Hyprland does not report the tablet area",
        )
        .into()
    })
}

fn parse(json: &[u8]) -> Option<Desk> {
    let mut jq = Command::new("jq")
        .args(["-ser", FILTER])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let written = jq.stdin.take()?.write_all(json);
    let out = jq.wait_with_output().ok()?;
    written.ok()?;
    if !out.status.success() {
        return None;
    }
    let mut desk = Desk::default();
    for line in String::from_utf8(out.stdout).ok()?.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        let pair = |i: usize| Some((number(fields.get(i)?)?, number(fields.get(i + 1)?)?));
        match fields[0] {
            "monitor" => desk.monitors.push(Monitor {
                name: fields.get(1)?.to_string(),
                description: fields.get(2)?.to_string(),
                focused: *fields.get(3)? == "true",
                position: pair(4)?,
                size: pair(6)?,
            }),
            // Hyprland escribe así un texto sin valor.
            "output" => {
                desk.current.output = fields.get(1)?.replace("[[EMPTY]]", "");
            }
            "region" => desk.region = pair(1)?,
            "transform" => desk.transform = fields.get(1)?.parse().ok()?,
            "size" => desk.current.size = pair(1)?,
            "position" => desk.current.position = pair(1)?,
            _ => return None,
        }
    }
    Some(desk)
}

fn number(text: &str) -> Option<f64> {
    text.parse().ok().filter(|n: &f64| n.is_finite())
}

/// Cambiar las opciones hasta la siguiente recarga de Hyprland.
pub fn apply(instance: &Path, new: &Placement) -> Result<(), String> {
    let send = |text: String| -> Result<String, String> {
        let answer = request(instance, &text).map_err(|e| format!("Hyprland: {e}"))?;
        Ok(String::from_utf8_lossy(&answer).trim().to_owned())
    };
    let ((w, h), (x, y)) = (new.size, new.position);
    let answer = send(format!(
        "/eval hl.config({{ input = {{ tablet = {{ output = {}, active_area_size = {{ {w}, {h} }}, active_area_position = {{ {x}, {y} }} }} }} }})",
        lua(&new.output)
    ))?;
    if answer == "ok" {
        return Ok(());
    }
    if !answer.contains("lua config manager") && !answer.contains("unknown request") {
        return Err(format!("Hyprland: {answer}"));
    }
    // Configuración clásica de Hyprland, sin Lua.
    let output = if new.output.is_empty() {
        "[[EMPTY]]"
    } else {
        &new.output
    };
    for (option, value) in [
        ("output", output.to_owned()),
        ("active_area_size", format!("{w} {h}")),
        ("active_area_position", format!("{x} {y}")),
    ] {
        let answer = send(format!("/keyword input:tablet:{option} {value}"))?;
        if answer != "ok" {
            return Err(format!("Hyprland: {answer}"));
        }
    }
    Ok(())
}

fn lua(text: &str) -> String {
    let mut out = String::from('"');
    for c in text.chars().filter(|c| !c.is_control()) {
        if matches!(c, '"' | '\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('"');
    out
}

/// Valores del usuario mientras Wacom Deck tiene puestos los suyos. Está en la
/// carpeta de la sesión para poder deshacer el cambio tras reiniciar el servicio.
#[derive(Debug, Clone, PartialEq)]
pub struct Saved {
    pub original: Placement,
    pub applied: Placement,
}

impl Saved {
    fn path(runtime: &Path) -> PathBuf {
        runtime.join("wacom-deck.area")
    }
    fn session(instance: &Path) -> String {
        instance
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned()
    }
    /// Solo cuenta si pertenece a esta sesión y Hyprland sigue con esos valores.
    /// Al recargar su configuración vuelven los del usuario.
    pub fn load(runtime: &Path, instance: &Path, current: &Placement) -> Option<Self> {
        let text = fs::read_to_string(Self::path(runtime)).ok()?;
        let mut lines = text.lines();
        if lines.next()? != Self::session(instance) {
            return None;
        }
        let mut placement = || {
            let output = lines.next()?.to_owned();
            let mut pair = || {
                let (a, b) = lines.next()?.split_once(' ')?;
                Some((number(a)?, number(b)?))
            };
            Some(Placement {
                output,
                size: pair()?,
                position: pair()?,
            })
        };
        let saved = Self {
            original: placement()?,
            applied: placement()?,
        };
        saved.applied.same(current).then_some(saved)
    }
    pub fn store(&self, runtime: &Path, instance: &Path) -> io::Result<()> {
        let mut text = Self::session(instance) + "\n";
        for p in [&self.original, &self.applied] {
            let (size, position) = (p.size, p.position);
            text += &format!(
                "{}\n{} {}\n{} {}\n",
                p.output, size.0, size.1, position.0, position.1
            );
        }
        let path = Self::path(runtime);
        let tmp = path.with_extension("area.tmp");
        fs::write(&tmp, text)?;
        fs::rename(tmp, path)
    }
    pub fn forget(runtime: &Path) {
        let _ = fs::remove_file(Self::path(runtime));
    }
}

/// Dejar Hyprland como piden los ajustes. Devuelve lo aplicado si hubo cambios.
pub fn sync(
    runtime: &Path,
    instance: &Path,
    tablet: &Tablet,
    model: Model,
) -> Result<Option<Placement>, String> {
    if tablet.fit == Fit::Hyprland && !Saved::path(runtime).exists() {
        return Ok(None);
    }
    let desk = query(instance)?;
    let saved = Saved::load(runtime, instance, &desk.current);
    let original = saved.map_or_else(|| desk.current.clone(), |s| s.original);
    let Some(new) = desk.place(tablet, model, &original) else {
        if tablet.fit != Fit::Hyprland {
            return Ok(None);
        }
        if !original.same(&desk.current) {
            if original.size == (0.0, 0.0) {
                // Hyprland no retira el recorte al recibir ceros. Antes hay que
                // pedir la tableta completa.
                let full = Placement {
                    size: desk.tablet(model),
                    ..original.clone()
                };
                apply(instance, &full)?;
            }
            apply(instance, &original)?;
        }
        Saved::forget(runtime);
        return Ok((!original.same(&desk.current)).then_some(original));
    };
    if new.same(&desk.current) {
        return Ok(None);
    }
    // Guardar antes de aplicar permite deshacerlo aunque se corte aquí.
    Saved {
        original,
        applied: new.clone(),
    }
    .store(runtime, instance)
    .map_err(|e| e.to_string())?;
    apply(instance, &new)?;
    Ok(Some(new))
}
