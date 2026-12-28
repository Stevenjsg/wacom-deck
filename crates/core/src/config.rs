//! Vigila los archivos de configuración sin bloquear el bucle de entrada.
//! Dos lecturas estables agrupan escrituras de editores que reemplazan el archivo.

use crate::profiles::Profiles;
use crate::warn;
use std::{
    fs, io,
    os::unix::fs::MetadataExt,
    path::{Path, PathBuf},
    thread,
    time::Duration,
};

#[derive(Debug, PartialEq, Eq)]
pub struct Stamp(Vec<(PathBuf, u64, i64, i64)>);

pub fn stamp(path: &Path) -> Result<Stamp, String> {
    let mut files = Profiles::files(path)?;
    files.push(Profiles::settings_path(path));
    let mut result = Vec::new();
    for file in files {
        match fs::metadata(&file) {
            Ok(m) => result.push((file, m.ino(), m.ctime(), m.ctime_nsec())),
            Err(e) if e.kind() == io::ErrorKind::NotFound => (),
            Err(e) => return Err(format!("{}: {e}", file.display())),
        }
    }
    Ok(Stamp(result))
}

pub fn watch(
    path: PathBuf,
    initial: Stamp,
    mut apply: impl FnMut(Profiles) -> bool + Send + 'static,
) {
    thread::spawn(move || {
        let mut last = Ok(initial);
        let mut dirty = false;
        loop {
            thread::sleep(Duration::from_millis(250));
            let current = stamp(&path);
            if current != last {
                last = current;
                dirty = true;
                continue;
            }
            if !dirty {
                continue;
            }
            dirty = false;
            let loaded = match &last {
                Err(e) => Err(e.clone()),
                Ok(_) => Profiles::load(&path),
            };
            // El contenido pudo cambiar también durante la validación.
            if stamp(&path) != last {
                dirty = true;
                continue;
            }
            match loaded {
                Ok(profiles) => {
                    if !apply(profiles) {
                        return;
                    }
                }
                Err(e) => warn!(
                    "Se conserva la configuración anterior. {e}",
                    "Keeping the previous configuration. {e}"
                ),
            }
        }
    });
}
