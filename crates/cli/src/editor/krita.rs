//! Integración nativa de Krita. El servicio de eventos no interviene.
use super::{editor_lock, original, write_new};
use std::{
    env, fs,
    hash::{DefaultHasher, Hash, Hasher},
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};
use wacom_deck_core::lang::tr;
use wacom_deck_core::state::quoted;

const CURVE: &str = "tabletPressureCurve";
const PROFILE: &str = "currentInputProfile";
const ACTIONS: [(&str, u8); 4] = [
    ("", 0),
    ("Pan Canvas", 0),
    ("Alternate Invocation", 4),
    ("Show Popup Widget", 0),
];
fn conflict() -> &'static str {
    tr(
        "Krita cambió fuera del editor. Recarga antes de aplicar.",
        "Krita changed outside the editor. Reload before applying.",
    )
}

fn point(value: &str) -> Option<[f64; 2]> {
    let parse = |s: &str| {
        let (x, y) = s.split_once(',')?;
        Some([x.parse::<f64>().ok()?, y.parse::<f64>().ok()?])
    };
    let pairs = value
        .trim_end_matches(';')
        .split(';')
        .map(parse)
        .collect::<Option<Vec<_>>>()?;
    match pairs.as_slice() {
        [[0., 0.], [1., 1.]] => Some([0.5, 0.5]),
        [[0., 0.], [x, y], [1., 1.]] if *x > 0. && *x < 1. && (0.0..=1.0).contains(y) => {
            Some([*x, *y])
        }
        _ => None,
    }
}

// Solo claves únicas y sin escapes en la sección global de kritarc.
fn field<'a>(text: &'a str, key: &str) -> Option<&'a str> {
    let mut values = text
        .lines()
        .take_while(|line| !line.trim_start().starts_with('['))
        .filter_map(|line| line.strip_prefix(key)?.strip_prefix('='));
    let value = values.next()?;
    (values.next().is_none() && !value.is_empty() && !value.contains(['\\', '\r', '\0']))
        .then_some(value)
}

fn input_dir() -> Result<PathBuf, String> {
    let data = env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".local/share")))
        .ok_or(tr("Falta HOME", "HOME is not set"))?;
    Ok(data.join("krita/input"))
}

fn profile(name: &str) -> Option<String> {
    let file = name
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .collect::<String>()
        .to_ascii_lowercase()
        + ".profile";
    let bytes = original(&input_dir().ok()?.join(&file))
        .ok()?
        .or_else(|| fs::read(Path::new("/usr/share/krita/input").join(file)).ok())?;
    let text = String::from_utf8(bytes).ok()?;
    let mut general = text
        .lines()
        .skip_while(|line| *line != "[General]")
        .skip(1)
        .take_while(|line| !line.starts_with('['));
    (general.clone().any(|line| line == format!("name={name}"))
        && general.any(|line| line == "version=6"))
    .then_some(text)
}

