use std::{
    fs,
    path::{Path, PathBuf},
    sync::atomic::{AtomicUsize, Ordering},
};
use wacom_deck_core::{
    engine::{Action::*, Engine},
    lang::{Language, tr},
    profiles::Profiles,
};

const KRITA: &str = include_str!("../../../Docs/krita.toml");

struct Folder(PathBuf);
impl Folder {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "wacom-deck-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
    fn write(&self, file: &str, data: &str) {
        fs::write(self.0.join(file), data).unwrap();
    }
}
impl Drop for Folder {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn engine() -> Engine {
    let profiles = Profiles::load(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../Docs/krita.toml")
            .as_path(),
    )
    .unwrap();
    let mut e = Engine::new(profiles);
    e.focus("org.KDE.Krita");
    e
}

#[test]
fn profiles_share_aliases_but_remember_modes_separately() {
    let dir = Folder::new();
    dir.write("a.toml", KRITA);
    dir.write(
        "b.toml",
        &KRITA.replace("Krita", "Otro").replace("krita", "otro"),
    );
    dir.write("ignored.txt", "invalido");
    let profiles = Profiles::load(&dir.0).unwrap();
    assert_eq!(profiles.iter().count(), 2);
    assert!(profiles.find("krita-editor").is_none());
    let mut e = Engine::new(profiles);
    e.focus("KRITA");
    e.center_down(0);
    assert_eq!(e.center_up(50), [ModeChanged(2)]);
    e.focus("Otro");
    assert_eq!(e.mode().unwrap().0, 1);
    e.focus("org.kde.krita");
    assert_eq!(e.mode().unwrap().1.name, "Zoom");
}

#[test]
fn rejects_broken_profiles_with_context() {
    let dir = Folder::new();
    assert!(Profiles::load(&dir.0).is_err());
    for (from, to, reason) in [
        ("[buttons.1]", "[buttons.9]", "buttons"),
        ("KEY_Z", "KEY_FAKE", "buttons.1"),
        ("KEY_Z", "KEY_LEFTCTRL", "KEY_LEFTCTRL"),
        ("step = 3", "step = 0", "step"),
        ("[ring]", "[ring]\nhold_ms = -1", "hold_ms"),
        ("BTN_8", "BTN_0", "ring.button"),
        ("KEY_PAGEUP", "BTN_2", "clockwise"),
        ("org.kde.krita", "KRITA", "krita"),
        ("Tamaño de pincel", "  ", "name"),
        ("step = 3", "steps = 3", "step"),
        ("[profile]", "[profile", ""),
    ] {
        dir.write("a.toml", &KRITA.replace(from, to));
        let error = Profiles::load(&dir.0).unwrap_err();
        assert!(
            error.contains("a.toml") && error.contains(reason),
            "{from}: {error}"
        );
    }
    dir.write("a.toml", KRITA.rsplit_once("[[ring.modes]]").unwrap().0);
    assert!(
        Profiles::load(&dir.0)
            .unwrap_err()
            .contains(tr("cuatro", "four"))
    );
}

#[test]
fn reload_is_atomic_and_releases_old_shortcuts_on_success() {
    let dir = Folder::new();
    let mut e = engine();
    e.button(1, true);
    dir.write("a.toml", KRITA);
    dir.write("b.toml", &KRITA.replace("Krita", "Otro"));
    assert!(
        e.reload(&dir.0)
            .unwrap_err()
            .contains(tr("clase duplicada", "duplicate class"))
    );
    assert_eq!(e.profile().unwrap().name, "Krita");
    dir.write("b.toml", &KRITA.replace("krita", "otro"));
    assert!(
        e.reload(&dir.0)
            .unwrap_err()
            .contains(tr("perfil duplicado", "duplicate profile"))
    );
    fs::remove_file(dir.0.join("b.toml")).unwrap();
    dir.write("a.toml", &KRITA.replace("KEY_Z", "KEY_X"));
    assert_eq!(
        e.reload(&dir.0).unwrap(),
        [Release("KEY_Z".into()), Release("KEY_LEFTCTRL".into())]
    );
    assert_eq!(
        e.button(1, true),
        [Press("KEY_LEFTCTRL".into()), Press("KEY_X".into())]
    );
}

#[test]
fn ring_wraps_in_both_directions() {
    let mut e = engine();
    for pos in [70, 71, 0] {
        assert!(e.ring(pos).is_empty());
    }
    assert_eq!(
        e.ring(1),
        [
            Press("KEY_RIGHTBRACE".into()),
            Release("KEY_RIGHTBRACE".into())
        ]
    );
    for pos in [0, 71] {
        assert!(e.ring(pos).is_empty());
    }
    assert_eq!(
        e.ring(70),
        [
            Press("KEY_LEFTBRACE".into()),
            Release("KEY_LEFTBRACE".into())
        ]
    );
}

#[test]
fn ring_discards_jumps_and_partial_turns_on_lift() {
    let mut e = engine();
    for pos in [0, 30, 32] {
        assert!(e.ring(pos).is_empty());
    }
    e.lift();
    assert!(e.ring(33).is_empty());
    assert!(e.ring(34).is_empty());
    assert_eq!(e.ring(39).len(), 4);
}

#[test]
fn center_cycles_and_resets_partial_turn() {
    let mut e = engine();
    e.ring(0);
    e.ring(2);
    for mode in [2, 3, 4, 1] {
        e.center_down(100);
        assert!(e.tick(599).is_empty());
        assert_eq!(e.center_up(599), [ModeChanged(mode)]);
    }
    assert!(e.ring(3).is_empty());
}

#[test]
fn long_press_opens_once_and_never_switches() {
    let mut e = engine();
    e.center_down(50);
    e.center_down(100);
    assert_eq!(e.tick(550), [ShowMap]);
    assert!(e.tick(580).is_empty());
    assert_eq!(e.center_up(650), [HideMap]);
    e.center_down(700);
    assert!(e.center_up(1300).is_empty());
    assert_eq!(e.mode().unwrap().0, 1);
}

#[test]
fn ctrl_survives_nested_shortcut_until_reset() {
    let mut e = engine();
    assert_eq!(e.button(6, true), [Press("KEY_LEFTCTRL".into())]);
    assert!(e.button(6, true).is_empty());
    assert_eq!(e.button(1, true), [Press("KEY_Z".into())]);
    assert_eq!(e.button(1, false), [Release("KEY_Z".into())]);
    assert_eq!(e.reset(), [Release("KEY_LEFTCTRL".into())]);
    assert!(e.button(6, false).is_empty());
}

#[test]
fn focus_loss_cancels_map_and_keys() {
    let mut e = engine();
    e.center_down(0);
    e.tick(600);
    e.button(5, true);
    assert_eq!(e.focus("other"), [Release("KEY_LEFTSHIFT".into()), HideMap]);
    assert!(e.button(1, true).is_empty());
    assert!(e.ring(0).is_empty());
    assert!(e.ring(6).is_empty());
    assert!(e.mode().is_none());
    e.focus("krita");
    assert!(e.center_up(700).is_empty());
    assert!(e.ring(12).is_empty());
}

use wacom_deck_core::hid::PadReport;

fn packet(pressed: u8, contacts: u8, center: u8, ring: u8) -> PadReport {
    PadReport::decode(&[0x11, pressed, contacts, center, ring, 0, 0, 0, 0]).unwrap()
}

#[test]
fn resting_a_finger_only_shows_the_map() {
    let mut e = engine();
    let idle = PadReport::default();
    for i in 0..8 {
        let touch = packet(0, 1 << i, 0, 0);
        assert!(touch.apply(idle, &mut e, 0).is_empty());
        assert_eq!(e.contacts(), 1 << i);
        assert!(touch.apply(touch, &mut e, 10).is_empty());
        assert_eq!(e.deadline(), Some(1000));
        assert!(e.tick(999).is_empty());
        assert!(!e.map_visible());
        assert_eq!(e.tick(1000), [ShowMap]);
        assert_eq!(e.deadline(), None);
        assert!(e.tick(1001).is_empty());
        assert_eq!(idle.apply(touch, &mut e, 1010), [HideMap]);
    }
    assert_eq!(e.mode().unwrap().0, 1);
}

#[test]
fn pressing_after_touch_sends_one_shortcut() {
    let mut e = engine();
    let touch = packet(0, 4, 0, 0);
    let press = packet(4, 4, 0, 0);
    touch.apply(PadReport::default(), &mut e, 0);
    assert_eq!(press.apply(touch, &mut e, 20), [Press("KEY_E".into())]);
    assert!(press.apply(press, &mut e, 30).is_empty());
    assert_eq!(touch.apply(press, &mut e, 40), [Release("KEY_E".into())]);
    assert!(!e.map_visible());
    assert_eq!(e.deadline(), Some(1000));
    assert_eq!(e.tick(1000), [ShowMap]);
    assert_eq!(e.focus("otra"), [HideMap]);
    assert!(e.set_contacts(4, 1010).is_empty());
    assert_eq!(e.contacts(), 0);
}

#[test]
fn transfer_and_center_hold_keep_one_map() {
    let mut e = engine();
    assert!(e.set_contacts(1, 0).is_empty());
    assert_eq!(e.tick(1000), [ShowMap]);
    assert!(e.set_contacts(3, 1100).is_empty());
    assert!(e.set_contacts(2, 1200).is_empty());
    e.center_down(1300);
    assert!(e.tick(1800).is_empty());
    assert!(e.set_contacts(0, 1810).is_empty());
    assert!(e.map_visible());
    assert_eq!(e.center_up(1900), [HideMap]);
    assert_eq!(e.mode().unwrap().0, 1);
}

#[test]
fn short_touches_cancel_and_overlapping_fingers_have_independent_delays() {
    let mut e = engine();
    e.set_contacts(1, 0);
    assert!(e.set_contacts(0, 999).is_empty());
    assert_eq!(e.deadline(), None);
    assert!(e.tick(1000).is_empty());
    e.set_contacts(1, 1200);
    e.set_contacts(3, 1700);
    assert_eq!(e.deadline(), Some(2200));
    e.set_contacts(2, 2100);
    assert_eq!(e.deadline(), Some(2700));
    assert!(e.tick(2200).is_empty());
    assert_eq!(e.tick(2700), [ShowMap]);
    assert_eq!(e.set_contacts(0, 2800), [HideMap]);
}

#[test]
fn center_and_contact_deadlines_do_not_override_each_other() {
    let mut e = engine();
    e.set_contacts(4, 0);
    e.center_down(100);
    assert_eq!(e.deadline(), Some(600));
    assert_eq!(e.tick(600), [ShowMap]);
    assert_eq!(e.deadline(), Some(1000));
    assert_eq!(e.center_up(700), [HideMap]);
    assert_eq!(e.tick(1000), [ShowMap]);
    assert_eq!(e.mode().unwrap().0, 1);
    assert_eq!(e.reset(), [HideMap]);
    e.set_contacts(1, 1100);
    e.center_down(1200);
    assert_eq!(e.center_up(1300), [ModeChanged(2)]);
    assert_eq!(e.deadline(), Some(2100));
    assert_eq!(e.tick(2100), [ShowMap]);
}

#[test]
fn usb_ring_crosses_zero_in_both_directions_and_resets_on_lift() {
    let mut e = engine();
    let idle = PadReport::default();
    let a = packet(0, 0, 0, 128 + 13);
    let b = packet(0, 0, 0, 128 + 10);
    assert!(a.apply(idle, &mut e, 0).is_empty());
    assert_eq!(
        b.apply(a, &mut e, 10),
        [
            Press("KEY_RIGHTBRACE".into()),
            Release("KEY_RIGHTBRACE".into())
        ]
    );
    assert_eq!(
        a.apply(b, &mut e, 20),
        [
            Press("KEY_LEFTBRACE".into()),
            Release("KEY_LEFTBRACE".into())
        ]
    );
    idle.apply(a, &mut e, 30);
    assert!(b.apply(idle, &mut e, 40).is_empty());
    let center = packet(0, 0, 1, 0);
    assert!(center.apply(b, &mut e, 50).is_empty());
    assert_eq!(idle.apply(center, &mut e, 100), [ModeChanged(2)]);
}

#[test]
fn settings_inherit_and_override_individual_values() {
    use wacom_deck_core::profiles::Settings;
    let dir = Folder::new();
    let path = dir.0.join("profiles");
    fs::create_dir(&path).unwrap();
    dir.write("profiles/krita.toml", KRITA);
    assert_eq!(Profiles::load(&path).unwrap().settings, Settings::default());
    dir.write(
        "settings.toml",
        include_str!("../../../packaging/settings.toml"),
    );
    assert_eq!(Profiles::load(&path).unwrap().settings, Settings::default());
    dir.write("settings.toml", "[expresskeys]\nhold_ms=650\n[ring]\nhold_ms=720\nnotification_ms=880\n[bluetooth]\nhold_ms=990\n[ui]\nlanguage=\"es\"\n[pen]\nenabled=false");
    let global = Settings {
        expresskeys_ms: 650,
        center_ms: 720,
        notification_ms: 880,
        bluetooth_center_ms: 990,
        pen_enabled: false,
        language: Language::Es,
    };
    let all = Profiles::load(&path).unwrap();
    assert_eq!(all.settings, global);
    assert_eq!(all.find("krita").unwrap().settings, global);
    let local = KRITA.replace("[ring]", "[ring]\nhold_ms=300");
    dir.write("profiles/krita.toml", &local);
    let single = Profiles::load(&path.join("krita.toml")).unwrap();
    assert_eq!(
        single.find("krita").unwrap().settings,
        Settings {
            center_ms: 300,
            ..global
        }
    );
    dir.write(
        "profiles/krita.toml",
        &(local.replace("[ring]", "[ring]\nnotification_ms=200")
            + "\n[expresskeys]\nhold_ms=510\n[bluetooth]\nhold_ms=1400\n[pen]\nenabled=true"),
    );
    let all = Profiles::load(&path).unwrap();
    assert_eq!(
        all.find("krita").unwrap().settings,
        Settings {
            expresskeys_ms: 510,
            center_ms: 300,
            notification_ms: 200,
            bluetooth_center_ms: 1400,
            pen_enabled: true,
            language: Language::Es,
        }
    );
}

#[test]
fn language_is_global_and_validated() {
    let dir = Folder::new();
    fs::create_dir(dir.0.join("profiles")).unwrap();
    let path = dir.0.join("profiles");
    dir.write("profiles/krita.toml", KRITA);
    // La plantilla inglesa define los mismos valores que la española.
    dir.write(
        "settings.toml",
        include_str!("../../../packaging/settings.en.toml"),
    );
    assert_eq!(Profiles::load(&path).unwrap().settings, Default::default());
    for text in [
        "[ui]\nlanguage = \"fr\"\n",
        "[ui]\nlanguage = 1\n",
        "[ui]\ntheme = \"es\"\n",
    ] {
        dir.write("settings.toml", text);
        assert!(Profiles::load(&path).unwrap_err().contains("ui"), "{text}");
    }
    dir.write("settings.toml", "[ui]\nlanguage = \"en\"\n");
    assert_eq!(
        Profiles::load(&path).unwrap().settings.language,
        Language::En
    );
    // Un perfil no puede cambiar el idioma de toda la aplicación.
    dir.write(
        "profiles/krita.toml",
        &format!("{KRITA}\n[ui]\nlanguage = \"es\"\n"),
    );
    assert!(Profiles::load(&path).is_err());
}

#[test]
fn english_template_only_changes_names() {
    let english = include_str!("../../../Docs/en/krita.toml");
    let strip = |text: &str| -> Vec<String> {
        text.lines()
            .filter(|l| !l.starts_with("name") && !l.starts_with('#'))
            .map(str::to_owned)
            .collect()
    };
    assert_eq!(strip(KRITA), strip(english));
    let dir = Folder::new();
    dir.write("krita.toml", english);
    let profiles = Profiles::load(&dir.0).unwrap();
    assert_eq!(profiles.find("krita").unwrap().modes[0].name, "Brush size");
}

#[test]
fn invalid_global_settings_preserve_active_gesture_and_shortcuts() {
    let dir = Folder::new();
    dir.write("krita.toml", KRITA);
    let mut e = engine();
    e.button(6, true);
    e.set_contacts(32, 0);
    for broken in [
        "[ring]\nhold_ms=-1",
        "[expresskeys]\nhold_ms=0",
        "[pen]\nenabled=1",
        "[ring]\nnotification_ms=2147483648",
        "[ring]\nunknown=50",
        "[bluetooth]\nhold_ms=0",
        "[bluetooth]\nnotification_ms=50",
        "[expresskey]\nhold_ms=3",
        "wrong[",
    ] {
        dir.write("settings.toml", broken);
        assert!(e.reload(&dir.0).unwrap_err().contains("settings.toml"));
    }
    assert_eq!(e.deadline(), Some(1000));
    assert_eq!(e.button(6, false), [Release("KEY_LEFTCTRL".into())]);
}

#[test]
fn timing_changes_apply_to_new_gestures_without_resetting_mode() {
    let dir = Folder::new();
    dir.write("krita.toml", KRITA);
    let mut e = engine();
    e.center_down(0);
    assert_eq!(e.center_up(50), [ModeChanged(2)]);
    e.button(6, true);
    e.set_contacts(32, 100);
    dir.write(
        "settings.toml",
        "[expresskeys]\nhold_ms=220\n[ring]\nhold_ms=350",
    );
    assert!(e.reload(&dir.0).unwrap().is_empty());
    assert_eq!(e.deadline(), Some(1100));
    assert_eq!(e.mode().unwrap().0, 2);
    assert_eq!(e.button(6, false), [Release("KEY_LEFTCTRL".into())]);
    e.set_contacts(0, 200);
    e.set_contacts(1, 250);
    assert!(e.tick(469).is_empty());
    assert_eq!(e.tick(470), [ShowMap]);
    e.set_contacts(0, 500);
    e.center_down(600);
    assert_eq!(e.tick(950), [ShowMap]);
    assert_eq!(e.center_up(951), [HideMap]);
}

#[test]
fn live_settings_survive_bad_saves_and_replaced_files() {
    use std::{sync::mpsc, time::Duration};
    use wacom_deck_core::{config, state::State};
    let dir = Folder::new();
    let path = dir.0.join("profiles");
    fs::create_dir(&path).unwrap();
    dir.write("profiles/krita.toml", KRITA);
    let initial = config::stamp(&path).unwrap();
    let mut state = State::new(Profiles::load(&path).unwrap());
    state.focus(Some("krita".into()));
    state.connect(true);
    let (tx, rx) = mpsc::channel();
    config::watch(path, initial, move |cfg| tx.send(cfg).is_ok());
    let timeout = Duration::from_secs(4);
    dir.write("next", "[ring]\nnotification_ms=777\n[pen]\nenabled=false");
    fs::rename(dir.0.join("next"), dir.0.join("settings.toml")).unwrap();
    state.replace(rx.recv_timeout(timeout).unwrap());
    assert!(state.snapshot().contains(r#""notification_ms":777"#));
    assert!(state.snapshot().contains(r#""pen":{"enabled":false}"#));
    dir.write("settings.toml", "[ring]\nnotification_ms=-1");
    assert!(matches!(
        rx.recv_timeout(Duration::from_millis(900)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));
    dir.write("settings.toml", "[ring]\nnotification_ms=950");
    state.replace(rx.recv_timeout(timeout).unwrap());
    assert!(state.snapshot().contains(r#""notification_ms":950"#));
    dir.write(
        "profiles/krita.toml",
        &KRITA.replace("[ring]", "[ring]\nnotification_ms=420"),
    );
    state.replace(rx.recv_timeout(timeout).unwrap());
    assert!(state.snapshot().contains(r#""notification_ms":420"#));
    state.focus(Some("other".into()));
    assert!(state.snapshot().contains(r#""notification_ms":950"#));
}

#[test]
fn independent_dials_and_device_slots() {
    use wacom_deck_core::model::Device;
    let dir = Folder::new();
    dir.write(
        "a.toml",
        &format!("{KRITA}\n[devices.PTK670]\ndial2 = [4,2,1]\nkeys=[3,1]\n"),
    );
    let mut e = Engine::new(Profiles::load(&dir.0).unwrap());
    e.focus("krita");
    let device = Device::identify("0003", "03f7").unwrap();
    e.select(device);
    assert_eq!(e.button(1, true), [Press("KEY_E".into())]);
    assert_eq!(e.button(1, false), [Release("KEY_E".into())]);
    e.dial_down(0, 0);
    assert_eq!(e.dial_up(0, 100), [ModeChanged(2)]);
    assert_eq!(e.mode_at(1).unwrap().1.name, "Capas");
    assert_eq!(
        e.turn(1, 1),
        [Press("KEY_PAGEUP".into()), Release("KEY_PAGEUP".into())]
    );
    assert_eq!(e.mode_at(0).unwrap().0, 2);
    e.select(Device::default());
    assert_eq!(e.mode().unwrap().0, 1);
    e.select(device);
    assert_eq!(e.mode().unwrap().0, 2);
}
#[test]
fn compact_profile_without_ring_releases_on_disconnect() {
    use wacom_deck_core::model::Device;
    let dir = Folder::new();
    dir.write(
        "a.toml",
        &format!("format=2\n{}", KRITA.split("[buttons.5]").next().unwrap()),
    );
    let mut e = Engine::new(Profiles::load(&dir.0).unwrap());
    e.focus("krita");
    e.select(Device::identify("0003", "0374").unwrap());
    assert_eq!(e.key_count(), 4);
    assert_eq!(e.total(), 0);
    assert!(e.mode().is_none());
    assert!(e.button(5, true).is_empty());
    assert_eq!(e.button(3, true), [Press("KEY_E".into())]);
    assert_eq!(e.reset(), [Release("KEY_E".into())]);
}

#[test]
fn late_bluetooth_center_release_still_changes_mode() {
    use wacom_deck_core::model::Device;
    let dir = Folder::new();
    dir.write("krita.toml", KRITA);
    dir.write("settings.toml", "[bluetooth]\nhold_ms = 1300\n");
    let mut e = Engine::new(Profiles::load(&dir.0).unwrap());
    e.focus("krita");
    e.select(Device::identify("0005", "0360").unwrap());
    // Duraciones medidas en la PTH-660 con pulsaciones breves (INC-022).
    for (i, held) in [105, 1080, 1103].into_iter().enumerate() {
        let now = i as u64 * 5000;
        e.center_down(now);
        assert!(e.tick(now + held).is_empty());
        assert_eq!(e.center_up(now + held), [ModeChanged(i + 2)]);
    }
    e.center_down(20000);
    assert!(e.tick(21299).is_empty());
    assert!(e.tick(21300).is_empty(), "por Bluetooth no abre el mapa");
    assert_eq!(e.deadline(), None);
    assert!(e.center_up(21400).is_empty());
    assert_eq!(e.mode().unwrap().0, 4);
    // Por USB se mantiene la espera del anillo.
    e.select(Device::default());
    e.center_down(30000);
    assert_eq!(e.tick(30500), [ShowMap]);
}

#[test]
fn bluetooth_contacts_follow_profile_delay_without_typing() {
    use wacom_deck_core::{hid::PadReport, model::Device};
    let dir = Folder::new();
    dir.write("krita.toml", KRITA);
    dir.write("settings.toml", "[expresskeys]\nhold_ms = 700\n");
    let mut engine = Engine::new(Profiles::load(&dir.0).unwrap());
    engine.select(Device::identify("0005", "0360").unwrap());
    engine.focus("krita");
    let mut previous = PadReport::default();
    let mut touch = |engine: &mut Engine, now, mask| {
        let mut data = [0; 361];
        data[0] = 0x80;
        data[283] = mask;
        let next = PadReport::bluetooth(&data).unwrap();
        let actions = next.apply(previous, engine, now);
        previous = next;
        actions
    };
    // La captura real incluye contactos de 900 y 500 ms separados por reposo.
    assert!(touch(&mut engine, 1900, 0x04).is_empty());
    assert_eq!(engine.contacts(), 4);
    assert_eq!(engine.deadline(), Some(2600));
    assert!(touch(&mut engine, 2500, 0x04).is_empty());
    assert!(engine.tick(2599).is_empty());
    assert_eq!(engine.tick(2600), [ShowMap]);
    assert_eq!(touch(&mut engine, 2800, 0), [HideMap]);
    assert!(touch(&mut engine, 4600, 1).is_empty());
    assert!(touch(&mut engine, 5100, 0).is_empty());
    assert!(engine.tick(5300).is_empty());
    assert!(!engine.map_visible());
}

/// Mensaje completo de un perfil inválido, sin la ruta del archivo.
fn rejection(text: &str) -> String {
    let dir = Folder::new();
    dir.write("a.toml", text);
    let error = match Profiles::load(&dir.0) {
        Ok(_) => panic!("se aceptó:\n{text}"),
        Err(e) => e,
    };
    error
        .split_once("a.toml: ")
        .unwrap_or_else(|| panic!("falta el archivo: {error}"))
        .1
        .to_owned()
}

/// Perfil mínimo del formato 2, al que cada caso añade sus secciones.
const COMPACT: &str = "format = 2\n[profile]\nname = \"A\"\napplications = [\"a\"]\n[buttons.1]\nname = \"B\"\nkeys = [\"KEY_B\"]\n";

#[test]
fn unknown_fields_are_rejected_in_every_section() {
    let extra = tr("campos desconocidos extra", "unknown fields extra");
    for (section, path) in [
        ("[profile]", "profile"),
        ("[buttons.3]", "buttons.3"),
        ("[ring]", "ring"),
        ("[[ring.modes]]", "ring.modes[0]"),
    ] {
        let text = KRITA.replacen(section, &format!("{section}\nextra = 1"), 1);
        assert_eq!(rejection(&text), format!("{path}: {extra}"));
    }
    for path in ["expresskeys", "bluetooth", "pen"] {
        let text = format!("{COMPACT}[{path}]\nextra = 1\n");
        assert_eq!(rejection(&text), format!("{path}: {extra}"));
    }
    assert_eq!(
        rejection(&format!("extra = 1\n{KRITA}")),
        format!("TOML: {extra}")
    );
    let text = format!("{COMPACT}[devices.PTK670]\nextra = [1]\n");
    assert_eq!(rejection(&text), format!("PTK670: {extra}"));
    let menu = KRITA.to_owned() + include_str!("menu.toml");
    for (section, path) in [("[menu]", "menu"), ("[menu.items.2]", "menu.items.2")] {
        let text = menu.replacen(section, &format!("{section}\nextra = 1"), 1);
        assert_eq!(rejection(&text), format!("{path}: {extra}"));
    }
}

#[test]
fn wrong_types_name_the_field() {
    let table = |path: &str| format!("{path} {}", tr("debe ser una tabla", "must be a table"));
    let list = |path: &str| format!("{path} {}", tr("debe ser una lista", "must be a list"));
    let kind = |path: &str| format!("{path}: {}", tr("tipo incorrecto", "wrong type"));
    for (from, to, message) in [
        (
            "applications = [\"a\"]",
            "applications = \"a\"",
            list("profile.applications"),
        ),
        ("name = \"A\"", "name = 3", kind("profile.name")),
        ("[\"KEY_B\"]", "[3]", kind("buttons.1.keys")),
        ("[\"KEY_B\"]", "\"KEY_B\"", list("buttons.1.keys")),
        ("format = 2", "format = 2\npen = 3", table("pen")),
        ("format = 2", "format = 2\nring = 3", table("ring")),
        (
            "format = 2",
            "format = 2\nring.modes = 3",
            list("ring.modes"),
        ),
        (
            "format = 2",
            "format = 2\nring.modes = [3]",
            table("ring.modes[0]"),
        ),
        (
            "format = 2",
            "format = 2\nring.hold_ms = true",
            kind("ring.hold_ms"),
        ),
        (
            "format = 2",
            "format = 2\npen.enabled = 1",
            kind("pen.enabled"),
        ),
        ("format = 2", "format = 2\ndevices = 3", table("devices")),
        (
            "format = 2",
            "format = 2\ndevices.PTK670.keys = 1",
            list("keys"),
        ),
        ("format = 2", "format = 2\nmenu = 3", table("menu")),
    ] {
        assert_eq!(rejection(&COMPACT.replace(from, to)), message, "{to}");
    }
    let format = tr("format debe ser 2", "format must be 2");
    for value in ["1", "3", "2.0", "true", "\"2\""] {
        let text = COMPACT.replace("format = 2", &format!("format = {value}"));
        assert_eq!(rejection(&text), format);
    }
    // Sin formato el perfil es clásico y el error no debe ser una traza de Python.
    let classic = COMPACT.replace("format = 2\n", "");
    let head = classic.split("[buttons.1]").next().unwrap();
    assert_eq!(rejection(&format!("buttons = 3\n{head}")), table("buttons"));
    assert_eq!(rejection(&format!("ring = 3\n{classic}")), table("ring"));
    assert_eq!(
        rejection(&format!("ring.modes = 3\n{classic}")),
        list("ring.modes")
    );
    let control = COMPACT.replace("\"A\"", "\"A\\n3\"");
    assert_eq!(
        rejection(&control),
        tr(
            "profile.name: texto vacío o con caracteres de control",
            "profile.name: empty text or control characters"
        )
    );
}

#[test]
fn missing_fields_and_numbering_gaps_are_reported() {
    let missing = tr("faltan", "missing");
    let text = COMPACT.replace("keys = [\"KEY_B\"]\n", "");
    assert_eq!(rejection(&text), format!("buttons.1: {missing} keys"));
    let text = COMPACT.replace("[buttons.1]", "[buttons.2]");
    assert_eq!(rejection(&text), format!("buttons: {missing} 1"));
    let text = KRITA.replace("[buttons.4]", "[buttons.9]");
    assert_eq!(rejection(&text), format!("buttons: {missing} 4"));
}

#[test]
fn limits_accept_the_last_valid_value() {
    let load = |text: &str| {
        let dir = Folder::new();
        dir.write("a.toml", text);
        Profiles::load(&dir.0).map(|_| ())
    };
    let modes = |count| {
        let mode = "[[ring.modes]]\nname = \"M\"\nstep = 72\nclockwise = \"KEY_A\"\ncounterclockwise = \"KEY_B\"\n";
        COMPACT.to_owned() + &mode.repeat(count)
    };
    assert_eq!(load(&modes(16)), Ok(()));
    assert_eq!(
        rejection(&modes(17)),
        tr("Máximo de 16 modos", "At most 16 modes")
    );
    let step = rejection(&modes(1).replace("72", "73"));
    assert!(step.starts_with("ring.modes[0].step"), "{step}");

    let menu = |count| {
        let items: String = (1..=count)
            .map(|n| format!("[menu.items.{n}]\nname = \"M\"\nkeys = [\"KEY_M\"]\n"))
            .collect();
        format!("{COMPACT}[menu]\nbutton = 1\n{items}")
    };
    let limit = tr(
        "menu.items admite de 2 a 8 sectores",
        "menu.items accepts 2 to 8 sectors",
    );
    assert_eq!((load(&menu(2)), load(&menu(8))), (Ok(()), Ok(())));
    assert_eq!(
        (rejection(&menu(1)), rejection(&menu(9))),
        (limit.into(), limit.into())
    );

    // Una asignación solo puede señalar botones que existan en el perfil.
    let layout = |index| format!("{COMPACT}[devices.CTL-4100]\nkeys = [{index}]\n");
    assert_eq!(load(&layout(1)), Ok(()));
    for index in [0, 2] {
        assert_eq!(
            rejection(&layout(index)),
            tr(
                "Asignación fuera de rango en CTL-4100",
                "Assignment out of range in CTL-4100"
            )
        );
    }
}
