//! Teclado virtual de libevdev. Solo se abre si se ha solicitado la salida nativa.
use std::{
    collections::BTreeSet,
    ffi::{c_char, c_int, c_uint, c_void},
    io,
    ptr::{self, NonNull},
};
use wacom_deck_core::lang::tr;
use wacom_deck_core::{
    engine::Action,
    profiles::{Profiles, key_code},
};

const EV_SYN: u32 = 0;
const EV_KEY: u32 = 1;
const SYN_REPORT: u32 = 0;
const OPEN_MANAGED: i32 = -2;

#[link(name = "evdev")]
unsafe extern "C" {
    fn libevdev_new() -> *mut c_void;
    fn libevdev_free(dev: *mut c_void);
    fn libevdev_set_name(dev: *mut c_void, name: *const c_char);
    fn libevdev_set_id_bustype(dev: *mut c_void, bus: c_int);
    fn libevdev_enable_event_type(dev: *mut c_void, kind: c_uint) -> c_int;
    fn libevdev_enable_event_code(
        dev: *mut c_void,
        kind: c_uint,
        code: c_uint,
        data: *const c_void,
    ) -> c_int;
    fn libevdev_uinput_create_from_device(
        dev: *const c_void,
        fd: c_int,
        out: *mut *mut c_void,
    ) -> c_int;
    fn libevdev_uinput_destroy(dev: *mut c_void);
    fn libevdev_uinput_write_event(
        dev: *const c_void,
        kind: c_uint,
        code: c_uint,
        value: c_int,
    ) -> c_int;
}

fn check(result: i32) -> Result<(), String> {
    if result < 0 {
        Err(format!(
            "libevdev/uinput: {}",
            io::Error::from_raw_os_error(-result)
        ))
    } else {
        Ok(())
    }
}

fn key_codes(profiles: &Profiles) -> Result<BTreeSet<u32>, String> {
    // Declarar las teclas alfanuméricas para que udev lo clasifique como teclado
    // incluso si el perfil solo contiene modificadores y teclas de función.
    let mut codes: BTreeSet<u32> = (1..=58).collect();
    for p in profiles.iter() {
        let buttons = p.buttons.iter().flat_map(|b| b.keys.iter());
        let ring = p
            .modes
            .iter()
            .flat_map(|m| [&m.clockwise, &m.counterclockwise]);
        let menu = p.menu.iter().flat_map(|m| &m.items).flat_map(|i| &i.keys);
        for name in buttons.chain(ring).chain(menu) {
            codes.insert(key_code(name)? as u32);
        }
    }
    Ok(codes)
}

struct Definition(NonNull<c_void>);

impl Drop for Definition {
    fn drop(&mut self) {
        // SAFETY: el descriptor se obtuvo de libevdev_new y tiene propietario único.
        unsafe { libevdev_free(self.0.as_ptr()) }
    }
}

impl Definition {
    fn new(profiles: &Profiles) -> Result<Self, String> {
        let codes = key_codes(profiles)?;
        // SAFETY: libevdev_new devuelve un descriptor propio o NULL. EV_KEY no usa datos.
        unsafe {
            let dev = Self(NonNull::new(libevdev_new()).ok_or(tr(
                "No se pudo crear el teclado",
                "Could not create the keyboard",
            ))?);
            let d = dev.0.as_ptr();
            libevdev_set_name(d, c"wacom-pad-krita".as_ptr());
            libevdev_set_id_bustype(d, 3); // BUS_USB, como el teclado virtual anterior.
            check(libevdev_enable_event_type(d, EV_KEY))?;
            for code in codes {
                check(libevdev_enable_event_code(d, EV_KEY, code, ptr::null()))?;
            }
            Ok(dev)
        }
    }
}

/// Destino de los atajos. Las pruebas del servicio lo sustituyen para no crear
/// un teclado del sistema.
pub trait Output: Sized {
    /// Otro destino si los perfiles necesitan teclas que este no declara.
    fn replacement(&self, profiles: &Profiles) -> Result<Option<Self>, String>;
    fn send(&mut self, actions: &[Action]) -> Result<(), String>;
}

pub struct Keyboard(NonNull<c_void>, BTreeSet<u32>);

impl Keyboard {
    pub fn open(profiles: &Profiles) -> Result<Self, String> {
        let devices =
            std::fs::read_to_string("/proc/bus/input/devices").map_err(|e| e.to_string())?;
        if devices.lines().any(|l| l == "N: Name=\"wacom-pad-krita\"") {
            return Err(tr(
                "Ya existe wacom-pad-krita. Se cancela la salida para no duplicar atajos.",
                "wacom-pad-krita already exists. Output cancelled to avoid duplicate shortcuts.",
            )
            .into());
        }
        Self::create(profiles)
    }