// Reconoce exclusivamente los clics sin modificadores del formato 6.
// Conserva la punta, el teclado, los gestos y las combinaciones modificadas.
fn buttons(text: &str, change: Option<(&str, [usize; 2])>) -> Option<([usize; 2], String)> {
    let mut current = [0; 2];
    let mut groups = Vec::new();
    let mut section = "";
    let mut result = String::new();
    let mut next = 0u32;
    let append = |out: &mut String, group: &str, mut index: u32| {
        if let Some((_, choices)) = change {
            for (i, choice) in choices.into_iter().enumerate() {
                let (action, mode) = ACTIONS[choice];
                if choice != 0 && action == group {
                    out.push_str(&format!("{index}={{{mode};2;[];{};0;0}}\n", 2 << i));
                    index += 1;
                }
            }
        }
    };
    for line in text.lines() {
        if let Some(group) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            if groups.contains(&group) {
                return None;
            }
            append(&mut result, section, next);
            groups.push(group);
            section = group;
            next = 0;
        } else if section == "General" && line.starts_with("name=") {
            if let Some((name, _)) = change {
                result.push_str(&format!("name={name}\n"));
                continue;
            }
        } else if section != "General" && !line.trim().is_empty() && !line.starts_with('#') {
            let (key, raw) = line.split_once('=')?;
            let n = key.parse::<u16>().ok()?;
            next = next.max(u32::from(n) + 1);
            let f = raw
                .strip_prefix('{')?
                .strip_suffix('}')?
                .split(';')
                .collect::<Vec<_>>();
            if f.len() != 6 {
                return None;
            }
            if f[1] == "2" && f[2] == "[]" && matches!(f[3], "2" | "4") {
                let slot = usize::from(f[3] == "4");
                if current[slot] != 0 || f[4..] != ["0", "0"] {
                    return None;
                }
                let mode = f[0].parse::<u8>().ok()?;
                current[slot] = ACTIONS.iter().position(|a| *a == (section, mode))?;
                continue;
            }
        }
        result.push_str(line);
        result.push('\n');
    }
    append(&mut result, section, next);
    if let Some((_, choices)) = change {
        for choice in choices {
            let group = ACTIONS[choice].0;
            if choice != 0 && !groups.contains(&group) {
                result.push_str(&format!("\n[{group}]\n"));
                append(&mut result, group, 0);
                groups.push(group);
            }
        }
    }
    Some((current, result))
}

struct State {
    path: PathBuf,
    text: String,
    input: Option<String>,
    backups: PathBuf,
    token: String,
}

impl State {
    fn load(dir: &Path) -> Result<Self, String> {
        let root = dir.parent().ok_or(tr(
            "Falta la carpeta de perfiles",
            "The profile folder is missing",
        ))?;
        let path = root
            .parent()
            .ok_or(tr(
                "Falta la carpeta de configuración",
                "The configuration folder is missing",
            ))?
            .join("kritarc");
        let text = String::from_utf8(
            original(&path)?.ok_or(tr("No se encontró kritarc.", "kritarc was not found."))?,
        )
        .map_err(|e| e.to_string())?;
        let input = field(&text, PROFILE).and_then(profile);
        let mut hash = DefaultHasher::new();
        (field(&text, CURVE), field(&text, PROFILE), &input).hash(&mut hash);
        Ok(Self {
            path,
            text,
            input,
            backups: root.join("backups/krita"),
            token: format!("{:x}", hash.finish()),
        })
    }

    fn undo(&self, key: &str) -> Option<String> {
        let latest = fs::read_dir(&self.backups)
            .ok()?
            .filter_map(Result::ok)
            .map(|file| file.path())
            .filter(|p| p.extension().is_some_and(|e| e == key))
            .max()?;
        let data = String::from_utf8(original(&latest).ok()??).ok()?;
        let (before, after) = data.split_once('\n')?;
        if after != field(&self.text, key)? || before.contains(['\n', '\r', '\0', '\\']) {
            return None;
        }
        if key == CURVE {
            point(before)?;
        } else {
            profile(before)?;
        }
        Some(before.to_owned())
    }
}

pub(super) fn read(dir: &Path) -> String {
    let Ok(s) = State::load(dir) else {
        return "{}".into();
    };
    let name = quoted(field(&s.text, PROFILE).unwrap_or_default());
    let curve = field(&s.text, CURVE)
        .and_then(point)
        .map(|p| format!("{p:?}"))
        .unwrap_or("null".into());
    let actions = s
        .input
        .as_deref()
        .and_then(|t| buttons(t, None))
        .map(|(a, _)| format!("{a:?}"))
        .unwrap_or("null".into());
    format!(
        r#"{{"token":"{}","name":{name},"point":{curve},"buttons":{actions},"undoCurve":{},"undoButtons":{}}}"#,
        s.token,
        s.undo(CURVE).is_some(),
        s.undo(PROFILE).is_some()
    )
}

