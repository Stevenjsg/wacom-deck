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
}

impl State {
    pub fn new(profiles: Profiles) -> Self {
        Self {
            engine: Engine::new(profiles),
            native: false,
            class: None,
            focus_id: 0,
            pad: None,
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
        self.pad = Some(PadReport::default());
        self.engine.select(device)
    }

    pub fn connect(&mut self, connected: bool) -> Vec<Action> {
        let releases = self.engine.reset();
        self.pad = connected.then(PadReport::default);
        releases
    }

    pub fn report(&mut self, report: PadReport, ms: u64) -> Vec<Action> {
        let Some(last) = self.pad else {
            return Vec::new();
        };
        self.pad = Some(report);
        report.apply(last, &mut self.engine, ms)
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
        self.engine.deadline()
    }

    pub fn tick(&mut self, ms: u64) {
        self.engine.tick(ms);
    }

    pub fn snapshot(&self) -> String {
        let mut out = format!(
            r#"{{"version":1,"read_only":{},"focus_id":{}"#,
            !self.native, self.focus_id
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
            && pad.pressed != 0;
        write!(
            out,
            r#","connected":{},"hyprland":{},"class":{},"map_visible":{},"center":{},"position":{}"#,
            self.pad.is_some(),
            self.class.is_some(),
            class,
            self.engine.map_visible() || pressed_map,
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
                if i != 0 {
                    out.push(',');
                }
                write!(
                    out,
                    r#"{{"number":{},"name":{},"keys":[{}],"touched":{},"pressed":{}}}"#,
                    i + 1,
                    quoted(&b.name),
                    b.keys
                        .iter()
                        .map(|s| quoted(s))
                        .collect::<Vec<_>>()
                        .join(","),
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
        check(&s, ".center and .map_visible and .mode==1");
        data[281] = 0;
        s.report(PadReport::bluetooth(&data).unwrap(), deadline + 1);
        check(&s, "(.map_visible | not) and .mode==1");
        s.focus(Some("sin-perfil".into()));
        data[282] = 2;
        s.report(PadReport::bluetooth(&data).unwrap(), deadline + 2);
        check(&s, "(.map_visible | not) and .profile==null");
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
