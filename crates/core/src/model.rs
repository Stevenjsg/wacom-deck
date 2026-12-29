//! Capacidades por combinación de producto y transporte. Los códigos de control
//! corresponden a las fichas de libwacom. Un modelo reconocido puede ser experimental.
use std::{env, fs};
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Model {
    pub code: &'static str,
    pub usb: &'static [&'static str],
    pub bt: Option<&'static str>,
    pub keys: usize,
    pub dials: usize,
    pub modes: usize,
    pub relative: bool,
    pub pen: Option<(u32, u32)>,
    /// Superficie de dibujo en centésimas de milímetro, según el controlador de Linux o el
    /// descriptor HID. Las fichas de libwacom la redondean a pulgadas.
    pub size: (u32, u32),
}
pub const M: Model = Model {
    code: "PTH-660",
    usb: &["0357"],
    bt: Some("0360"),
    keys: 8,
    dials: 1,
    modes: 4,
    relative: false,
    pen: Some((44800, 29600)),
    size: (22400, 14800),
};
pub const MODELS: &[Model] = &[
    M,
    Model {
        code: "PTH-860",
        usb: &["0358"],
        bt: Some("0361"),
        pen: Some((62200, 43200)),
        size: (31100, 21600),
        ..M
    },
    Model {
        code: "PTH-460",
        usb: &["0392", "03dc"],
        keys: 6,
        modes: 1,
        bt: None,
        pen: None,
        size: (15960, 9975),
        ..M
    },
    Model {
        code: "PTK670",
        usb: &["03f7"],
        dials: 2,
        modes: 3,
        relative: true,
        bt: None,
        pen: None,
        size: (26300, 14800),
        ..M
    },
    Model {
        code: "CTL-4100",
        usb: &["0374"],
        keys: 4,
        dials: 0,
        modes: 0,
        bt: None,
        pen: None,
        size: (15200, 9500),
        ..M
    },
];
impl Model {
    pub fn find(code: &str) -> Option<Self> {
        MODELS
            .iter()
            .copied()
            .find(|m| m.code.eq_ignore_ascii_case(code))
    }
    pub fn mm(self) -> (f64, f64) {
        (
            f64::from(self.size.0) / 100.0,
            f64::from(self.size.1) / 100.0,
        )
    }
    pub fn json(self) -> String {
        format!(
            r#"{{"code":"{}","keys":{},"dials":{},"modes":{},"relative":{},"bluetooth":{},"size":[{},{}]}}"#,
            self.code,
            self.keys,
            self.dials,
            self.modes,
            self.relative,
            self.bt.is_some(),
            self.mm().0,
            self.mm().1
        )
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Device {
    pub model: Model,
    pub bluetooth: bool,
}
impl Default for Device {
    fn default() -> Self {
        Self {
            model: M,
            bluetooth: false,
        }
    }
}
impl Device {
    pub fn identify(bus: &str, product: &str) -> Option<Self> {
        let model = *MODELS.iter().find(|m| match bus {
            "0003" => m.usb.iter().any(|id| product.eq_ignore_ascii_case(id)),
            "0005" => m.bt.is_some_and(|id| product.eq_ignore_ascii_case(id)),
            _ => false,
        })?;
        Some(Self {
            model,
            bluetooth: bus == "0005",
        })
    }
    pub fn bus(self) -> &'static str {
        if self.bluetooth { "bluetooth" } else { "usb" }
    }
    pub fn raw(self) -> bool {
        self.model.pen.is_some()
    }
    pub fn verified(self) -> bool {
        self == Self::default()
    }
    pub fn allowed(self) -> bool {
        self.verified()
            || crate::profile_dir().is_ok_and(|dir| {
                dir.with_file_name(format!("enable-{}-{}", self.model.code, self.bus()))
                    .is_file()
            })
    }
    pub fn selected(self) -> bool {
        env::var("WACOM_DECK_TRANSPORT").map_or(true, |bus| self.bus() == bus)
            && env::var("WACOM_DECK_MODEL")
                .map_or(true, |code| self.model.code.eq_ignore_ascii_case(&code))
    }
}
pub fn detected() -> Option<Model> {
    if let Ok(code) = env::var("WACOM_DECK_MODEL") {
        return Model::find(&code);
    }
    let inventory = fs::read_to_string("/proc/bus/input/devices").ok()?;
    crate::pads(&inventory)
        .filter(|p| p.device.selected())
        .min_by_key(|p| (!p.device.verified(), p.device.bluetooth, !p.device.raw()))
        .map(|p| p.device.model)
}
/// Usar la ficha instalada solo para metadatos. El lector requiere un ID admitido.
pub fn description(model: Model) -> Option<String> {
    let entries = fs::read_dir("/usr/share/libwacom").ok()?;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().is_none_or(|s| s != "tablet") {
            continue;
        }
        let Ok(text) = fs::read_to_string(path) else {
            continue;
        };
        if text
            .lines()
            .any(|l| l.strip_prefix("ModelName=") == Some(model.code))
            && text
                .lines()
                .filter_map(|line| line.strip_prefix("DeviceMatch="))
                .flat_map(|line| line.split(';'))
                .any(|id| {
                    id.strip_prefix("usb|056a|")
                        .is_some_and(|id| model.usb.contains(&id))
                })
        {
            return text
                .lines()
                .find_map(|l| l.strip_prefix("Name=").map(str::to_owned));
        }
    }
    None
}
pub fn catalog() -> String {
    format!(
        r#"{{"selected":"{}","models":[{}]}}"#,
        detected().unwrap_or(M).code,
        MODELS
            .iter()
            .map(|m| m.json())
            .collect::<Vec<_>>()
            .join(",")
    )
}
