//! Identificación del pad y motor de perfiles para las tabletas compatibles.

use crate::lang::tr;
pub mod area;
pub mod config;
pub mod engine;
pub mod hid;
pub mod input;
pub mod lang;
pub mod model;
pub mod pen;
pub mod profiles;
pub mod resume;

#[derive(Debug, PartialEq, Eq)]
pub struct Pad<'a> {
    pub device: model::Device,
    pub name: &'a str,
    pub product: &'a str,
    pub event: &'a str,
    pub declared: Option<Controls>,
}

/// Controles de un pad. El centro de cada anillo o dial cuenta como botón.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Controls {
    pub buttons: usize,
    pub rings: usize,
    pub dials: usize,
}

impl Controls {
    /// Los que espera el lector según el catálogo.
    pub fn expected(model: model::Model) -> Self {
        let (rings, dials) = if model.relative {
            (0, model.dials)
        } else {
            (model.dials, 0)
        };
        Self {
            buttons: model.keys + model.dials,
            rings,
            dials,
        }
    }

    /// Los que declara el controlador de Linux. Las líneas `B:` contienen mapas
    /// de bits en palabras hexadecimales y la última es la de menor peso.
    fn declared(block: &str) -> Option<Self> {
        let bits = |prefix| {
            let words = block.lines().find_map(|line| line.strip_prefix(prefix));
            let words: Vec<_> = words
                .unwrap_or_default()
                .split_whitespace()
                .rev()
                .map(|word| u64::from_str_radix(word, 16).unwrap_or_default())
                .collect();
            let size = std::ffi::c_ulong::BITS as usize;
            move |code: usize| {
                words
                    .get(code / size)
                    .is_some_and(|w| w >> (code % size) & 1 == 1)
            }
        };
        block.lines().find(|line| line.starts_with("B: KEY="))?;
        let (key, rel, abs) = (bits("B: KEY="), bits("B: REL="), bits("B: ABS="));
        let count = |has: &dyn Fn(usize) -> bool, codes: &[usize]| {
            codes.iter().filter(|&&code| has(code)).count()
        };
        // BTN_0 a BTN_9 y BTN_A a BTN_Z, en el orden en que los asigna el kernel.
        let buttons: Vec<_> = (0x100..0x10a).chain(0x130..0x136).collect();
        Some(Self {
            buttons: count(&key, &buttons),
            // ABS_WHEEL y ABS_THROTTLE. REL_WHEEL y REL_HWHEEL.
            rings: count(&abs, &[8, 6]),
            dials: count(&rel, &[8, 6]),
        })
    }
}

fn parse_pad(block: &str) -> Option<Pad<'_>> {
    let field = |prefix| block.lines().find_map(|line| line.strip_prefix(prefix));
    let id = field("I: ")?;
    let value = |key| {
        id.split_whitespace()
            .find_map(|part| part.strip_prefix(key))
    };
    let product = value("Product=")?;
    if !value("Vendor=")?.eq_ignore_ascii_case("056a") {
        return None;
    }
    let device = model::Device::identify(value("Bus=")?, product)?;
    // El lápiz y el panel táctil comparten los identificadores del pad.
    let name = field("N: Name=")?.trim_matches('"');
    if !name.ends_with(" Pad") {
        return None;
    }
    let event = field("H: Handlers=")?.split_whitespace().find(|handler| {
        handler
            .strip_prefix("event")
            .is_some_and(|n| n.parse::<u32>().is_ok())
    })?;
    Some(Pad {
        device,
        name,
        product,
        event,
        declared: Controls::declared(block),
    })
}

