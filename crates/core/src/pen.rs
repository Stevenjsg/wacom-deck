//! Monitor del lápiz Intuos Pro 2 por USB y Bluetooth.
//! El identificador de herramienta y el número de serie no se conservan.

pub const PRESSURE_MAX: u16 = 8191;
pub const X_MAX: u32 = 44800;
pub const Y_MAX: u32 = 29600;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub struct PenReport {
    pub proximity: bool,
    pub in_range: bool,
    pub contact: bool,
    pub eraser: bool,
    pub button: u8,
    pub x: u32,
    pub y: u32,
    pub pressure: u16,
    pub tilt_x: i8,
    pub tilt_y: i8,
    pub distance: u8,
}

impl PenReport {
    pub fn decode(data: &[u8]) -> Option<Self> {
        Self::decode_for(data, crate::model::Device::default())
    }
    pub fn decode_for(data: &[u8], device: crate::model::Device) -> Option<Self> {
        let (max_x, max_y) = device.model.pen?;
        // El panel muestra la muestra válida más reciente del paquete BT.
        // Normalizar los campos comunes antes de validar sus límites.
        let mut sample = [0u8; 27];
        let data = if device.bluetooth {
            let frame = crate::hid::bluetooth_packet(data)?[1..99]
                .as_chunks::<14>()
                .0
                .iter()
                .rfind(|f| f[0] & 0x80 != 0)?;
            if frame[0] & 0x40 == 0 {
                return Some(Self::default());
            }
            sample[0] = 0x10;
            sample[1] = (frame[0] & 0x76) | u8::from(frame[0] & 9 != 0);
            sample[2..4].copy_from_slice(&frame[1..3]);
            sample[5..7].copy_from_slice(&frame[3..5]);
            sample[8..12].copy_from_slice(&frame[5..9]);
            sample[16] = frame[13];
            &sample[..]
        } else {
            data
        };
        if data.len() != 27 || data[0] != 0x10 {
            return None;
        }
        let flags = data[1];
        // El sensor puede detectar la herramienta antes de tener coordenadas válidas.
        if flags & 0x20 == 0 {
            return Some(Self {
                proximity: flags & 0x40 != 0,
                ..Self::default()
            });
        }
        let x = u32::from_le_bytes([data[2], data[3], data[4], 0]);
        let y = u32::from_le_bytes([data[5], data[6], data[7], 0]);
        let pressure = u16::from_le_bytes([data[8], data[9]]);
        let tilt_x = data[10] as i8;
        let tilt_y = data[11] as i8;
        if x > max_x
            || y > max_y
            || pressure > PRESSURE_MAX
            || data[16] > 63
            || !(-64..=63).contains(&tilt_x)
            || !(-64..=63).contains(&tilt_y)
        {
            return None;
        }
        Some(Self {
            proximity: true,
            in_range: true,
            contact: flags & 1 != 0,
            eraser: flags & 0x18 != 0,
            // El controlador Wacom interpreta ambos bits activos como BTN_STYLUS3.
            button: (flags >> 1) & 3,
            x,
            y,
            pressure,
            tilt_x,
            tilt_y,
            distance: data[16],
        })
    }

    pub fn percent(self) -> f64 {
        f64::from(self.pressure) * 100.0 / f64::from(PRESSURE_MAX)
    }

    pub fn json(self) -> String {
        self.json_for(crate::model::Device::default())
    }
    pub fn json_for(self, device: crate::model::Device) -> String {
        let (max_x, max_y) = device.model.pen.unwrap_or((X_MAX, Y_MAX));
        let code = device.model.code;
        let tool = if !self.in_range {
            "null"
        } else if self.eraser {
            "\"eraser\""
        } else {
            "\"pen\""
        };
        let axes = if self.in_range {
            format!(
                r#""x":{},"y":{},"tilt_x":{},"tilt_y":{},"distance":{}"#,
                self.x, self.y, self.tilt_x, self.tilt_y, self.distance
            )
        } else {
            r#""x":null,"y":null,"tilt_x":null,"tilt_y":null,"distance":null"#.into()
        };
        format!(
            r#"{{"version":1,"proximity":{},"in_range":{},"tool":{tool},"contact":{},"button":{},"pressure":{},"pressure_max":{PRESSURE_MAX},"percent":{:.2},"model":"{code}","x_max":{max_x},"y_max":{max_y},{axes}}}"#,
            self.proximity,
            self.in_range,
            self.contact,
            self.button,
            self.pressure,
            self.percent()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn packet() -> [u8; 27] {
        let mut b = [0; 27];
        b[0] = 0x10;
        b[1] = 0x61;
        b[2..12].copy_from_slice(&[0x00, 0xaf, 0, 0xa0, 0x73, 0, 0xff, 0x1f, 0xc0, 63]);
        b[16] = 9;
        b
    }
    #[test]
    fn full_pressure_signed_tilt_and_position() {
        let p = PenReport::decode(&packet()).unwrap();
        assert_eq!(
            (p.pressure, p.x, p.y, p.tilt_x, p.tilt_y, p.distance),
            (8191, 44800, 29600, -64, 63, 9)
        );
        assert!(p.in_range && p.proximity && p.contact && !p.eraser);
        assert_eq!(p.percent(), 100.0);
    }
    #[test]
    fn hover_buttons_and_eraser_are_distinct() {
        let mut b = packet();
        b[8..10].fill(0);
        for button in 0..=3 {
            b[1] = 0x60 | (button << 1);
            let p = PenReport::decode(&b).unwrap();
            assert!(!p.contact && !p.eraser);
            assert_eq!(p.button, button);
        }
        for flags in [0x70, 0x69] {
            b[1] = flags;
            let p = PenReport::decode(&b).unwrap();
            assert!(p.eraser);
            assert_eq!(p.contact, flags == 0x69);
        }
    }
    #[test]
    fn leaving_clears_last_values() {
        let mut b = packet();
        b[1] = 0x40;
        let p = PenReport::decode(&b).unwrap();
        assert!(p.proximity && !p.in_range && !p.contact);
        assert_eq!(p.pressure, 0);
        assert!(p.json().contains("\"x\":null"));
        b[1] = 0;
        assert_eq!(PenReport::decode(&b), Some(PenReport::default()));
    }
    #[test]
    fn rejects_other_reports_and_bad_samples() {
        assert_eq!(PenReport::decode(&packet()[..26]), None);
        for (index, value) in [
            (0, 0x11),
            (4, 1),
            (7, 1),
            (9, 32),
            (10, 64),
            (11, 191),
            (16, 64),
        ] {
            let mut b = packet();
            b[index] = value;
            assert_eq!(PenReport::decode(&b), None);
        }
    }
    #[test]
    fn ignores_tool_serial_and_timestamps() {
        let mut b = packet();
        let initial = PenReport::decode(&b);
        b[17..].fill(255);
        assert_eq!(initial, PenReport::decode(&b));
    }
}
