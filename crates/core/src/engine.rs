//! Máquina de estados sin acceso a los dispositivos. El consumidor decide cómo emitir las acciones.
use crate::{
    model::{Device, Model},
    profiles::{Button, Menu, Mode, Profile, Profiles, Settings},
};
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
    held: Vec<bool>,
    counts: BTreeMap<String, usize>,
    last: Option<i32>,
    delta: i32,
    center_deadline: [Option<u64>; 2],
    center_held: [bool; 2],
    contacts: u8,
    contact_deadlines: Vec<Option<u64>>,
    contact_map: bool,
    /// Menú abierto y sector elegido, si lo hay.
    menu: Option<Option<usize>>,
}

impl Input {
    fn new(model: Model) -> Self {
        Self {
            held: vec![false; model.keys],
            contact_deadlines: vec![None; model.keys],
            ..Self::default()
        }
    }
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
    modes: BTreeMap<(&'static str, usize), BTreeMap<String, usize>>,
    pub device: Device,
    pub dial: usize,
    input: Input,
}

impl Profile {
    fn slot(&self, model: Model, i: usize) -> usize {
        self.layouts
            .get(model.code)
            .and_then(|l| l.keys.get(i))
            .copied()
            .unwrap_or(i)
    }
    fn assignment(&self, model: Model, i: usize) -> Option<&Button> {
        self.buttons.get(self.slot(model, i))
    }
    /// Sin anillo ni diales no se puede elegir. La tecla conserva su atajo.
    fn opens_menu(&self, model: Model, i: usize) -> bool {
        model.dials > 0
            && self
                .menu
                .as_ref()
                .is_some_and(|m| m.button == self.slot(model, i))
    }
}
impl Engine {
    pub fn new(profiles: Profiles) -> Self {
        Self {
            profiles,
            class: String::new(),
            modes: BTreeMap::new(),
            device: Device::default(),
            dial: 0,
            input: Input::new(crate::model::M),
        }
    }
    pub fn profile(&self) -> Option<&Profile> {
        self.profiles.find(&self.class)
    }
    pub fn settings(&self) -> Settings {
        self.profile()
            .map_or(self.profiles.settings, |p| p.settings)
    }
    pub fn select(&mut self, device: Device) -> Vec<Action> {
        let actions = self.reset();
        self.device = device;
        self.dial = 0;
        self.input = Input::new(device.model);
        actions
    }
    pub fn key_count(&self) -> usize {
        self.profile()
            .map_or(0, |p| self.device.model.keys.min(p.buttons.len()))
    }
    pub fn assignment(&self, index: usize) -> Option<&Button> {
        self.profile()?.assignment(self.device.model, index)
    }
    pub fn opens_menu(&self, index: usize) -> bool {
        self.profile()
            .is_some_and(|p| p.opens_menu(self.device.model, index))
    }
    /// Menú abierto con el sector elegido, empezando en 0.
    pub fn menu(&self) -> Option<(&Menu, Option<usize>)> {
        let selected = self.input.menu?;
        Some((self.profile()?.menu.as_ref()?, selected))
    }
    fn menu_len(&self) -> i32 {
        self.menu().map_or(0, |(menu, _)| menu.items.len() as i32)
    }
    pub fn total(&self) -> usize {
        self.profile()
            .map_or(0, |p| self.device.model.modes.min(p.modes.len()))
    }
    pub fn mode(&self) -> Option<(usize, &Mode)> {
        self.mode_at(self.dial)
    }
    pub fn mode_at(&self, dial: usize) -> Option<(usize, &Mode)> {
        let p = self.profile()?;
        let model = self.device.model;
        if dial >= model.dials || self.total() == 0 {
            return None;
        }
        let i = self
            .modes
            .get(&(model.code, dial))
            .and_then(|m| m.get(&p.name))
            .copied()
            .unwrap_or_default()
            % self.total();
        Some((i + 1, self.assigned_mode(dial, i)?))
    }
    pub fn assigned_mode(&self, dial: usize, i: usize) -> Option<&Mode> {
        let p = self.profile()?;
        let model = self.device.model;
        if dial >= model.dials || i >= self.total() {
            return None;
        }
        let slot = p
            .layouts
            .get(model.code)
            .and_then(|l| l.dials[dial].get(i))
            .copied()
            .unwrap_or(i);
        p.modes.get(slot)
    }
    pub fn turn(&mut self, dial: usize, steps: i32) -> Vec<Action> {
        let mut actions = vec![];
        if !self.device.model.relative || steps == 0 || !(-64..=64).contains(&steps) {
            return actions;
        }
        if let Some(selected) = self.input.menu {
            // El primer paso entra por el extremo del sentido de giro.
            let start = selected.map_or(if steps > 0 { -1 } else { 0 }, |i| i as i32);
            let next = (start + steps).rem_euclid(self.menu_len()) as usize;
            self.input.menu = Some(Some(next));
            return actions;
        }
        let Some((_, mode)) = self.mode_at(dial) else {
            return actions;
        };
        let key = if steps > 0 {
            mode.clockwise.clone()
        } else {
            mode.counterclockwise.clone()
        };
        self.dial = dial;
        for _ in 0..steps.unsigned_abs() {
            self.input.press(&key, &mut actions);
            self.input.release(&key, &mut actions);
        }
        actions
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
            (Some(a), Some(b)) => {
                a.name == b.name
                    && a.buttons == b.buttons
                    && a.modes == b.modes
                    && a.layouts == b.layouts
                    && a.menu == b.menu
            }
            (None, None) => true,
            _ => false,
        };
        let actions = if same_mapping {
            Vec::new()
        } else {
            self.reset()
        };
        for modes in self.modes.values_mut() {
            modes.retain(|name, _| profiles.iter().any(|p| &p.name == name));
        }
        self.profiles = profiles;
        actions
    }
    pub fn reset(&mut self) -> Vec<Action> {
        let mut actions = Vec::new();
        // Perder el foco o la tableta cancela el menú sin ejecutar el sector.
        self.input.menu = None;
        for n in 1..=self.device.model.keys {
            actions.extend(self.button(n, false));
        }
        if self.map_visible() {
            actions.push(Action::HideMap);
        }
        self.input = Input::new(self.device.model);
        actions
    }
    /// Número físico del botón de arriba abajo.
    pub fn button(&mut self, n: usize, down: bool) -> Vec<Action> {
        let mut actions = Vec::new();
        let Some(profile) = self.profiles.find(&self.class) else {
            return actions;
        };
        if !(1..=self.key_count()).contains(&n) || self.input.held[n - 1] == down {
            return actions;
        }
        self.input.held[n - 1] = down;
        if profile.opens_menu(self.device.model, n - 1) {
            let items = &profile.menu.as_ref().unwrap().items;
            if down {
                let visible = self.input.center_held.contains(&true) || self.input.contact_map;
                self.input.contact_map = false;
                self.input.contact_deadlines.fill(None);
                self.input.center_deadline = [None; 2];
                self.input.center_held = [false; 2];
                self.input.menu = Some(None);
                if visible {
                    actions.push(Action::HideMap);
                }
            } else if let Some(Some(selected)) = self.input.menu.take() {
                let keys = &items[selected].keys;
                for key in keys {
                    self.input.press(key, &mut actions);
                }
                for key in keys.iter().rev() {
                    self.input.release(key, &mut actions);
                }
            }
            // El contacto con el anillo no debe continuar como un giro.
            self.lift();
            return actions;
        }
        let keys = &profile.assignment(self.device.model, n - 1).unwrap().keys;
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
        if position >= 72 || self.device.model.relative {
            self.lift();
            return actions;
        }
        if self.input.menu.is_some() {
            // La posición 0 queda a la izquierda y la 18 arriba. El primer sector
            // está centrado arriba y los demás siguen el sentido horario.
            let total = self.menu_len();
            let turn = (i32::from(position) + 54) % 72;
            let sector = (turn * total * 2 + 72) / 144 % total;
            self.input.menu = Some(Some(sector as usize));
            return actions;
        }
        let Some((_, mode)) = self.mode_at(0) else {
            return actions;
        };
        let step = mode.step;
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
        if self.input.delta.abs() < step {
            return actions;
        }
        let key = if self.input.delta > 0 {
            self.mode_at(0).unwrap().1.clockwise.clone()
        } else {
            self.mode_at(0).unwrap().1.counterclockwise.clone()
        };
        while self.input.delta.abs() >= step {
            self.input.delta -= step * self.input.delta.signum();
            self.input.press(&key, &mut actions);
            self.input.release(&key, &mut actions);
        }
        actions
    }
    pub fn map_visible(&self) -> bool {
        self.input.center_held.contains(&true) || self.input.contact_map
    }

