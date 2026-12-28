//! Menú radial: abrir con una ExpressKey, elegir con el anillo y soltar.
use std::{fs, path::PathBuf};
use wacom_deck_core::{
    engine::{Action, Action::*, Engine},
    model::Device,
    profiles::Profiles,
};

const KRITA: &str = include_str!("../../../Docs/krita.toml");
const MENU: &str = include_str!("menu.toml");

fn load(name: &str, text: &str) -> Result<Profiles, String> {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("wacom-deck-radial-{name}-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("krita.toml"), text).unwrap();
    let result = Profiles::load(&dir);
    fs::remove_dir_all(&dir).unwrap();
    result
}

fn engine(name: &str) -> Engine {
    let mut e = Engine::new(load(name, &format!("{KRITA}{MENU}")).unwrap());
    e.focus("krita");
    e
}

fn selected(e: &Engine) -> Option<usize> {
    e.menu().expect("menú abierto").1
}

fn tap(keys: &[&str]) -> Vec<Action> {
    let down = keys.iter().map(|k| Press((*k).into()));
    let up = keys.iter().rev().map(|k| Release((*k).into()));
    down.chain(up).collect()
}

#[test]
fn ring_position_selects_and_release_runs_once() {
    let mut e = engine("elegir");
    assert!(e.menu().is_none());
    assert!(e.button(8, true).is_empty());
    assert_eq!(selected(&e), None);
    // Izquierda 0, arriba 18, derecha 36 y abajo 54. Cuatro sectores de 90 grados.
    for (position, sector) in [
        (18, 0),
        (26, 0),
        (27, 1),
        (36, 1),
        (54, 2),
        (0, 3),
        (71, 3),
        (8, 3),
        (9, 0),
        (36, 1),
    ] {
        assert!(e.ring(position).is_empty(), "el anillo no debe escribir");
        assert_eq!(selected(&e), Some(sector), "posición {position}");
    }
    e.lift();
    assert_eq!(selected(&e), Some(1), "levantar el dedo conserva el sector");
    assert_eq!(e.button(8, false), tap(&["KEY_LEFTCTRL", "KEY_S"]));
    assert!(e.menu().is_none());
    assert!(e.button(8, false).is_empty());
    // El primer contacto posterior solo fija la posición de partida.
    assert!(e.ring(30).is_empty());
    assert_eq!(e.ring(33), tap(&["KEY_RIGHTBRACE"]));
    assert_eq!(e.mode().unwrap().0, 1);
}

#[test]
fn closing_without_choice_center_or_focus_runs_nothing() {
    let mut e = engine("cancelar");
    e.button(8, true);
    assert!(e.button(8, false).is_empty());

    e.button(8, true);
    e.ring(18);
    e.center_down(100);
    assert!(e.menu().is_none());
    assert_eq!(e.deadline(), None);
    assert!(e.center_up(150).is_empty());
    assert!(e.button(8, false).is_empty());
    assert_eq!(e.mode().unwrap().0, 1, "cancelar no cambia de modo");

    e.button(8, true);
    e.ring(18);
    assert!(e.focus("krita").is_empty());
    assert!(e.menu().is_none());
    e.button(8, true);
    e.ring(18);
    assert!(e.reset().is_empty());
    assert!(e.button(8, false).is_empty());
}

#[test]
fn menu_replaces_the_map_and_keeps_other_keys() {
    let mut e = engine("mapa");
    e.set_contacts(128, 0);
    assert_eq!(e.tick(1000), [ShowMap]);
    assert_eq!(e.button(8, true), [HideMap]);
    assert!(!e.map_visible());
    e.set_contacts(129, 1100);
    assert_eq!(e.deadline(), None);
    assert_eq!(e.button(6, true), [Press("KEY_LEFTCTRL".into())]);
    e.ring(36);
    // Ctrl ya está pulsado por la tecla 6 y debe seguir así.
    assert_eq!(
        e.button(8, false),
        [Press("KEY_S".into()), Release("KEY_S".into())]
    );
    assert_eq!(e.button(6, false), [Release("KEY_LEFTCTRL".into())]);
}

#[test]
fn dials_step_through_and_pads_without_them_keep_the_shortcut() {
    let mut e = engine("diales");
    e.select(Device::identify("0003", "03f7").unwrap());
    e.button(8, true);
    assert!(e.turn(0, 1).is_empty());
    assert_eq!(selected(&e), Some(0));
    e.turn(1, 2);
    assert_eq!(selected(&e), Some(2));
    e.turn(0, -3);
    assert_eq!(selected(&e), Some(3));
    assert_eq!(e.button(8, false), tap(&["KEY_F13"]));
    e.button(8, true);
    e.turn(0, -1);
    assert_eq!(selected(&e), Some(3));
    e.reset();

    let text = KRITA.to_owned() + &MENU.replace("button = 8", "button = 3");
    let mut e = Engine::new(load("sin-anillo", &text).unwrap());
    e.focus("krita");
    e.select(Device::identify("0003", "0374").unwrap());
    assert!(!e.opens_menu(2));
    assert_eq!(e.button(3, true), [Press("KEY_E".into())]);
    assert!(e.menu().is_none());
}

#[test]
fn layout_moves_the_menu_key_and_reload_closes_it() {
    let text = format!("{KRITA}{MENU}\n[devices.PTH-660]\nkeys = [8, 2, 3, 4, 5, 6, 7, 1]\n");
    let mut e = Engine::new(load("reasignar", &text).unwrap());
    e.focus("krita");
    assert!(e.opens_menu(0) && !e.opens_menu(7));
    e.button(1, true);
    e.ring(18);
    let other = text.replace("\"KEY_M\"", "\"KEY_N\"");
    assert!(e.replace(load("recarga", &other).unwrap()).is_empty());
    assert!(e.menu().is_none());
}

#[test]
fn rejects_invalid_menus_with_context() {
    for (i, (from, to, reason)) in [
        ("button = 8", "button = 9", "menu.button"),
        ("button = 8", "button = 0", "menu.button"),
        ("button = 8", "button = true", "menu.button"),
        ("button = 8", "", "button"),
        ("[menu.items.4]", "[menu.items.5]", "menu.items"),
        ("KEY_M", "KEY_FAKE", "menu.items.3"),
        (
            "\"KEY_LEFTCTRL\", \"KEY_S\"",
            "\"KEY_S\", \"KEY_S\"",
            "menu.items.2",
        ),
        ("keys = [\"KEY_M\"]", "keys = []", "menu.items.3"),
        ("name = \"Espejo\"", "name = \"\"", "menu.items.3"),
        ("button = 8", "button = 8\ncolor = 1", "color"),
    ]
    .into_iter()
    .enumerate()
    {
        assert!(MENU.contains(from));
        let text = KRITA.to_owned() + &MENU.replace(from, to);
        let error = load(&format!("error-{i}"), &text).unwrap_err();
        assert!(error.contains(reason), "{to}: {error}");
    }
    let one = MENU.split("[menu.items.2]").next().unwrap();
    assert!(
        load("uno", &format!("{KRITA}{one}"))
            .unwrap_err()
            .contains("menu.items")
    );
}
