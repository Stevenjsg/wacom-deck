//! Un único lector por pad. La conexión hidraw conserva el contacto capacitivo.
//! Los otros modelos utilizan la interfaz de pad evdev del kernel.
use crate::lang::tr;
use crate::{hid::PadReport, model::Device, resume::SessionReader, usb};
use std::{
    fs::{self, File},
    io::Read,
    path::PathBuf,
};

pub struct Reader {
    pub device: Device,
    pub path: PathBuf,
    file: SessionReader<File>,
    events: Events,
}
impl Reader {
    pub fn open() -> Result<Self, String> {
        let (path, file, device) = if usb::raw_device().is_ok() {
            usb::open_pad()?
        } else {
            let inventory =
                fs::read_to_string("/proc/bus/input/devices").map_err(|e| e.to_string())?;
            let pad = crate::pads(&inventory)
                .find(|p| !p.device.raw() && p.device.selected())
                .ok_or(tr(
                    "Sin pad compatible. Comprueba wacom-deck devices.",
                    "No compatible pad. Check wacom-deck devices.",
                ))?;
            let path = PathBuf::from("/dev/input").join(pad.event);
            let file = File::open(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            // El número de event puede reutilizarse durante la conexión.
            let name = fs::read_to_string(format!("/sys/class/input/{}/device/name", pad.event))
                .map_err(|e| e.to_string())?;
            if name.trim() != pad.name {
                return Err(tr(
                    "El pad cambió durante la apertura",
                    "The pad changed while opening it",
                )
                .into());
            }
            (path, file, pad.device)
        };
        Ok(Self {
            device,
            path,
            file: SessionReader::new(file),
            events: Events::default(),
        })
    }
    pub fn report(&mut self) -> Result<PadReport, String> {
        if self.device.raw() {
            return usb::next_report(&mut self.file, self.device);
        }
        // input_event: timeval seguido de type, code y value (ABI nativa de Linux).
        const OFFSET: usize = 2 * size_of::<std::ffi::c_long>();
        let mut bytes = [0u8; OFFSET + 8];
        loop {
            self.file
                .read_exact(&mut bytes)
                .map_err(|e| e.to_string())?;
            let v = &bytes[OFFSET..];
            let ty = u16::from_ne_bytes([v[0], v[1]]);
            let code = u16::from_ne_bytes([v[2], v[3]]);
            let value = i32::from_ne_bytes(v[4..].try_into().unwrap());
            if let Some(frame) = self.events.consume(self.device, ty, code, value)? {
                return Ok(frame);
            }
        }
    }
}

#[derive(Default)]
struct Events {
    report: PadReport,
    prox: bool,
}
impl Events {
    fn consume(
        &mut self,
        device: Device,
        ty: u16,
        code: u16,
        value: i32,
    ) -> Result<Option<PadReport>, String> {
        let model = device.model;
        let r = &mut self.report;
        match (ty, code) {
            (0, 3) => {
                return Err(tr(
                    "evdev perdió eventos. Se reinicia el lector",
                    "evdev dropped events. Restarting the reader",
                )
                .into());
            }
            (0, 0) => {
                let mut frame = *r;
                if !self.prox {
                    frame.ring = None
                }
                r.turns = [0; 2];
                return Ok(Some(frame));
            }
            (1, 0x100..=0x109) if matches!(value, 0 | 1) => {
                let index = usize::from(code - 0x100);
                if index < model.keys {
                    let bit = 1 << index;
                    if value == 1 {
                        r.pressed |= bit
                    } else {
                        r.pressed &= !bit
                    }
                } else if index == model.keys && model.dials > 0 {
                    r.center = value == 1
                } else if index == model.keys + 1 && model.dials > 1 {
                    r.second = value == 1
                }
            }
            // REL_WHEEL y REL_HWHEEL. Omitir los duplicados de alta resolución.
            (2, 8 | 6) if model.relative && (-64..=64).contains(&value) => {
                let i = usize::from(code == 6);
                r.turns[i] = (r.turns[i] + if i == 0 { -value } else { value }).clamp(-64, 64);
            }
            (3, 8) if !model.relative && model.dials == 1 => {
                r.ring = (0..72).contains(&value).then_some(value as u8)
            }
            (3, 40) => self.prox = value != 0,
            _ => (),
        }
        Ok(None)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_dials_ignore_hires_and_reset_relative_ticks() {
        let mut e = Events::default();
        let d = Device::identify("0003", "03f7").unwrap();
        for (ty, code, v) in [(2, 8, -1), (2, 0xb, -120), (2, 6, 2), (1, 0x109, 1)] {
            e.consume(d, ty, code, v).unwrap();
        }
        let frame = e.consume(d, 0, 0, 0).unwrap().unwrap();
        assert_eq!(frame.turns, [1, 2]);
        assert!(frame.second);
        assert_eq!(e.consume(d, 0, 0, 0).unwrap().unwrap().turns, [0, 0]);
        assert!(e.consume(d, 0, 3, 0).is_err());
    }
}
