//! El editor no escribe archivos activos hasta validar el conjunto completo.
use std::{
    env,
    fs::{self, OpenOptions},
    io::{self, BufRead, Write},
    os::unix::{fs::OpenOptionsExt, process::CommandExt},
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};
use wacom_deck_core::{
    lang::{english, tr},
    say, tell,
};
use wacom_deck_core::{profile_dir, profiles::Profiles};

mod krita;

fn adapter() -> Command {
    let mut cmd = Command::new("python3");
    cmd.args(["-I", "-S", "-X", "utf8", "-c", include_str!("editor.py")]);
    cmd.env("WACOM_DECK_LANG", wacom_deck_core::lang::code());
    cmd
}

fn read(dir: &Path) -> Result<(), String> {
    let profiles = Profiles::load(dir)?;
    let result = adapter()
        .arg("read")
        .arg(profiles.settings.json())
        .arg(Profiles::settings_path(dir))
        .arg(krita::read(dir))
        .arg(wacom_deck_core::model::catalog())
        .args(Profiles::files(dir)?)
        .output()
        .map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).trim().to_owned());
    }
    io::stdout()
        .write_all(&result.stdout)
        .map_err(|e| e.to_string())
}

fn write_new(path: &Path, data: &[u8]) -> io::Result<()> {
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    if let Err(e) = f.write_all(data).and_then(|_| f.sync_all()) {
        let _ = fs::remove_file(path);
        return Err(e);
    }
    Ok(())
}

pub fn init() -> Result<(), String> {
    let dir = profile_dir()?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let seed = |path: PathBuf, data: &[u8]| match write_new(&path, data) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(format!("{}: {e}", path.display())),
    };
    seed(
        dir.with_file_name("settings.toml"),
        if english() {
            include_bytes!("../../../packaging/settings.en.toml")
        } else {
            include_bytes!("../../../packaging/settings.toml")
        },
    )?;
    if Profiles::files(&dir)?.is_empty() {
        seed(
            dir.join("krita.toml"),
            if english() {
                include_bytes!("../../../Docs/en/krita.toml")
            } else {
                include_bytes!("../../../Docs/krita.toml")
            },
        )?;
    }
    Profiles::load(&dir)?;
    tell!(
        "Perfiles preparados en {}",
        "Profiles ready in {}",
        dir.display()
    );
    Ok(())
}

