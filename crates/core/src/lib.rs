//! Identificación del pad y motor de perfiles para las tabletas compatibles.

use crate::lang::tr;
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
                event: "event12"
            }]
        );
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
