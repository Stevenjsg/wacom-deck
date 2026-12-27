//! Máquina de estados sin acceso a los dispositivos. El consumidor decide cómo emitir las acciones.
use crate::profiles::{Mode, Profile, Profiles, Settings};
use std::{collections::BTreeMap, path::Path};

#[derive(Debug, PartialEq, Eq)]
pub enum Action {
    Press(String),
    Release(String),
    ModeChanged(usize),
    ShowMap,
    HideMap,
}

#[derive(Default)]
struct Input {
    held: [bool; 8],
    counts: BTreeMap<String, usize>,
    last: Option<i32>,
    delta: i32,
    center_deadline: Option<u64>,
    center_held: bool,
    contacts: u8,
    contact_deadlines: [Option<u64>; 8],
    contact_map: bool,
}

impl Input {
    fn press(&mut self, key: &str, actions: &mut Vec<Action>) {
        let count = self.counts.entry(key.to_owned()).or_default();
        if *count == 0 {
            actions.push(Action::Press(key.to_owned()));
        }
        *count += 1;
    }
    fn release(&mut self, key: &str, actions: &mut Vec<Action>) {
        if let Some(count) = self.counts.get_mut(key) {
            *count -= 1;
            if *count == 0 {
                self.counts.remove(key);
                actions.push(Action::Release(key.to_owned()));
            }
        }
    }
}

pub struct Engine {
    profiles: Profiles,
    class: String,
    modes: BTreeMap<String, usize>,
    input: Input,
}

impl Engine {
    pub fn new(profiles: Profiles) -> Self {
        Self {
            profiles,
            class: String::new(),
            modes: BTreeMap::new(),
            input: Input::default(),
        }
    }
    pub fn profile(&self) -> Option<&Profile> {
        self.profiles.find(&self.class)
    }
    pub fn settings(&self) -> Settings {
        self.profile()
            .map_or(self.profiles.settings, |p| p.settings)
    }
    /// El número público del modo está entre 1 y 4.
    pub fn mode(&self) -> Option<(usize, &Mode)> {
        let p = self.profile()?;
        let i = self.modes.get(&p.name).copied().unwrap_or_default();
        Some((i + 1, &p.modes[i]))
    }
    /// Llamar también al pasar a otra ventana de la misma clase.
    pub fn focus(&mut self, class: &str) -> Vec<Action> {
        let actions = self.reset();
        self.class = class.to_owned();
        actions
    }
    /// Mantiene la configuración y las pulsaciones intactas si un archivo falla.
    pub fn reload(&mut self, path: &Path) -> Result<Vec<Action>, String> {
        Ok(self.replace(Profiles::load(path)?))
    }

    pub fn replace(&mut self, profiles: Profiles) -> Vec<Action> {
        // Si solo cambian los tiempos, los gestos en curso mantienen sus plazos.
        let same_mapping = match (self.profile(), profiles.find(&self.class)) {
            (Some(a), Some(b)) => a.name == b.name && a.buttons == b.buttons && a.modes == b.modes,
            (None, None) => true,
            _ => false,
        };
        let actions = if same_mapping {
            Vec::new()
        } else {
            self.reset()
        };
        self.modes
            .retain(|name, _| profiles.iter().any(|p| &p.name == name));
        self.profiles = profiles;
        actions
    }
    pub fn reset(&mut self) -> Vec<Action> {
        let mut actions = Vec::new();
        for n in 1..=8 {
            actions.extend(self.button(n, false));
        }
        if self.map_visible() {
            actions.push(Action::HideMap);
        }
        self.input = Input::default();
        actions
    }
    /// Número físico del botón de arriba abajo (1 a 8).
    pub fn button(&mut self, n: usize, down: bool) -> Vec<Action> {
        let mut actions = Vec::new();
        let Some(profile) = self.profiles.find(&self.class) else {
            return actions;
        };
        if !(1..=8).contains(&n) || self.input.held[n - 1] == down {
            return actions;
        }
        self.input.held[n - 1] = down;
        let keys = &profile.buttons[n - 1].keys;
        if down {
            for key in keys {
                self.input.press(key, &mut actions);
            }
        } else {
            for key in keys.iter().rev() {
                self.input.release(key, &mut actions);
            }
        }
        actions
    }
    pub fn lift(&mut self) {
        self.input.last = None;
        self.input.delta = 0;
    }
    pub fn ring(&mut self, position: u8) -> Vec<Action> {
        let mut actions = Vec::new();
        if position >= 72 {
            self.lift();
            return actions;
        }
        let Some(p) = self.profiles.find(&self.class) else {
            return actions;
        };
        let mode = &p.modes[self.modes.get(&p.name).copied().unwrap_or_default()];
        let position = i32::from(position);
        let Some(last) = self.input.last.replace(position) else {
            return actions;
        };
        let delta = (position - last + 36).rem_euclid(72) - 36;
        if delta.abs() > 12 {
            self.input.delta = 0;
            return actions;
        }
        self.input.delta += delta;
        while self.input.delta.abs() >= mode.step {
            let key = if self.input.delta > 0 {
                &mode.clockwise
            } else {
                &mode.counterclockwise
            };
            self.input.delta -= mode.step * self.input.delta.signum();
            self.input.press(key, &mut actions);
            self.input.release(key, &mut actions);
        }
        actions
    }
    pub fn map_visible(&self) -> bool {
        self.input.center_held || self.input.contact_map
    }

