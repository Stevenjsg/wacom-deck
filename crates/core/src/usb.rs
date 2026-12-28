//! Acceso compartido en modo lectura para monitor y servicio.
use crate::lang::tr;
use crate::say;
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
    let entries = fs::read_dir("/sys/class/hidraw").map_err(|e| {
        say!(
            "No se puede consultar hidraw: {e}",
            "Cannot query hidraw: {e}"
        )
    })?;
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
    found.into_iter().next().ok_or_else(|| {
        tr(
            "No se encontró una Intuos Pro compatible en hidraw",
            "No compatible Intuos Pro found in hidraw",
        )
        .into()
    })
}

pub fn open_pad() -> Result<(PathBuf, File, crate::model::Device), String> {
    let (path, dev) = raw_device()?;
    let file = File::open(&path).map_err(|e| {
        if e.kind() == std::io::ErrorKind::PermissionDenied {
            say!("Sin permiso para leer {}. Consulta «Permisos USB» en README.es.md para instalar la regla 70-wacom-deck.rules. Ejecuta Cargo sin sudo.", "No permission to read {}. See \"USB permissions\" in README.md to install the 70-wacom-deck.rules rule. Run Cargo without sudo.", path.display())
        } else {
            say!("No se puede abrir {} en modo lectura: {e}", "Cannot open {} for reading: {e}", path.display())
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

/// Mensaje de un fallo de lectura. Al retirar la tableta, hidraw responde con
/// EIO y evdev con ENODEV.
pub fn read_error(e: io::Error) -> String {
    const EIO: i32 = 5;
    const ENODEV: i32 = 19;
    match e.raw_os_error() {
        Some(EIO | ENODEV) => tr("Tableta desconectada", "Tablet disconnected").into(),
        _ => say!("Error de lectura: {e}", "Read error: {e}"),
    }
}

fn next_matching<T>(
    file: &mut impl Read,
    decode: impl Fn(&[u8]) -> Option<T>,
) -> Result<T, String> {
    let mut bytes = [0; 512];
    loop {
        match file.read(&mut bytes) {
            Ok(0) => return Err(tr("Tableta desconectada", "Tablet disconnected").into()),
            Ok(n) => {
                if let Some(report) = decode(&bytes[..n]) {
                    return Ok(report);
                }
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(read_error(e)),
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
        .ok_or_else(|| {
            io::Error::new(
                io::ErrorKind::InvalidData,
                tr(
                    "Selector de LED fuera de rango",
                    "LED selector out of range",
                ),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_removed_tablet_is_told_apart_from_other_failures() {
        struct Failing(i32);
        impl Read for Failing {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::from_raw_os_error(self.0))
            }
        }
        let gone = tr("Tableta desconectada", "Tablet disconnected");
        for code in [5, 19] {
            let error = next_pen(&mut Failing(code), Default::default());
            assert_eq!(error.unwrap_err(), gone);
        }
        // Otro fallo conserva la causa del sistema.
        let error = next_pen(&mut Failing(13), Default::default()).unwrap_err();
        assert!(error.contains("os error 13"), "{error}");
    }
}
