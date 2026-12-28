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
            let pad = evdev_pad(&inventory).ok_or(tr(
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

// Los modelos con informes directos no se leen por evdev, aunque falte su permiso.
fn evdev_pad(inventory: &str) -> Option<crate::Pad<'_>> {
    crate::pads(inventory).find(|p| !p.device.raw() && p.device.selected())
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
                // Al levantar el dedo el kernel envía la posición 0. Con una tecla
                // pulsada ABS_MISC sigue activo y no la distingue de un contacto
                // real, así que se prefiere perder ese paso a emitir un atajo.
                let held = r.pressed != 0 || r.center;
                if !self.prox || (held && r.ring == Some(0)) {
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
    use crate::{engine::Action, profiles::Profiles, state::State};

    const KEY: u16 = 1;
    const REL: u16 = 2;
    const ABS: u16 = 3;
    const WHEEL: u16 = 8;
    const MISC: u16 = 40;

    fn device(product: &str) -> Device {
        Device::identify("0003", product).unwrap()
    }

    /// Enviar los eventos de un informe y su cierre.
    fn frame(e: &mut Events, d: Device, events: &[(u16, u16, i32)]) -> PadReport {
        for &(ty, code, value) in events {
            assert_eq!(e.consume(d, ty, code, value), Ok(None));
        }
        e.consume(d, 0, 0, 0).unwrap().unwrap()
    }

    /// Eventos del anillo según wacom_wac.c de Linux 7.3. Sin contacto envía
    /// una posición sin sentido seguida de cero. ABS_MISC solo vuelve a cero
    /// si tampoco hay teclas pulsadas.
    fn ring(position: Option<i32>, held: bool) -> Vec<(u16, u16, i32)> {
        let mut events = match position {
            Some(p) => vec![(ABS, WHEEL, p)],
            None => vec![(ABS, WHEEL, 12), (ABS, WHEEL, 0)],
        };
        let active = held || position.is_some();
        events.push((ABS, MISC, if active { 15 } else { 0 }));
        events
    }

    #[test]
    fn two_dials_ignore_hires_and_reset_relative_ticks() {
        let mut e = Events::default();
        let d = device("03f7");
        for (ty, code, v) in [(2, 8, -1), (2, 0xb, -120), (2, 6, 2), (1, 0x109, 1)] {
            e.consume(d, ty, code, v).unwrap();
        }
        let frame = e.consume(d, 0, 0, 0).unwrap().unwrap();
        assert_eq!(frame.turns, [1, 2]);
        assert!(frame.second);
        assert_eq!(e.consume(d, 0, 0, 0).unwrap().unwrap().turns, [0, 0]);
        assert!(e.consume(d, 0, 3, 0).is_err());
    }

    #[test]
    fn each_button_changes_only_its_own_control() {
        // Teclas, centro y segundo centro de cada modelo sin informes directos.
        for (product, keys, dials) in [
            ("0392", 6, 1),
            ("03dc", 6, 1),
            ("03f7", 8, 2),
            ("0374", 4, 0),
        ] {
            let d = device(product);
            assert!(!d.raw());
            for index in 0..10 {
                let expected = PadReport {
                    pressed: if index < keys { 1 << index } else { 0 },
                    center: index == keys && dials > 0,
                    second: index == keys + 1 && dials > 1,
                    ..Default::default()
                };
                let mut e = Events::default();
                let code = 0x100 + index;
                let down = frame(&mut e, d, &[(KEY, code, 1), (ABS, MISC, 15)]);
                assert_eq!(down, expected, "{product} {index}");
                // La repetición automática no es una pulsación nueva ni un final.
                assert_eq!(frame(&mut e, d, &[(KEY, code, 2)]), expected);
                let up = frame(&mut e, d, &[(KEY, code, 0), (ABS, MISC, 0)]);
                assert_eq!(up, PadReport::default(), "{product} {index}");
            }
        }
    }

    #[test]
    fn held_buttons_are_independent() {
        let mut e = Events::default();
        let d = device("0374");
        assert_eq!(frame(&mut e, d, &[(KEY, 0x100, 1)]).pressed, 0b0001);
        assert_eq!(frame(&mut e, d, &[(KEY, 0x103, 1)]).pressed, 0b1001);
        assert_eq!(frame(&mut e, d, &[(KEY, 0x100, 0)]).pressed, 0b1000);
        assert_eq!(frame(&mut e, d, &[(KEY, 0x103, 0)]).pressed, 0);
    }

    #[test]
    fn dial_steps_accumulate_within_limits() {
        let mut e = Events::default();
        let d = device("03f7");
        let steps = [(REL, 8, -2), (REL, 8, -1), (REL, 6, -3), (REL, 6, 1)];
        assert_eq!(frame(&mut e, d, &steps).turns, [3, -2]);
        assert_eq!(frame(&mut e, d, &[(REL, 8, 64)]).turns, [-64, 0]);
        // Un valor imposible se descarta entero y la suma no pasa del límite.
        assert_eq!(frame(&mut e, d, &[(REL, 8, 65)]).turns, [0, 0]);
        let fast = [(REL, 6, 60), (REL, 6, 60)];
        assert_eq!(frame(&mut e, d, &fast).turns, [0, 64]);
        // Los diales no usan la posición del anillo, ni al revés.
        assert_eq!(frame(&mut e, d, &ring(Some(5), false)).ring, None);
        let mut e = Events::default();
        assert_eq!(frame(&mut e, device("0392"), &steps).turns, [0, 0]);
        let mut e = Events::default();
        assert_eq!(
            frame(&mut e, device("0374"), &ring(Some(5), false)).ring,
            None
        );
    }

    #[test]
    fn ring_position_needs_contact() {
        let mut e = Events::default();
        let d = device("0392");
        for position in [0, 1, 71, 0] {
            let report = frame(&mut e, d, &ring(Some(position), false));
            assert_eq!(report.ring, Some(position as u8));
        }
        assert_eq!(frame(&mut e, d, &ring(None, false)).ring, None);
        assert_eq!(frame(&mut e, d, &ring(Some(72), false)).ring, None);
        assert_eq!(frame(&mut e, d, &ring(Some(-1), false)).ring, None);
    }

    fn session(d: Device) -> State {
        let dir = std::env::temp_dir().join(format!("wacom-deck-evdev-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let text = include_str!("../../../Docs/krita.toml").to_owned()
            + &crate::MENU_SAMPLE.replace("button = 8", "button = 6");
        fs::write(dir.join("krita.toml"), text).unwrap();
        let profiles = Profiles::load(&dir);
        fs::remove_dir_all(&dir).unwrap();
        let mut state = State::new(profiles.unwrap());
        state.focus(Some("krita".into()));
        state.select(d);
        assert_eq!(state.menu_key(), Some(5));
        state
    }

    #[test]
    fn a_held_key_does_not_simulate_ring_contact() {
        let d = device("0392");
        let mut s = session(d);
        let mut e = Events::default();
        let mut send = |events: &[_]| s.report(frame(&mut e, d, events), 0);
        let key = |code, value, position| {
            let mut events = vec![(KEY, code, value)];
            events.extend(ring(position, value == 1));
            events
        };
        // Abrir el menú y soltar sin tocar el anillo no ejecuta nada.
        assert!(send(&key(0x105, 1, None)).is_empty());
        assert!(send(&key(0x105, 0, None)).is_empty());
        // Con otra tecla pulsada solo cuenta el giro, no apoyar ni levantar.
        assert_eq!(send(&key(0x102, 1, None)).len(), 1);
        assert!(send(&ring(Some(5), true)).is_empty());
        let turn = send(&ring(Some(8), true));
        assert_eq!(turn[0], Action::Press("KEY_RIGHTBRACE".into()));
        assert_eq!(turn.len(), 2);
        assert!(send(&ring(None, true)).is_empty());
        assert!(send(&ring(Some(9), true)).is_empty());
        assert_eq!(send(&key(0x102, 0, None)).len(), 1);
        // El centro mantenido tampoco cuenta como contacto.
        assert!(send(&key(0x106, 1, None)).is_empty());
        assert!(send(&ring(Some(5), true)).is_empty());
    }

    #[test]
    fn reader_decodes_the_kernel_layout() {
        let path = std::env::temp_dir().join(format!("wacom-deck-events-{}", std::process::id()));
        let mut bytes = Vec::new();
        for (ty, code, value) in [
            (KEY, 0x101, 1),
            (ABS, MISC, 15),
            (0, 0, 0),
            (REL, 6, -2),
            (0, 0, 0),
        ] {
            // La marca de tiempo ocupa dos enteros largos. Con ceros parecería
            // un cierre de informe si se leyera como evento.
            bytes.extend([0; 2 * size_of::<std::ffi::c_long>()]);
            bytes.extend(ty.to_ne_bytes());
            bytes.extend(code.to_ne_bytes());
            bytes.extend(i32::to_ne_bytes(value));
        }
        fs::write(&path, bytes).unwrap();
        let mut reader = Reader {
            device: device("03f7"),
            path: path.clone(),
            file: SessionReader::new(File::open(&path).unwrap()),
            events: Events::default(),
        };
        fs::remove_file(&path).unwrap();
        let report = reader.report().unwrap();
        assert_eq!((report.pressed, report.turns), (2, [0, 0]));
        let report = reader.report().unwrap();
        assert_eq!((report.pressed, report.turns), (2, [0, -2]));
        // Al terminar los datos se informa del corte para volver a conectar.
        assert!(reader.report().is_err());
    }

    #[test]
    fn models_with_direct_reports_are_not_read_as_evdev() {
        let pad = |product, event| {
            format!(
                "I: Bus=0003 Vendor=056a Product={product} Version=0110\nN: Name=\"Wacom Pad\"\nH: Handlers={event} \n\n"
            )
        };
        let raw = pad("0357", "event3") + &pad("0358", "event4");
        assert!(evdev_pad(&raw).is_none());
        let inventory = raw + &pad("0374", "event5");
        assert_eq!(evdev_pad(&inventory).unwrap().event, "event5");
    }
}