    /// Máscara capacitiva completa. El bit 0 corresponde al botón superior.
    pub fn contacts(&self) -> u8 {
        self.input.contacts
    }

    pub fn set_contacts(&mut self, mask: u8, now: u64) -> Vec<Action> {
        if mask == self.input.contacts || self.profile().is_none() {
            return vec![];
        }
        let before = self.map_visible();
        self.input.contacts = mask;
        // Cada dedo tiene su propio plazo. Una vez abierto, el mapa sigue
        // visible al pasar de una tecla a otra sin levantar todos los dedos.
        if self.input.contact_map {
            self.input.contact_map = mask != 0;
        } else {
            let due = now.saturating_add(self.settings().expresskeys_ms);
            for (i, end) in self.input.contact_deadlines.iter_mut().enumerate() {
                if mask & (1 << i) == 0 {
                    *end = None;
                } else {
                    end.get_or_insert(due);
                }
            }
        }
        if before && !self.map_visible() {
            return vec![Action::HideMap];
        }
        vec![]
    }

    /// El reloj es monotónico y está expresado en milisegundos.
    pub fn center_down(&mut self, now: u64) {
        if let Some(p) = self.profile() {
            let end = now.saturating_add(p.settings.center_ms);
            self.input.center_deadline.get_or_insert(end);
        }
    }

    /// Próximo vencimiento aunque el pad deje de emitir informes.
    pub fn deadline(&self) -> Option<u64> {
        self.input
            .contact_deadlines
            .iter()
            .copied()
            .flatten()
            .chain(
                self.input
                    .center_deadline
                    .filter(|_| !self.input.center_held),
            )
            .min()
    }

    pub fn tick(&mut self, now: u64) -> Vec<Action> {
        let before = self.map_visible();
        if self.input.center_deadline.is_some_and(|end| now >= end) {
            self.input.center_held = true;
        }
        if self
            .input
            .contact_deadlines
            .iter()
            .flatten()
            .any(|&end| now >= end)
        {
            self.input.contact_map = true;
            self.input.contact_deadlines.fill(None);
        }
        if !before && self.map_visible() {
            return vec![Action::ShowMap];
        }
        vec![]
    }

    pub fn center_up(&mut self, now: u64) -> Vec<Action> {
        let Some(end) = self.input.center_deadline.take() else {
            return vec![];
        };
        if std::mem::take(&mut self.input.center_held) {
            return if self.input.contact_map {
                vec![]
            } else {
                vec![Action::HideMap]
            };
        }
        // Una liberación tardía sin tick no se debe confundir con una pulsación corta.
        if now >= end {
            return vec![];
        }
        let Some(p) = self.profiles.find(&self.class) else {
            return vec![];
        };
        let i = self.modes.entry(p.name.clone()).or_default();
        *i = (*i + 1) % p.modes.len();
        let number = *i + 1;
        self.lift();
        vec![Action::ModeChanged(number)]
    }
}
