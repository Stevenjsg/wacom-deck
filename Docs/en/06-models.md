# Support for several tablets

[Español](../06-modelos.md)

## Phase 6 · 2026-12-27

The service selects one pad at a time. When it is disconnected, it releases the keys and searches again. Only the PTH-660 over USB has been physically tested in this phase. The rest of the catalog is experimental and starts in read mode even if the native output is active.

| USB model | Expected input | Reader | Pen in the panel |
| --- | --- | --- | --- |
| PTH-660 | 8 keys, ring with 4 modes and capacitive contact | hidraw | Yes |
| PTH-860 | Same layout, its own pen limits | hidraw | Experimental |
| PTH-460 | 6 keys and a single-mode ring | evdev | No monitor |
| PTK670 | 8 keys and two dials with 3 modes | evdev | No monitor |
| CTL-4100 | 4 keys without a ring | evdev | No monitor |

The pen keeps working under the system driver. LEDs are only synced on the PTH-660 over USB. On evdev, a press shows the map. Check the real codes and turn directions with `wacom-deck watch` before enabling the shortcuts. Update the [access rule](../../README.md#usb-permissions) for the new devices.

```bash
wacom-deck devices
wacom-deck devices --models
wacom-deck devices --catalog
WACOM_DECK_MODEL=CTL-4100 wacom-deck preview
WACOM_DECK_MODEL=PTK670 wacom-deck simulate krita Docs/en/krita.toml dial2:1 dial1:center
```

Below each connected tablet, `wacom-deck devices` compares the controls that Linux declares with the ones in the catalog. It needs no permissions. The center of each ring or dial counts as a button, so a PTK670 shows 10 buttons and two dials. If something does not match, do not enable the shortcuts and copy the result into a [GitHub issue](https://github.com/Stevenjsg/wacom-deck/issues). If it matches, the turn direction and each key still have to be checked with `wacom-deck watch`. The list for the PTK670 and the CTL-4100 has been compared with [captures of real tablets](https://github.com/linuxwacom/wacom-hid-descriptors) from the linuxwacom community.

In the editor, choose a tablet and assign the profile actions to its controls. The selector edits the layout, without forcing the service to change tablets. Actions without an equivalent are kept. The classic profile keeps its eight keys and four modes. With `format = 2` at the root of the TOML, between one and eight consecutive keys and up to sixteen modes are accepted, including a profile without a ring. Indexes start at one. Example for a classic profile with a partial button assignment and a dial assignment on two different models.

```toml
[devices.CTL-4100]
keys = [8, 3]

[devices.PTK670]
dial1 = [1, 2, 3]
dial2 = [4, 3, 2]
```

To authorize a model, only after checking it, create for example `touch "${XDG_CONFIG_HOME:-$HOME/.config}/wacom-deck/enable-PTH-860-usb"` and restart `wacom-deck.service`. Remove that file and restart to go back to read only. Check that no other shortcut manager is active.

## Initial design

Proposal from December 23, 2026. At that time the only combination validated with hardware was the Intuos Pro M PTH-660 over USB. The initial goal is that the same installation adapts to the connected tablet, keeping the editor and the current profiles.

## What the program needs to know

When moving to a tablet with fewer buttons, the user should be able to open Krita and reuse the actions already configured. The editor would show the available controls and warn about unassigned functions. Connecting the PTH-660 again would restore all its assignments, without rebuilding the profile.

| Layer | Responsibility | Example |
| --- | --- | --- |
| Model and connection | Identify the device and describe its physical controls | Eight keys, a ring with a center and four modes |
| Reading | Turn the driver reports into common events | Contact on key 2, press, release, turn or end of turn |
| Application profile | Store actions, names, shortcuts and delays | Undo in Krita, with a shortcut and the inherited contact time |
| Assignment per model | Relate each physical control to an action | A ring function moves to the second dial on another tablet |
| Presentation | Draw the selected model and omit missing functions | No ring drawing if there are only keys |

The Krita integration, the Hyprland application selection and the virtual keyboard can stay shared. The Krita curve is global inside that application. Another curve must not be applied automatically when changing tablets.

## Two sources of information

- Use [libwacom](https://github.com/linuxwacom/libwacom) to look up the model, the layout and the described controls. Compare that data with the capabilities observed on Linux. A catalog entry alone does not prove compatibility.
- Evaluate [libinput](https://wayland.freedesktop.org/libinput/doc/latest/tablet-support.html) or evdev to read buttons, rings and pen when the driver already exposes them. Keep the PTH-660 hidraw reader for contact without pressing. Use a single source for each physical event and avoid duplicate shortcuts. If capacitive contact is missing, offer an explicit way to show the map without changing the normal press.

### Models to validate the proposal

| Device | Controls according to the local libwacom 2.20.1 entries | What it proves |
| --- | --- | --- |
| PTH-660 USB | Eight ExpressKeys, ring, center and four modes | Physical reference and compatibility with the current TOML files |
| [PTH-860](https://github.com/linuxwacom/libwacom/blob/master/data/wacom-intuos-pro-2-l.tablet) USB | Same pad layout, larger surface | Separate the pen limits and the USB identifier from the pad logic |
| PTH-460 USB | Seven buttons counting the center, ring without a declared mode selector | The center does not always switch modes. Showing the map and the LED are optional |
| [PTK670](https://github.com/linuxwacom/libwacom/blob/master/data/wacom-intuos-pro-3-m.tablet) USB | Two dials with three modes each | The mode and the accumulated turn belong to each dial |
| PTH-660 Bluetooth | The same model announces itself with another identifier | Recognizing the product and decoding its reports are different steps |

Check the local catalog with `libwacom-list-devices`. The reference entries are `wacom-intuos-pro-2-{s,m,l}.tablet` and `wacom-intuos-pro-3-m.tablet` in `/usr/share/libwacom/`. The touch attribute of the surface does not prove that a finger resting on an ExpressKey is detected.

## Proposed order of work

1. **Stabilize recovery.** Solve [INC-016](INCIDENTS.md#inc-016) and separate the graphical startup of [INC-017](INCIDENTS.md#inc-017). When the session resumes, discard pending gestures, check the pad and the focus and send the state to the panel again. Also test unlocking with Krita already focused.
2. **Extract the PTH-660 description without changing its behavior.** Centralize identification and connection instead of spreading them across `lib.rs`, `usb.rs`, udev rules and the editor. Extend `wacom-deck devices` to distinguish recognized model, compatible reader and verified capabilities. Do not extend USB permissions to every device from the vendor.
3. **Separate the report format from the engine.** Keep the eight-bit masks, the 72 positions and the pen limits inside the specific reader. The engine will receive events with a control identifier, direction and normalized units. Distinguish the absolute position of a ring from the relative steps of a dial. Keep independent state per device and control.
4. **Adapt the editor and the protocol.** Replace fixed sizes in `profiles.rs`, `decode.py`, `engine.rs`, `Feed.qml`, `Deck.qml` and `EditorView.qml`. Make the panel receive the description together with the state. Read the current profiles as eight keys and a ring. The migration must preserve comments, copies, inherited delays and assignments without an equivalent. Test that an earlier interface can keep showing the PTH-660 during the transition.
5. **Verify another model.** Start with the PTH-860 over USB in read-only mode and compare real events with the simulated ones. Add synthetic tests for a model without a ring and for two independent dials. Enable shortcut output only after checking one action per gesture. Treat Bluetooth and the use of two tablets at once as separate tests.

To declare a combination of model and connection compatible, test press and release, every announced control, focus change, disconnection during a press and resume. Publish separately the capabilities that could not be verified, such as contact without pressing or LED writing. The simulation makes it possible to test the editor without owning each tablet.