    /// Máscara capacitiva completa. El bit 0 corresponde al botón superior.
    pub fn contacts(&self) -> u8 {
        self.input.contacts
    }

    pub fn set_contacts(&mut self, mask: u8, now: u64) -> Vec<Action> {
        let mask = mask & ((1u16 << self.key_count()) - 1) as u8;
        if mask == self.input.contacts || self.profile().is_none() {
            return vec![];
        }
        let before = self.map_visible();
        self.input.contacts = mask;
        if self.input.menu.is_some() {
            return vec![];
        }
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
        self.dial_down(0, now)
    }
    pub fn dial_down(&mut self, dial: usize, now: u64) {
        // El centro cancela el menú sin cambiar de modo ni abrir el mapa.
        if self.input.menu.take().is_some() {
            self.lift();
            return;
        }
        if dial < self.device.model.dials && self.profile().is_some() {
            self.dial = dial;
            let end = now.saturating_add(self.settings().center_hold(self.device));
            self.input.center_deadline[dial].get_or_insert(end);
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
                    .iter()
                    .enumerate()
                    .filter_map(|(i, end)| end.filter(|_| !self.input.center_held[i]))
                    .filter(|_| !self.device.bluetooth),
            )
            .min()
    }

    pub fn tick(&mut self, now: u64) -> Vec<Action> {
        let before = self.map_visible();
        for (i, end) in self.input.center_deadline.iter().enumerate() {
            // Por Bluetooth, mantener el centro desconecta la tableta. No se
            // ofrece como forma de consultar el mapa (INC-023).
            if !self.device.bluetooth && end.is_some_and(|end| now >= end) {
                self.input.center_held[i] = true
            }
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
        self.dial_up(0, now)
    }
    pub fn dial_up(&mut self, dial: usize, now: u64) -> Vec<Action> {
        if dial >= self.device.model.dials {
            return vec![];
        }
        let Some(end) = self.input.center_deadline[dial].take() else {
            return vec![];
        };
        self.dial = dial;
        if std::mem::take(&mut self.input.center_held[dial]) {
            return if self.map_visible() {
                vec![]
            } else {
                vec![Action::HideMap]
            };
        }
        let total = self.total();
        if now >= end || total < 2 {
            return vec![];
        }
        let name = self.profile().unwrap().name.clone();
        let i = self
            .modes
            .entry((self.device.model.code, dial))
            .or_default()
            .entry(name)
            .or_default();
        *i = (*i + 1) % total;
        let number = *i + 1;
        self.lift();
        vec![Action::ModeChanged(number)]
    }
}
