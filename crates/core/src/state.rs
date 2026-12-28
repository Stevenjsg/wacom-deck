use crate::lang::tr;
use crate::{
    engine::{Action, Engine},
    hid::PadReport,
    profiles::Profiles,
};
use std::fmt::Write;

pub struct State {
    engine: Engine,
    native: bool,
    class: Option<String>,
    focus_id: u64,
    pad: Option<PadReport>,
    /// Momento del aviso si el centro sigue pulsado por Bluetooth.
    center_alert: Option<u64>,
    center_warning: bool,
}

// La PTH-660 se desconecta unos 3,2 s después de pulsar el centro. El aviso
// debe llegar con margen aunque se configure una espera mayor.
const LATEST_ALERT: u64 = 1500;

impl State {
    pub fn new(profiles: Profiles) -> Self {
        Self {
            engine: Engine::new(profiles),
            native: false,
            class: None,
            focus_id: 0,
            pad: None,
            center_alert: None,
            center_warning: false,
        }
    }

    pub fn reset_input(&mut self) -> Vec<Action> {
        self.engine.reset()
    }

    pub fn replace(&mut self, profiles: Profiles) -> Vec<Action> {
        self.engine.replace(profiles)
    }

    pub fn set_native(&mut self, active: bool) {
        self.native = active;
    }

    pub fn focus(&mut self, class: Option<String>) -> Vec<Action> {
        let releases = self.engine.focus(class.as_deref().unwrap_or_default());
        self.class = class;
        self.focus_id = self.focus_id.wrapping_add(1);
        releases
    }

    pub fn select(&mut self, device: crate::model::Device) -> Vec<Action> {
        self.clear_center();
        self.pad = Some(PadReport::default());
        self.engine.select(device)
    }

    fn clear_center(&mut self) {
        self.center_alert = None;
        self.center_warning = false;
    }

    pub fn connect(&mut self, connected: bool) -> Vec<Action> {
        self.clear_center();
        let releases = self.engine.reset();
        self.pad = connected.then(PadReport::default);
        releases
    }

    pub fn report(&mut self, report: PadReport, ms: u64) -> Vec<Action> {
        let Some(last) = self.pad else {
            return Vec::new();
        };
        self.pad = Some(report);
        let device = self.engine.device;
        if !(device.bluetooth && report.center) {
            self.clear_center();
        } else if !last.center {
            // No depende del perfil: la desconexión ocurre en cualquier ventana.
            let wait = self.engine.settings().center_hold(device);
            self.center_alert = Some(ms.saturating_add(wait.min(LATEST_ALERT)));
        }
        report.apply(last, &mut self.engine, ms)
    }

    /// Tecla física, empezando en 0, que abre el menú del perfil activo.
    pub fn menu_key(&self) -> Option<usize> {
        (0..self.engine.key_count()).find(|&i| self.engine.opens_menu(i))
    }

    // Linux puede avanzar el LED al pulsar. Esperar a soltar permite
    // restaurarlo también tras una consulta larga sin cambio de modo.
    pub fn led_mode(&self) -> Option<u8> {
        if !self.native || !self.engine.device.verified() || self.pad?.center {
            return None;
        }
        self.engine.mode().map(|(number, _)| number as u8)
    }

    pub fn deadline(&self) -> Option<u64> {
        self.engine
            .deadline()
            .into_iter()
            .chain(self.center_alert)
            .min()
    }

    pub fn tick(&mut self, ms: u64) {
        self.engine.tick(ms);
        if self.center_alert.is_some_and(|at| ms >= at) {
            self.center_alert = None;
            self.center_warning = true;
        }
    }

