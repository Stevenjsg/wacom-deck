# Phase 9 · Radial menu

[Español](../09-menu-radial.md)

An ExpressKey can open a menu with two to eight actions. Each profile has its own and none is enabled by default.

![Radial menu configuration of a profile](../editor-menu.png)

## Use

1. Hold the menu key. The menu appears on the left side of the active monitor, without taking the focus from the application.
2. Slide a finger along the Touch Ring. The sector follows the finger position: the first is at the top and the others continue clockwise. On models with dials, each step advances one sector.
3. Release the key. The shortcut of the chosen sector runs once. You can lift the finger from the ring earlier without losing the choice.

To cancel, press the ring center or release the key before choosing. Changing applications, losing the connection or reloading the profile also cancels. While the menu is open, the ring does not send its shortcuts and the center does not switch modes.

With the output in observation mode the menu is shown, but no keys are sent.

## Configuration

In `wacom-deck edit`, open **Radial menu**, choose the key and the number of sectors and type the name and the shortcut of each one. A new menu starts with a copy of your first four actions. **No menu** removes it and the key recovers its previous shortcut.

In the profile file it uses these sections:

```toml
[menu]
button = 8

[menu.items.1]
name = "Save"
keys = ["KEY_LEFTCTRL", "KEY_S"]

[menu.items.2]
name = "Mirror"
keys = ["KEY_M"]
```

`button` is the number of the action in `[buttons]`. If a model has its keys reassigned in `[devices]`, the menu follows the action. Sectors are numbered without gaps.

The CTL-4100 has no ring or dials. On that model the menu is ignored and the key keeps its shortcut.

Versions up to 1.0.0-rc.2 reject a profile with `[menu]`. Remove the menu before going back to one of them.

## Checks

```bash
wacom-deck preview --menu
wacom-deck simulate krita ~/.config/wacom-deck/profiles +8 18 42 -8
```

The preview goes through the sectors of the installed profile without a tablet or keys. The simulation opens the menu with key 8, passes through the top position and position 42 and releases.

There are engine tests in `crates/core/tests/menu.rs`, panel tests in `tests/qml/tst_radial.qml` and saving tests in `tests/editor.sh`. On December 28, 2026 the user confirmed that it works in Krita with the PTH-660 over Bluetooth. It still has to be tested over USB.
