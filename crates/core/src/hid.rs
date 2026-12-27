//! Informe 0x11 del pad USB 056a:0357. El informe Bluetooth tiene otra estructura.
use crate::engine::{Action, Engine};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Battery {
    pub percent: u8,
    pub charging: bool,
}

impl Battery {
    /// Byte 284 del informe Bluetooth. El bit alto indica que está cargando.
    fn decode(byte: u8) -> Option<Self> {
        let percent = byte & 0x7f;
        (percent <= 100).then_some(Self {
            percent,
            charging: byte & 0x80 != 0,
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PadReport {
    pub pressed: u8,
    pub contacts: u8,
    pub center: bool,
    pub second: bool,
    pub turns: [i32; 2],
    pub ring: Option<u8>,
    /// Solo por Bluetooth. Los informes USB del pad no la incluyen.
    pub battery: Option<Battery>,
    /// Solo por Bluetooth. Indica si el paquete contiene un lápiz en proximidad.
    pub pen: bool,
}

// Intuos Pro 2. Un informe BT agrupa pad y siete muestras de lápiz.
pub(crate) fn bluetooth_packet(data: &[u8]) -> Option<&[u8]> {
    (data.len() >= 286 && matches!(data[0], 0x80 | 0x81)).then_some(data)
}

impl PadReport {
    pub fn bluetooth(data: &[u8]) -> Option<Self> {
        let data = bluetooth_packet(data)?;
        // En la PTH-660 el contacto cambia en el byte 283 incluso cuando
        // las ocho pulsaciones del byte 282 están a cero (INC-021).
        Some(Self {
            battery: Battery::decode(data[284]),
            pen: data[1..99]
                .as_chunks::<14>()
                .0
                .iter()
                .any(|frame| frame[0] & 0xc0 == 0xc0),
            ..Self::from_fields(data[282], data[283], data[281] & 0x40 != 0, data[285])?
        })
    }

    /// Se ignoran el lápiz, la batería y los informes truncados o fuera de rango.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let &[0x11, pressed, contacts, buttons, wheel, _, _, _, _] = bytes else {
            return None;
        };
        Self::from_fields(pressed, contacts, buttons & 1 != 0, wheel)
    }
    fn from_fields(pressed: u8, contacts: u8, center: bool, wheel: u8) -> Option<Self> {
        let ring = if wheel & 0x80 != 0 {
            let raw = wheel & 0x7f;
            if raw >= 72 {
                return None;
            }
            // Igual que wacom_wac_pad_event en Linux para 0357: invertir y rotar 3/16.
            Some((71 - raw + 72 * 3 / 16) % 72)
        } else {
            None
        };
        Some(Self {
            pressed,
            contacts,
            center,
            ring,
            ..Default::default()
        })
    }

    /// Cada informe contiene el estado completo. Los contactos nunca inyectan teclas.
    pub fn apply(self, previous: Self, engine: &mut Engine, now: u64) -> Vec<Action> {
        let mut actions = engine.set_contacts(self.contacts, now);
        for i in 0..engine.key_count() {
            let mask = 1 << i;
            if (self.pressed ^ previous.pressed) & mask != 0 {
                actions.extend(engine.button(i + 1, self.pressed & mask != 0));
            }
        }
        if self.center != previous.center {
            if self.center {
                engine.center_down(now);
            } else {
                actions.extend(engine.center_up(now));
            }
        }
        if self.second != previous.second {
            if self.second {
                engine.dial_down(1, now)
            } else {
                actions.extend(engine.dial_up(1, now))
            }
        }
        for (dial, steps) in self.turns.into_iter().enumerate() {
            if steps != 0 {
                actions.extend(engine.turn(dial, steps));
            }
        }
        if let Some(position) = self.ring {
            if self.ring != previous.ring {
                actions.extend(engine.ring(position));
            }
        } else {
            engine.lift();
        }
        actions
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ignores_unrelated_and_invalid_packets() {
        assert_eq!(PadReport::decode(&[0x10; 9]), None);
        assert_eq!(PadReport::decode(&[0x11; 8]), None);
        assert_eq!(PadReport::decode(&[0x11, 0, 0, 0, 0xff, 0, 0, 0, 0]), None);
        assert_eq!(
            PadReport::decode(&[0x11, 0, 0, 0, 71, 0, 0, 0, 0]),
            Some(PadReport::default())
        );
    }
    #[test]
    fn distinguishes_bits_and_aligns_rotation() {
        assert_eq!(
            PadReport::decode(&[0x11, 1, 128, 1, 0x80 | 13, 0, 0, 0, 0]),
            Some(PadReport {
                pressed: 1,
                contacts: 128,
                center: true,
                ring: Some(71),
                ..Default::default()
            })
        );
    }
}
