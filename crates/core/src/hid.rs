//! Informe 0x11 del pad USB 056a:0357. El informe Bluetooth tiene otra estructura.
use crate::engine::{Action, Engine};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PadReport {
    pub pressed: u8,
    pub contacts: u8,
    pub center: bool,
    pub second: bool,
    pub turns: [i32; 2],
    pub ring: Option<u8>,
}

impl PadReport {
    /// Se ignoran el lápiz, la batería y los informes truncados o fuera de rango.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        let &[0x11, pressed, contacts, buttons, wheel, _, _, _, _] = bytes else {
            return None;
        };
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
            center: buttons & 1 != 0,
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
