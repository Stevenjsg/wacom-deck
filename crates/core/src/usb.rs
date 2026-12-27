//! Acceso compartido en modo lectura para monitor y servicio.
use crate::{hid::PadReport, pen::PenReport};
use std::{
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
};

pub fn device() -> Result<PathBuf, String> {
    raw_device().map(|(path, _)| path)
}
pub fn raw_device() -> Result<(PathBuf, crate::model::Device), String> {
    let entries = fs::read_dir("/sys/class/hidraw")
        .map_err(|e| format!("No se puede consultar hidraw: {e}"))?;
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| e.to_string())?;
        let root = entry.path().join("device");
        let Ok(info) = fs::read_to_string(root.join("uevent")) else {
            continue;
        };
        let Some(id) = info.lines().find_map(|line| line.strip_prefix("HID_ID=")) else {
            continue;
        };
        let Some((bus, product)) = id.split_once(":0000056A:0000") else {
            continue;
        };
        let Some(device) = crate::model::Device::identify(bus, product) else {
            continue;
        };
        if !device.raw() || !device.selected() {
            continue;
        }
        let descriptor = fs::read(root.join("report_descriptor")).map_err(|e| e.to_string())?;
        // La interfaz de gestos comparte el ID USB, pero no este informe de pad.
        let pad = [
            0x85, 0x11, 0x09, 0x39, 0xa1, 0x00, 0x1a, 0x10, 0x09, 0x2a, 0x17, 0x09,
        ];
        let supported = if device.bluetooth {
            descriptor
                .windows(2)
                .any(|w| matches!(w, [0x85, 0x80 | 0x81]))
        } else {
            descriptor.windows(pad.len()).any(|w| w == pad)
        };
        if supported {
            found.push((PathBuf::from("/dev").join(entry.file_name()), device));
        }
    }
    found.sort_by_key(|(path, device)| (!device.verified(), device.bluetooth, path.clone()));
    found
        .into_iter()
        .next()
        .ok_or_else(|| "No se encontró una Intuos Pro compatible en hidraw".into())
}

pub fn open_pad() -> Result<(PathBuf, File, crate::model::Device), String> {
    let (path, dev) = raw_device()?;
    let file = File::open(&path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            format!("Sin permiso para leer {}. Consulta «Permisos USB» en README.md para instalar la regla 70-wacom-deck.rules. Ejecuta Cargo sin sudo.", path.display())
        } else {
            format!("No se puede abrir {} en modo lectura: {e}", path.display())
        }
    })?;
    Ok((path, file, dev))
}

pub fn next_report(
    file: &mut impl Read,
    device: crate::model::Device,
) -> Result<PadReport, String> {
    next_matching(file, |data| {
        if device.bluetooth {
            PadReport::bluetooth(data)
        } else {
            PadReport::decode(data)
        }
    })
}

pub fn next_pen(file: &mut impl Read, device: crate::model::Device) -> Result<PenReport, String> {
    next_matching(file, |data| PenReport::decode_for(data, device))
}

fn next_matching<T>(
    file: &mut impl Read,
    decode: impl Fn(&[u8]) -> Option<T>,
) -> Result<T, String> {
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
            Err(e) => return Err(format!("Error de lectura HID: {e}")),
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