fn ensure_closed() -> Result<(), String> {
    let uid = fs::metadata("/proc/self").map_err(|e| e.to_string())?.uid();
    match Command::new("pgrep")
        .args(["-u", &uid.to_string(), "-x", "krita"])
        .output()
        .map(|o| o.status.code())
    {
        Ok(Some(1)) => Ok(()),
        Ok(Some(0)) => Err(tr(
            "Cierra Krita antes de aplicar los cambios.",
            "Close Krita before applying the changes.",
        )
        .into()),
        _ => Err(tr(
            "No se pudo comprobar si Krita está cerrado.",
            "Could not check whether Krita is closed.",
        )
        .into()),
    }
}

pub(super) fn apply(
    dir: &Path,
    token: &str,
    action: &str,
    values: &[String],
) -> Result<(), String> {
    let _lock = editor_lock(dir.parent().ok_or(tr(
        "Falta la carpeta de perfiles",
        "The profile folder is missing",
    ))?)?;
    ensure_closed()?;
    let s = State::load(dir)?;
    if s.token != token {
        return Err(conflict().into());
    }
    let mut copy = None;
    let (key, value) = match (action, values) {
        ("curve", [x, y]) => {
            let [x, y] = point(&format!("0,0;{x},{y};1,1;"))
                .ok_or(tr("Punto de presión no válido.", "Invalid pressure point."))?;
            field(&s.text, CURVE)
                .and_then(point)
                .ok_or(tr("Curva incompatible.", "Incompatible curve."))?;
            (CURVE, format!("0,0;{x},{y};1,1;"))
        }
        ("buttons", [a, b]) => {
            let choice = |v: &str| {
                v.parse::<usize>()
                    .ok()
                    .filter(|n| *n < ACTIONS.len())
                    .ok_or(tr("Acción desconocida.", "Unknown action."))
            };
            let choices = [choice(a)?, choice(b)?];
            let src = s.input.as_deref().ok_or(tr(
                "Perfil de entrada incompatible.",
                "Incompatible input profile.",
            ))?;
            let folder = input_dir()?;
            let index = (1..=999)
                .find(|n| {
                    let path = folder.join(format!("wacomdeck{n}.profile"));
                    matches!(path.symlink_metadata(), Err(e) if e.kind() == std::io::ErrorKind::NotFound)
                })
                .ok_or(tr("No hay nombre libre para la copia.", "No free name for the copy."))?;
            let name = format!("Wacom Deck {index}");
            let (old, new) = buttons(src, Some((&name, choices))).ok_or(tr(
                "Asignaciones incompatibles.",
                "Incompatible assignments.",
            ))?;
            if old == choices || buttons(&new, None).map(|p| p.0) != Some(choices) {
                return Err(tr("Revisa las asignaciones.", "Check the assignments.").into());
            }
            copy = Some((folder.join(format!("wacomdeck{index}.profile")), new));
            (PROFILE, name)
        }
        ("undo-curve", []) => (
            CURVE,
            s.undo(CURVE).ok_or(tr(
                "No hay curva anterior compatible.",
                "There is no compatible previous curve.",
            ))?,
        ),
        ("undo-buttons", []) => (
            PROFILE,
            s.undo(PROFILE).ok_or(tr(
                "No hay perfil anterior compatible.",
                "There is no compatible previous profile.",
            ))?,
        ),
        _ => return Err(tr("Operación de Krita no válida.", "Invalid Krita operation.").into()),
    };
    let old = field(&s.text, key).ok_or(tr(
        "No se encontró el ajuste.",
        "The setting was not found.",
    ))?;
    if old == value {
        return Err(tr(
            "El valor ya está aplicado.",
            "The value is already applied.",
        )
        .into());
    }
    let mut next = s.text.clone();
    // El valor procede de una línea global única. Mantener el resto, incluso CRLF.
    let prefix = format!("{key}=");
    let start = s
        .text
        .match_indices(&prefix)
        .find(|(i, _)| *i == 0 || s.text.as_bytes()[i - 1] == b'\n')
        .ok_or(conflict())?
        .0
        + prefix.len();
    next.replace_range(start..start + old.len(), &value);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let tmp = s.path.with_file_name(format!(".kritarc-{stamp}.tmp"));
    let backup = s.backups.join(format!("{stamp}.{key}"));
    let mut created = None;
    let mut saved = false;
    let run = || -> Result<(), String> {
        fs::create_dir_all(&s.backups).map_err(|e| e.to_string())?;
        write_new(&backup, format!("{old}\n{value}").as_bytes()).map_err(|e| e.to_string())?;
        saved = true;
        if let Some((dest, data)) = copy {
            fs::create_dir_all(dest.parent().unwrap()).map_err(|e| e.to_string())?;
            write_new(&dest, data.as_bytes()).map_err(|e| e.to_string())?;
            created = Some(dest);
        }
        ensure_closed()?;
        if State::load(dir)?.token != token
            || original(&s.path)?.as_deref() != Some(s.text.as_bytes())
        {
            return Err(conflict().into());
        }
        fs::rename(&tmp, &s.path).map_err(|e| e.to_string())
    };
    write_new(&tmp, next.as_bytes()).map_err(|e| e.to_string())?;
    if let Err(e) = run() {
        let _ = fs::remove_file(tmp);
        if saved {
            let _ = fs::remove_file(backup);
        }
        if let Some(path) = created {
            let _ = fs::remove_file(path);
        }
        return Err(e);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_compatible_curves() {
        assert_eq!(point("0,0;1,1;"), Some([0.5, 0.5]));
        assert_eq!(point("0,0;0.4,0.58;1,1;"), Some([0.4, 0.58]));
        for curve in [
            "0,0;0,1;1,1;",
            "0,0;1,0;1,1;",
            "0,0;0.4,NaN;1,1;",
            "0,1;1,1;",
        ] {
            assert!(point(curve).is_none());
        }
    }

    #[test]
    fn no_ambiguous_settings() {
        assert_eq!(field("a=1\r\n[b]\r\na=2", "a"), Some("1"));
        assert_eq!(field("a=1\na=2\n[b]", "a"), None);
        assert_eq!(field("[b]\na=2", "a"), None);
    }

    #[test]
    fn reject_unknown_or_duplicate_clicks() {
        let single = "[Pan Canvas]\n0={0;2;[];2;0;0}\n";
        assert!(buttons(&single.replace("Pan Canvas", "Unknown"), None).is_none());
        assert!(buttons(&format!("{single}1={{0;2;[];2;0;0}}"), None).is_none());
        assert!(buttons(&single.replace("{0;", "{5;"), None).is_none());
    }

    #[test]
    fn roundtrip_both_clicks_in_same_or_different_groups() {
        let text =
            "[General]\nname=Test\nversion=6\n[Pan Canvas]\n0={0;2;[];2;0;0}\n1={0;2;[20];1;0;0}\n";
        for right in 0..ACTIONS.len() {
            for middle in 0..ACTIONS.len() {
                let desired = [right, middle];
                let (old, copy) = buttons(text, Some(("New", desired))).unwrap();
                assert_eq!(old, [1, 0]);
                assert_eq!(buttons(&copy, None).unwrap().0, desired);
                assert!(copy.contains("name=New\n"));
                assert!(copy.contains("1={0;2;[20];1;0;0}"));
                // Krita ignora una entrada con el número repetido.
                for group in copy.split("\n[") {
                    let mut keys: Vec<_> = group
                        .lines()
                        .filter_map(|line| line.split_once("={"))
                        .map(|(key, _)| key)
                        .collect();
                    let total = keys.len();
                    keys.dedup();
                    assert_eq!(keys.len(), total, "{copy}");
                }
            }
        }
    }
}