fn original(path: &Path) -> Result<Option<Vec<u8>>, String> {
    match path.symlink_metadata() {
        Ok(m) if m.is_file() => fs::read(path).map(Some).map_err(|e| e.to_string()),
        Ok(_) => Err(tr(
            "El editor solo guarda archivos normales, sin enlaces simbólicos.",
            "The editor only saves regular files, not symbolic links.",
        )
        .into()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

fn new_profile(dir: &Path, file: &str) -> Result<PathBuf, String> {
    let stem = file.strip_suffix(".toml").unwrap_or_default();
    if stem.is_empty()
        || stem.len() > 128
        || stem == "settings"
        || !stem
            .bytes()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, b'-' | b'_'))
    {
        return Err(tr(
            "Nombre de archivo de perfil no válido.",
            "Invalid profile file name.",
        )
        .into());
    }
    let path = dir.join(file);
    if original(&path)?.is_some() {
        return Err(say!(
            "Ya existe {file}. Recarga los perfiles.",
            "{file} already exists. Reload the profiles."
        ));
    }
    Ok(path)
}

fn editor_lock(root: &Path) -> Result<fs::File, String> {
    let lock = OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .mode(0o600)
        .open(root.join(".editor.lock"))
        .map_err(|e| e.to_string())?;
    lock.try_lock().map_err(|_| {
        tr(
            "Otro editor está guardando cambios.",
            "Another editor is saving changes.",
        )
    })?;
    Ok(lock)
}

fn save(
    dir: &Path,
    file: &str,
    create: Option<&str>,
    request: &str,
) -> Result<Option<PathBuf>, String> {
    let settings = Profiles::settings_path(dir);
    let root = settings.parent().ok_or(tr(
        "Falta la carpeta de configuración",
        "The configuration folder is missing",
    ))?;
    let source = if file == "settings.toml" && create.is_none() {
        settings.clone()
    } else {
        Profiles::files(dir)?
            .into_iter()
            .find(|p| p.file_name().and_then(|n| n.to_str()) == Some(file))
            .ok_or(tr(
                "El perfil ya no existe. Recarga el editor.",
                "The profile no longer exists. Reload the editor.",
            ))?
    };
    let _lock = editor_lock(root)?;
    let target = match create {
        Some(name) => new_profile(dir, name)?,
        None => source.clone(),
    };
    let old = original(&source)?;
    if old.is_none() && source != settings {
        return Err(tr(
            "El perfil de origen ya no existe. Recarga el editor.",
            "The source profile no longer exists. Reload the editor.",
        )
        .into());
    }
    let mut child = adapter()
        .arg("patch")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| e.to_string())?;
    {
        let mut input = child.stdin.take().unwrap();
        writeln!(input, "{}", request.trim())
            .and_then(|_| input.write_all(old.as_deref().unwrap_or_default()))
            .map_err(|e| e.to_string())?;
    }
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let tmp = target.with_file_name(format!(".wd-{}-{stamp}.tmp", std::process::id()));
    write_new(&tmp, &output.stdout).map_err(|e| e.to_string())?;
    let result = (|| {
        Profiles::load_candidate(dir, Some((&target, &tmp)))?;
        if original(&source)? != old {
            return Err(tr(
                "El archivo cambió durante el guardado. Vuelve a cargarlo.",
                "The file changed while saving. Load it again.",
            )
            .into());
        }
        if create.is_some() {
            // Publicar el archivo ya validado sin reemplazar un destino creado en paralelo.
            fs::hard_link(&tmp, &target).map_err(|e| {
                say!(
                    "No se pudo crear el perfil: {e}",
                    "Could not create the profile: {e}"
                )
            })?;
            return Ok(None);
        }
        let backup = if let Some(data) = old {
            let folder = root.join("backups");
            fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
            let copy = folder.join(format!("{stamp}-{file}"));
            write_new(&copy, &data).map_err(|e| say!("Copia de seguridad: {e}", "Backup: {e}"))?;
            Some(copy)
        } else {
            None
        };
        fs::rename(&tmp, &target).map_err(|e| e.to_string())?;
        Ok(backup)
    })();
    if create.is_some() || result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result
}

pub fn run(args: &[String]) -> Result<(), String> {
    let dir = profile_dir()?;
    match args {
        [] => {
            if !dir.exists() {
                init()?;
            }
            let path = crate::resources()?.join("ui/editor.qml");
            if !path.is_file() {
                return Err(tr(
                    "Falta el editor. Ejecuta ./packaging/install-user.sh",
                    "The editor is missing. Run ./packaging/install-user.sh",
                )
                .into());
            }
            let error = Command::new("qs")
                .arg("-p")
                .arg(path)
                .env("WACOM_DECK_LANG", wacom_deck_core::lang::code())
                .env(
                    "WACOM_DECK_CLI",
                    env::current_exe().map_err(|e| e.to_string())?,
                )
                .exec();
            Err(format!("Quickshell: {error}"))
        }
        [flag] if flag == "--read" => read(&dir),
        [flag, args @ ..] if flag == "--krita" => {
            match args {
                [] => (),
                [token, action, values @ ..] => krita::apply(&dir, token, action, values)?,
                _ => {
                    return Err(tr(
                        "Falta la operación de Krita.",
                        "The Krita operation is missing.",
                    )
                    .into());
                }
            }
            println!("{}", krita::read(&dir));
            Ok(())
        }
        [flag, file, rest @ ..]
            if matches!((flag.as_str(), rest), ("--save", []) | ("--create", [_])) =>
        {
            let mut request = String::new();
            io::stdin()
                .lock()
                .read_line(&mut request)
                .map_err(|e| e.to_string())?;
            if let Some(path) = save(&dir, file, rest.first().map(String::as_str), &request)? {
                println!("{}", path.display());
            }
            Ok(())
        }
        _ => Err(tr("Uso: wacom-deck edit", "Usage: wacom-deck edit").into()),
    }
}