    pub fn snapshot(&self) -> String {
        let mut out = format!(
            r#"{{"version":1,"language":"{}","read_only":{},"focus_id":{}"#,
            self.engine.settings().language.code(),
            !self.native,
            self.focus_id
        );
        write!(out, r#","settings":{}"#, self.engine.settings().json()).unwrap();
        let class = self
            .class
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(quoted)
            .unwrap_or_else(|| "null".into());
        let pad = self.pad.unwrap_or_default();
        let device = self.engine.device;
        let dial = self.engine.dial;
        write!(
            out,
            r#","device":{},"transport":"{}","dial":{},"experimental":{}"#,
            device.model.json(),
            device.bus(),
            dial + 1,
            !device.verified()
        )
        .unwrap();
        let pressed_map = self.engine.profile().is_some()
            && (!device.raw() || device.bluetooth)
            && self.engine.menu().is_none()
            && (0..self.engine.key_count())
                .any(|i| pad.pressed & (1 << i) != 0 && !self.engine.opens_menu(i));
        write!(
            out,
            r#","connected":{},"hyprland":{},"class":{},"map_visible":{},"center_warning":{},"center":{},"position":{}"#,
            self.pad.is_some(),
            self.class.is_some(),
            class,
            self.engine.map_visible() || pressed_map,
            self.center_warning,
            if dial == 0 { pad.center } else { pad.second },
            pad.ring.map(|v|v.to_string()).unwrap_or_else(||"null".into())
        ).unwrap();
        match pad.battery {
            Some(b) => write!(
                out,
                r#","battery":{{"percent":{},"charging":{}}}"#,
                b.percent, b.charging
            )
            .unwrap(),
            None => out.push_str(r#","battery":null"#),
        }
        match self.engine.menu() {
            Some((menu, selected)) => {
                let items: Vec<_> = menu
                    .items
                    .iter()
                    .map(|i| {
                        let (name, keys) = (quoted(&i.name), key_list(&i.keys));
                        format!(r#"{{"name":{name},"keys":[{keys}]}}"#)
                    })
                    .collect();
                write!(
                    out,
                    r#","menu":{{"selected":{},"items":[{}]}}"#,
                    selected.map_or("null".into(), |i| (i + 1).to_string()),
                    items.join(",")
                )
                .unwrap();
            }
            None => out.push_str(r#","menu":null"#),
        }
        if let Some(p) = self.engine.profile() {
            write!(out, r#","profile":{}"#, quoted(&p.name)).unwrap();
            if let Some((number, m)) = self.engine.mode() {
                write!(
                    out,
                    r#","mode":{},"total":{},"label":{},"clockwise":{},"counterclockwise":{}"#,
                    number,
                    self.engine.total(),
                    quoted(&m.name),
                    quoted(&m.clockwise),
                    quoted(&m.counterclockwise)
                )
                .unwrap();
            } else {
                out.push_str(r#","mode":null,"total":0,"label":null"#);
            }
            out.push_str(r#","buttons":["#);
            for i in 0..self.engine.key_count() {
                let b = self.engine.assignment(i).unwrap();
                let menu = self.engine.opens_menu(i);
                if i != 0 {
                    out.push(',');
                }
                write!(
                    out,
                    r#"{{"number":{},"name":{},"keys":[{}],"menu":{menu},"touched":{},"pressed":{}}}"#,
                    i + 1,
                    if menu { quoted(tr("Menú radial", "Radial menu")) } else { quoted(&b.name) },
                    if menu { String::new() } else { key_list(&b.keys) },
                    self.engine.contacts() & (1 << i) != 0,
                    pad.pressed & (1 << i) != 0
                )
                .unwrap();
            }
            out.push(']');
        } else {
            out.push_str(r#","profile":null,"mode":null,"total":0,"label":null,"clockwise":null,"counterclockwise":null,"buttons":[]"#);
        }
        out.push_str("}\n");
        out
    }
}

fn key_list(keys: &[String]) -> String {
    keys.iter().map(|s| quoted(s)).collect::<Vec<_>>().join(",")
}

pub fn quoted(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            '\0'..='\u{1f}' => write!(out, "\\u{:04x}", c as u32).unwrap(),
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::Write,
        process::{Command, Stdio},
    };

    fn session() -> State {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Docs/krita.toml");
        let mut state = State::new(Profiles::load(&path).unwrap());
        state.connect(true);
        state.focus(Some("org.kde.krita".into()));
        state
    }

    fn check(state: &State, filter: &str) {
        let snapshot = state.snapshot();
        assert_eq!(snapshot.lines().count(), 1);
        let mut child = Command::new("jq")
            .args(["-e", filter])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        child
            .stdin
            .take()
            .unwrap()
            .write_all(snapshot.as_bytes())
            .unwrap();
        assert!(child.wait().unwrap().success(), "{snapshot}");
    }

    #[test]
    fn bluetooth_touch_shows_only_after_hold_and_clears_on_lift() {
        let mut s = session();
        s.select(crate::model::Device::identify("0005", "0360").unwrap());
        let mut data = [0; 361];
        data[0] = 0x81;
        data[283] = 0x04;
        assert!(s.report(PadReport::bluetooth(&data).unwrap(), 0).is_empty());
        check(
            &s,
            ".read_only and .buttons[2].touched and (.buttons[2].pressed | not) and (.map_visible | not)",
        );
        s.tick(s.deadline().unwrap());
        check(&s, ".map_visible and .buttons[2].touched");
        data[283] = 0;
        s.report(PadReport::bluetooth(&data).unwrap(), 2000);
        check(&s, "(.map_visible | not) and (.buttons[2].touched | not)");
    }

    #[test]
    fn menu_is_published_while_the_key_is_held() {
        let dir = std::env::temp_dir().join(format!("wacom-deck-menu-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let text = include_str!("../../../Docs/krita.toml").to_owned() + crate::MENU_SAMPLE;
        std::fs::write(dir.join("krita.toml"), text).unwrap();
        let profiles = Profiles::load(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        let mut s = State::new(profiles.unwrap());
        s.focus(Some("krita".into()));
        s.select(crate::model::Device::identify("0005", "0360").unwrap());
        assert_eq!(s.menu_key(), Some(7));
        check(
            &s,
            r#".menu==null and .buttons[7].menu and .buttons[7].keys==[] and (.buttons[0].menu | not)"#,
        );
        let mut data = [0; 361];
        data[0] = 0x80;
        data[282] = 0x80;
        data[283] = 0x80;
        s.report(PadReport::bluetooth(&data).unwrap(), 0);
        check(
            &s,
            r#".menu.selected==null and (.menu.items|length)==4 and .menu.items[1].keys==["KEY_LEFTCTRL","KEY_S"] and (.map_visible | not)"#,
        );
        assert_eq!(s.deadline(), None);
        // Por Bluetooth una tecla pulsada muestra el mapa, pero no la del menú.
        data[281] = 0x40;
        s.report(PadReport::bluetooth(&data).unwrap(), 10);
        check(
            &s,
            "(.map_visible | not) and .menu==null and .buttons[7].pressed",
        );
    }

    #[test]
    fn battery_is_published_only_while_known() {
        let mut s = session();
        check(&s, ".battery==null");
        s.select(crate::model::Device::identify("0005", "0360").unwrap());
        check(&s, ".connected and .battery==null");
        let mut data = [0; 361];
        data[0] = 0x80;
        data[284] = 82;
        assert!(s.report(PadReport::bluetooth(&data).unwrap(), 0).is_empty());
        check(&s, r#".battery=={"percent":82,"charging":false}"#);
        data[284] = 0x80 | 83;
        s.report(PadReport::bluetooth(&data).unwrap(), 10);
        s.focus(Some("sin-perfil".into()));
        check(
            &s,
            r#".profile==null and .battery=={"percent":83,"charging":true}"#,
        );
        s.connect(false);
        check(&s, "(.connected | not) and .battery==null");
    }

    #[test]
    fn bluetooth_map_in_read_only_session() {
        let mut s = session();
        let device = crate::model::Device::identify("0005", "0360").unwrap();
        s.select(device);
        let mut data = [0; 361];
        data[0] = 0x80;
        data[282] = 2;
        s.report(PadReport::bluetooth(&data).unwrap(), 0);
        check(
            &s,
            r#".transport=="bluetooth" and .connected and .read_only and .map_visible and .buttons[1].pressed"#,
        );
        data[282] = 0;
        s.report(PadReport::bluetooth(&data).unwrap(), 100);
        check(&s, ".map_visible == false");
        data[281] = 0x40;
        s.report(PadReport::bluetooth(&data).unwrap(), 150);
        let deadline = s.deadline().unwrap();
        s.tick(deadline);
        check(
            &s,
            ".center and .center_warning and (.map_visible | not) and .mode==1",
        );
        assert_eq!(s.deadline(), None);
        data[281] = 0;
        s.report(PadReport::bluetooth(&data).unwrap(), deadline + 1);
        check(&s, "(.center_warning or .map_visible | not) and .mode==1");
        s.focus(Some("sin-perfil".into()));
        data[282] = 2;
        s.report(PadReport::bluetooth(&data).unwrap(), deadline + 2);
        check(&s, "(.map_visible | not) and .profile==null");
    }

    #[test]
    fn center_warning_is_bluetooth_only_and_precedes_the_disconnection() {
        let held = PadReport {
            center: true,
            ..Default::default()
        };
        let bluetooth = crate::model::Device::identify("0005", "0360").unwrap();
        let mut s = session();
        s.select(bluetooth);
        // También sin perfil, y los informes repetidos no reinician el plazo.
        s.focus(Some("sin-perfil".into()));
        s.report(held, 1000);
        s.report(held, 1400);
        assert_eq!(s.deadline(), Some(1500));
        s.tick(1499);
        check(&s, ".center_warning==false");
        s.tick(1500);
        check(&s, ".center_warning and .profile==null");
        s.report(PadReport::default(), 1600);
        check(&s, ".center_warning==false");
        // Desconectar o reconectar retira el aviso y su plazo.
        s.report(held, 2000);
        s.tick(2500);
        s.connect(false);
        check(&s, ".center_warning==false and .connected==false");
        s.select(bluetooth);
        s.report(held, 3000);
        s.select(crate::model::Device::default());
        assert_eq!(s.deadline(), None);
        // Por USB el centro mantenido sigue abriendo el mapa.
        s.focus(Some("krita".into()));
        s.report(held, 4000);
        s.tick(4500);
        check(&s, ".map_visible and .center_warning==false");
    }

    #[test]
    fn long_center_wait_does_not_delay_the_warning() {
        let dir = std::env::temp_dir().join(format!("wacom-deck-alert-{}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        std::fs::write(
            dir.join("krita.toml"),
            include_str!("../../../Docs/krita.toml"),
        )
        .unwrap();
        std::fs::write(dir.join("settings.toml"), "[bluetooth]\nhold_ms = 9000\n").unwrap();
        let profiles = Profiles::load(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        let mut s = State::new(profiles.unwrap());
        s.select(crate::model::Device::identify("0005", "0360").unwrap());
        s.report(
            PadReport {
                center: true,
                ..Default::default()
            },
            0,
        );
        assert_eq!(s.deadline(), Some(LATEST_ALERT));
    }

    #[test]
    fn observer_reports_mode_contacts_and_focus_loss() {
        let mut s = session();
        s.report(
            PadReport {
                center: true,
                ..Default::default()
            },
            0,
        );
        s.report(
            PadReport {
                pressed: 4,
                contacts: 4,
                ring: Some(71),
                ..Default::default()
            },
            100,
        );
        assert_eq!(s.deadline(), Some(1100));
        s.tick(1099);
        check(
            &s,
            ".buttons[2].touched and .buttons[2].pressed and (.map_visible | not)",
        );
        s.tick(1100);
        check(
            &s,
            r#".connected and .hyprland and .read_only and .map_visible and .buttons[2].touched and .buttons[2].pressed and .buttons[2].keys==["KEY_E"] and .mode==2 and .label=="Zoom" and .position==71"#,
        );
        s.focus(Some("browser".into()));
        check(
            &s,
            ".hyprland and .profile==null and .buttons==[] and .map_visible==false",
        );
        s.focus(None);
        check(&s, ".hyprland==false and .mode==null and .class==null");
        s.focus(Some("Krita".into()));
        check(&s, ".mode==2 and .map_visible==false");
    }

    #[test]
    fn pending_contact_is_cancelled_on_window_change_or_disconnect() {
        let mut s = session();
        let touch = PadReport {
            contacts: 1,
            ..Default::default()
        };
        s.report(touch, 0);
        s.focus(Some("krita".into()));
        assert_eq!(s.deadline(), None);
        s.tick(1000);
        check(&s, ".map_visible==false");
        s.report(touch, 1010);
        assert_eq!(s.deadline(), Some(2010));
        s.connect(false);
        s.connect(true);
        assert_eq!(s.deadline(), None);
        s.tick(2020);
        check(&s, ".map_visible==false");
    }

    #[test]
    fn timer_and_reconnection_cancel_pending_actions() {
        let mut s = session();
        s.report(
            PadReport {
                center: true,
                ..Default::default()
            },
            10,
        );
        assert_eq!(s.deadline(), Some(510));
        s.tick(509);
        check(&s, ".map_visible==false");
        s.tick(510);
        check(&s, ".map_visible");
        s.connect(false);
        check(
            &s,
            ".connected==false and .map_visible==false and .center==false",
        );
        s.connect(true);
        s.report(
            PadReport {
                center: true,
                ..Default::default()
            },
            700,
        );
        s.focus(None);
        assert_eq!(s.deadline(), None);
        s.tick(1400);
        check(&s, ".map_visible==false and .profile==null");
    }

    #[test]
    fn led_follows_native_mode_only_after_center_release() {
        let mut s = session();
        assert_eq!(s.led_mode(), None);
        s.set_native(true);
        assert_eq!(s.led_mode(), Some(1));
        let down = PadReport {
            center: true,
            ..Default::default()
        };
        s.report(down, 10);
        assert_eq!(s.led_mode(), None);
        s.report(PadReport::default(), 100);
        assert_eq!(s.led_mode(), Some(2));
        s.report(down, 200);
        s.tick(700);
        assert_eq!(s.led_mode(), None);
        s.report(PadReport::default(), 800);
        assert_eq!(s.led_mode(), Some(2));
        s.focus(Some("browser".into()));
        assert_eq!(s.led_mode(), None);
        s.focus(Some("krita".into()));
        assert_eq!(s.led_mode(), Some(2));
        s.connect(false);
        assert_eq!(s.led_mode(), None);
    }

    #[test]
    fn special_characters_keep_a_single_json_record() {
        let mut s = session();
        s.focus(Some("雪\n\"\\\t".to_owned()));
        check(&s, r#".class=="雪\n\"\\\t" and .profile==null"#);
    }
}