    fn create(profiles: &Profiles) -> Result<Self, String> {
        let codes = key_codes(profiles)?;
        let dev = Definition::new(profiles)?;
        let mut out = ptr::null_mut();
        // SAFETY: libevdev copia la definición. OPEN_MANAGED le delega la vida del fd.
        check(unsafe {
            libevdev_uinput_create_from_device(dev.0.as_ptr(), OPEN_MANAGED, &mut out)
        })?;
        Ok(Self(
            NonNull::new(out).ok_or(tr(
                "No se obtuvo el teclado uinput",
                "The uinput keyboard was not created",
            ))?,
            codes,
        ))
    }
}

impl Output for Keyboard {
    // Al ampliar los códigos, preparar el dispositivo antes de retirar el
    // anterior. Un fallo conserva tanto el teclado como el perfil activo.
    fn replacement(&self, profiles: &Profiles) -> Result<Option<Self>, String> {
        if key_codes(profiles)?.is_subset(&self.1) {
            Ok(None)
        } else {
            Self::create(profiles).map(Some)
        }
    }

    fn send(&mut self, actions: &[Action]) -> Result<(), String> {
        emit(actions, |kind, code, value| {
            // SAFETY: el dispositivo permanece abierto durante toda la llamada.
            check(unsafe { libevdev_uinput_write_event(self.0.as_ptr(), kind, code, value) })
        })
    }
}

impl Drop for Keyboard {
    fn drop(&mut self) {
        // SAFETY: este es el único propietario del teclado y su descriptor gestionado.
        unsafe { libevdev_uinput_destroy(self.0.as_ptr()) }
    }
}