/// Lee bloques con el formato de /proc/bus/input/devices.
pub fn pads(inventory: &str) -> impl Iterator<Item = Pad<'_>> {
    inventory.split("\n\n").filter_map(parse_pad)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PAD: &str = "I: Bus=0003 Vendor=056a Product=0357 Version=0110\nN: Name=\"Wacom Intuos Pro M Pad\"\nH: Handlers=js0 event12 ";

    #[test]
    fn selects_only_pad() {
        let inventory = [
            PAD.replace(" Pad", " Pen"),
            PAD.to_owned(),
            PAD.replace(" Pad", " Finger"),
        ]
        .join("\n\n");
        assert_eq!(
            pads(&inventory).collect::<Vec<_>>(),
            [Pad {
                device: model::Device::default(),
                name: "Wacom Intuos Pro M Pad",
                product: "0357",
                event: "event12",
                declared: None,
            }]
        );
    }

    #[test]
    fn declared_controls_are_compared_with_the_catalog() {
        let declared = |product: &str, bits: &str| {
            let block = format!("{}\n{bits}", PAD.replace("0357", product));
            let pad = pads(&block).next().unwrap();
            let expected = Controls::expected(pad.device.model);
            let controls = pad.declared.unwrap();
            let found = (controls.buttons, controls.rings, controls.dials);
            (found, controls == expected)
        };
        // Mapas de tabletas reales, recogidos por linuxwacom.
        let ptk670 = "B: KEY=800 3ff 0 0 0 0\nB: REL=1940\nB: ABS=10000000003";
        let ctl4100 = "B: KEY=800 f 0 0 0 0\nB: ABS=10000000003";
        assert_eq!(declared("03f7", ptk670), ((10, 0, 2), true));
        assert_eq!(declared("0374", ctl4100), ((4, 0, 0), true));
        // Los del anillo siguen el controlador de Linux.
        let ring = |keys| format!("B: KEY=800 {keys} 0 0 0 0\nB: ABS=10000000103");
        assert_eq!(declared("0357", &ring("1ff")), ((9, 1, 0), true));
        assert_eq!(declared("0392", &ring("7f")), ((7, 1, 0), true));
        // Una diferencia en cualquiera de los tres se detecta.
        assert_eq!(declared("0392", &ring("3f")), ((6, 1, 0), false));
        assert_eq!(declared("0374", &ring("f")), ((4, 1, 0), false));
        assert_eq!(declared("0392", ptk670), ((10, 0, 2), false));
        let one = ptk670.replace("1940", "900");
        assert_eq!(declared("03f7", &one), ((10, 0, 1), false));
        // Segundo anillo y botones a partir del décimo.
        let more = "B: KEY=3f0000000003ff 0 0 0 0\nB: ABS=10000000143";
        assert_eq!(declared("0357", more), ((16, 2, 0), false));
        assert_eq!(declared("0357", "B: KEY=x"), ((0, 0, 0), false));
    }

    #[test]
    fn recognizes_second_product() {
        assert_eq!(pads(&PAD.replace("0357", "0358")).count(), 1);
    }

    #[test]
    fn skips_unknown_or_incomplete_devices() {
        for input in [
            PAD.replace("056a", "1234"),
            PAD.replace("0357", "9999"),
            PAD.replace("event12", "event"),
            String::new(),
        ] {
            assert_eq!(pads(&input).count(), 0);
        }
    }
}

pub mod state;
pub mod usb;
use std::{env, path::PathBuf};

// Sin mensajes, porque también se usa para averiguar el idioma.
fn profile_dir_path() -> Option<PathBuf> {
    env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .or_else(|| env::var_os("HOME").map(|p| PathBuf::from(p).join(".config")))
        .map(|p| p.join("wacom-deck/profiles"))
}

pub fn profile_dir() -> Result<PathBuf, String> {
    Ok(profile_dir_path().ok_or(tr("Indica la ruta de perfiles", "Specify the profile path"))?)
}

pub fn runtime_dir() -> Result<PathBuf, String> {
    env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .filter(|p| p.is_absolute())
        .ok_or_else(|| {
            tr(
                "Falta XDG_RUNTIME_DIR en la sesión",
                "XDG_RUNTIME_DIR is not set in the session",
            )
            .into()
        })
}

pub fn socket_path() -> Result<PathBuf, String> {
    Ok(runtime_dir()?.join("wacom-deck.sock"))
}

#[cfg(test)]
pub(crate) const MENU_SAMPLE: &str = include_str!("../tests/menu.toml");
