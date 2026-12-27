//! Acceso compartido en modo lectura para monitor y servicio.
use crate::{hid::PadReport, pen::PenReport};
use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
};

pub fn device() -> Result<PathBuf, String> {
    let entries = fs::read_dir("/sys/class/hidraw")
        .map_err(|e| format!("No se puede consultar hidraw: {e}"))?;
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let root = entry.path().join("device");
        let Ok(info) = fs::read_to_string(root.join("uevent")) else {
            continue;
        };
        if !info
            .lines()
            .any(|line| line == "HID_ID=0003:0000056A:00000357")
        {
            continue;
        }
        let descriptor = fs::read(root.join("report_descriptor")).map_err(|e| e.to_string())?;
        // La interfaz de gestos comparte el ID USB, pero no este informe de pad.
        let pad = [
            0x85, 0x11, 0x09, 0x39, 0xa1, 0x00, 0x1a, 0x10, 0x09, 0x2a, 0x17, 0x09,
        ];
        if descriptor.windows(pad.len()).any(|w| w == pad) {
            return Ok(PathBuf::from("/dev").join(entry.file_name()));
        }
    }
    Err("No se encontró el pad USB de la PTH-660 (056a:0357) en hidraw".into())
}

pub fn open_pad() -> Result<(PathBuf, File), String> {
    let path = device()?;
    let file = File::open(&path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            format!("Sin permiso para leer {}. Consulta «Permisos USB» en README.md para instalar la regla 70-wacom-deck.rules. Ejecuta Cargo sin sudo.", path.display())
        } else {
            format!("No se puede abrir {} en modo lectura: {e}", path.display())
        }
    })?;
    Ok((path, file))
}

pub fn next_report(file: &mut impl Read) -> Result<PadReport, String> {
    next_matching(file, PadReport::decode)
}

pub fn next_pen(file: &mut impl Read) -> Result<PenReport, String> {
    next_matching(file, PenReport::decode)
}

fn next_matching<T>(file: &mut impl Read, decode: fn(&[u8]) -> Option<T>) -> Result<T, String> {
    let mut bytes = [0; 512];
    loop {
        match file.read(&mut bytes) {
            Ok(0) => return Err("Tableta desconectada".into()),
            Ok(n) => {
                if let Some(report) = decode(&bytes[..n]) {
                    return Ok(report);
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(format!("Error de lectura USB: {e}")),
        }
    }
}

// Resolver la interfaz concreta impide reutilizar un número hidraw tras desconectar.
pub fn led_selector(pad: &Path) -> io::Result<PathBuf> {
    Path::new("/sys/class/hidraw")
        .join(pad.file_name().ok_or(io::ErrorKind::InvalidInput)?)
        .join("device/wacom_led/status_led0_select")
        .canonicalize()
}

pub fn selected_led(path: &Path) -> io::Result<u8> {
    fs::read_to_string(path)?
        .trim()
        .parse::<u8>()
        .ok()
        .filter(|&value| value < 4)
        .map(|value| value + 1)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "Selector de LED fuera de rango"))
}