fn emit(
    actions: &[Action],
    mut write: impl FnMut(u32, u32, i32) -> Result<(), String>,
) -> Result<(), String> {
    for action in actions {
        let (key, value) = match action {
            Action::Press(key) => (key, 1),
            Action::Release(key) => (key, 0),
            _ => continue,
        };
        write(EV_KEY, key_code(key)? as u32, value)?;
        write(EV_SYN, SYN_REPORT, 0)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;
    use wacom_deck_core::{hid::PadReport, state::State};

    fn session() -> State {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Docs/krita.toml");
        let p = Profiles::load(&path).unwrap();
        // Construir la definición real de libevdev sin crear un teclado del sistema.
        Definition::new(&p).unwrap();
        let mut s = State::new(p);
        s.set_native(true);
        s.focus(Some("krita".into()));
        s.connect(true);
        s
    }

    fn keys(actions: Vec<Action>) -> Vec<(u32, i32)> {
        let mut events = vec![];
        emit(&actions, |kind, code, value| {
            events.push((kind, code, value));
            Ok(())
        })
        .unwrap();
        assert_eq!(events.len() % 2, 0);
        events
            .as_chunks::<2>()
            .0
            .iter()
            .map(|pair| {
                assert_eq!(pair[0].0, EV_KEY);
                assert_eq!(pair[1], (EV_SYN, SYN_REPORT, 0));
                (pair[0].1, pair[0].2)
            })
            .collect()
    }
    fn buttons(pressed: u8) -> PadReport {
        PadReport {
            pressed,
            contacts: pressed,
            ..Default::default()
        }
    }

    #[test]
    fn eight_shortcuts_are_released_in_reverse_order() {
        let mut s = session();
        for (i, codes) in [
            vec![29, 44],
            vec![29, 42, 44],
            vec![18],
            vec![48],
            vec![42],
            vec![29],
            vec![47],
            vec![57],
        ]
        .into_iter()
        .enumerate()
        {
            let down = buttons(1 << i);
            assert_eq!(
                keys(s.report(down, 0)),
                codes.iter().map(|&code| (code, 1)).collect::<Vec<_>>()
            );
            assert!(keys(s.report(down, 5)).is_empty());
            assert_eq!(
                keys(s.report(buttons(0), 10)),
                codes
                    .iter()
                    .rev()
                    .map(|&code| (code, 0))
                    .collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn focus_and_disconnect_release_shared_modifiers() {
        let mut s = session();
        assert_eq!(keys(s.report(buttons(32), 0)), [(29, 1)]);
        assert_eq!(keys(s.report(buttons(33), 1)), [(44, 1)]);
        assert_eq!(keys(s.report(buttons(32), 2)), [(44, 0)]);
        assert_eq!(keys(s.focus(None)), [(29, 0)]);
        assert!(keys(s.report(buttons(1), 5)).is_empty());
        s.focus(Some("org.kde.krita".into()));
        assert!(keys(s.report(buttons(1), 7)).is_empty());
        s.report(buttons(0), 8);
        s.report(buttons(2), 9);
        assert_eq!(keys(s.connect(false)), [(44, 0), (42, 0), (29, 0)]);
        assert!(keys(s.report(buttons(2), 11)).is_empty());
    }

    #[test]
    fn ring_and_map_use_the_same_mode() {
        let mut s = session();
        let center = PadReport {
            center: true,
            ..Default::default()
        };
        let mut now = 0;
        for (index, (step, cw, ccw)) in [(3, 27, 26), (6, 13, 12), (6, 7, 5), (9, 104, 109)]
            .into_iter()
            .enumerate()
        {
            let ring = |pos| PadReport {
                ring: Some(pos),
                ..Default::default()
            };
            assert!(s.snapshot().contains("\"read_only\":false"));
            assert!(s.snapshot().contains(&format!("\"mode\":{}", index + 1)));
            assert!(keys(s.report(ring(0), now)).is_empty());
            assert_eq!(keys(s.report(ring(step), now + 1)), [(cw, 1), (cw, 0)]);
            assert_eq!(keys(s.report(ring(0), now + 2)), [(ccw, 1), (ccw, 0)]);
            s.report(center, now + 3);
            s.tick(now + 503);
            assert!(s.snapshot().contains("\"map_visible\":true"));
            assert_eq!(s.report(buttons(0), now + 504), [Action::HideMap]);
            s.report(center, now + 510);
            assert_eq!(
                s.report(buttons(0), now + 540),
                [Action::ModeChanged((index + 1) % 4 + 1)]
            );
            now += 600;
        }
    }
    #[test]
    fn menu_keys_are_declared() {
        let dir = std::env::temp_dir().join(format!("wacom-deck-keys-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let text = include_str!("../../../Docs/krita.toml").to_owned()
            + include_str!("../../core/tests/menu.toml");
        std::fs::write(dir.join("krita.toml"), text).unwrap();
        let profiles = Profiles::load(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        // F13 solo aparece en el menú y queda fuera del bloque alfanumérico.
        let code = key_code("KEY_F13").unwrap() as u32;
        assert!(code > 58);
        assert!(key_codes(&profiles.unwrap()).unwrap().contains(&code));
    }
    #[test]
    fn bluetooth_ring_switches_from_brush_to_zoom_on_release() {
        let mut s = session();
        s.select(wacom_deck_core::model::Device::identify("0005", "0360").unwrap());
        let report = |id, center, wheel| {
            let mut data = [0; 361];
            data[0] = id;
            data[281] = center;
            data[285] = wheel;
            PadReport::bluetooth(&data).unwrap()
        };
        // Giro horario de tres posiciones y fin de contacto.
        assert!(s.report(report(0x80, 0, 0x80 | 20), 0).is_empty());
        assert_eq!(
            keys(s.report(report(0x81, 0, 0x80 | 17), 10)),
            [(27, 1), (27, 0)]
        );
        assert!(s.report(report(0x80, 0, 0), 20).is_empty());
        // Los informes repetidos del botón central no deben avanzar modos.
        for t in [40, 60, 80] {
            assert!(s.report(report(0x80, 0x40, 0), t).is_empty());
        }
        assert_eq!(s.report(report(0x81, 0, 0), 120), [Action::ModeChanged(2)]);
        assert!(s.snapshot().contains(r#""label":"Zoom""#));
        assert!(s.report(report(0x80, 0, 0x80 | 20), 130).is_empty());
        assert_eq!(
            keys(s.report(report(0x81, 0, 0x80 | 14), 140)),
            [(13, 1), (13, 0)]
        );
        assert_eq!(
            keys(s.report(report(0x80, 0, 0x80 | 20), 150)),
            [(12, 1), (12, 0)]
        );
    }

    #[test]
    fn negative_results_are_system_errors() {
        assert_eq!(check(0), Ok(()));
        assert_eq!(check(1), Ok(()));
        let denied = io::Error::from_raw_os_error(13).to_string();
        assert!(check(-13).unwrap_err().ends_with(&denied));
    }

    #[test]
    fn failed_write_stops_the_sequence() {
        let mut s = session();
        let actions = s.report(buttons(2), 0);
        let mut attempts = 0;
        let result = emit(&actions, |_, _, _| {
            attempts += 1;
            Err("fallo".into())
        });
        assert!(result.is_err());
        assert_eq!(attempts, 1);
    }
}
