# Development and migration

[Español](../03-desarrollo.md)

## Phases as of December 28, 2026

| Phase | Delivery |
| --- | --- |
| 1–4 | ExpressKeys map, Rust keyboard, pen monitor, Touch Ring indicator and optional LED sync. |
| 5 | [Editor and Krita settings](05-editor.md). The user completed several hours of drawing. |
| 5.1 | Recovery after suspend and waiting for Wayland. [INC-016](INCIDENTS.md#inc-016) and [INC-017](INCIDENTS.md#inc-017) still have to be repeated in a real session. |
| 6 | [Five USB models](06-models.md) and profiles by layout. The PTH-660 is the physical reference. |
| 7 | [Experimental Bluetooth](07-bluetooth.md). Verified on the PTH-660. Its shutdowns are still open in [INC-023](INCIDENTS.md#inc-023). |
| 8 | [Release candidate and Arch package](08-release.md). Code published on [GitHub](https://github.com/Stevenjsg/wacom-deck). Pre-releases are on [GitHub Releases](https://github.com/Stevenjsg/wacom-deck/releases). |
| 9 | [Radial menu](09-radial-menu.md) per profile. The user confirmed that it works on the PTH-660 over Bluetooth. |
| 10 | [Publishing on AUR](10-aur.md). Recipe and script ready. The user's account is pending. |
| 11 | Interface and documentation in English and Spanish. |

## Milestones

| Status | Delivery | How to verify it |
| --- | --- | --- |
| Done | Device inventory in Rust | `cargo run --offline -- devices` identifies the pad. The tests exclude pen and touch. |
| Done | Profile and ring engine in `core` | Load [krita.toml](krita.toml) and play synthetic events without emitting keys. |
| Done | Read-only USB monitor | Physical test confirmed by the user. Rule installed and verified in [INC-004](INCIDENTS.md#inc-004). |
| Testing | Service and Hyprland integration | Installed and enabled. Verify [the service in the graphical session](../../README.md#user-service) when changing windows and reconnecting the tablet. |
| Done | Quickshell panel | Contact, Krita selection and hiding confirmed in [INC-007](INCIDENTS.md#inc-007). |
| Done | Shortcut output from Rust | Activation confirmed in [INC-009](INCIDENTS.md#inc-009). |
| Done | Pen diagnostics | The user confirmed the panel, the pressure, the eraser and the button positions in [INC-010](INCIDENTS.md#inc-010). See the [Krita test](04-pen.md#test-in-krita). |
| Done | Dial mode indicator | The user confirmed the orientation and the clockwise order in [INC-013](INCIDENTS.md#inc-013). It can be reproduced with `wacom-deck preview --ring`. |
| Done | Settings and automatic reload | The user confirmed that it works. `wacom-deck settings krita` showed the local setting of 700 ms for the ExpressKeys. |
| Done | Editing existing profiles and settings | The user confirmed saving. The contrast of the drop-downs was fixed in [INC-014](INCIDENTS.md#inc-014). |
| Testing | Profile creation and pressure test | Check the Hyprland window list and the [pen input](04-pen.md#pressure-test-in-the-editor) in the graphical session. |
| Testing | [Reversible saving to Krita](04-pen.md#saving-to-krita) | Check the curve and both canvas actions after opening Krita. Close it and restore from the editor. |
| Testing | Dial LED | The selector can be read. Physical writing depends on the permissions in [INC-012](INCIDENTS.md#inc-012). |

## Phase 4 tests

1. Run `wacom-deck preview --ring`. Check the clockwise sequence of the reference profile. Mode 1 (Brush size) appears bottom left, 2 (Zoom) top left, 3 (Rotate canvas) top right and 4 (Layers) bottom right.
2. After installing the update, run `systemctl --user restart wacom-deck.service wacom-deck-panel.service`. Check in `wacom-deck status` that Rust emits the shortcuts.
3. In Krita, press the center briefly and check that the notice matches the next turn. A second press must replace the notice and restart the 1.5 seconds. Turning the ring does not extend the notice.
4. Hold the center for 600 ms. The map must appear and the mode must be kept. With a notice visible, change to another window to check that it disappears.
5. Follow the [focus test](INCIDENTS.md#inc-011) with a new document and a held key. Verify that changing windows does release the key.
6. Run `watch -n 0.5 wacom-deck led` on another screen or in a visible terminal and return the focus to Krita. Compare the LED and the mode after releasing the center in short and long presses. With read-only access the driver may advance the LED on a long press. Finish with Ctrl+C.

## Reload test without restarting

1. Compare `wacom-deck settings` and `wacom-deck settings krita`. With the reference profile the values match.
2. Change `expresskeys.hold_ms` in the global file, save and try a new contact. The dial mode must be kept.
3. Set a different value in the profile and verify that it applies in Krita. Removing the local field inherits the global one again.
4. If the service is active, an invalid value such as `hold_ms = -1` must leave the last correct settings in force. Fix the file and check the next reload before restarting.

## Engine test cases

| Sequence | Expected result |
| --- | --- |
| Turn 70 → 71 → 0 → 1 in brush mode | One press of ] |
| Turn 1 → 0 → 71 → 70 in brush mode | One press of [ |
| Turn 0 → 30 | No press |
| Turn two positions, lift and touch again | The next turn starts from zero |
| Four short center presses from mode 1 | Modes 2, 3, 4 and 1 |
| Rest the finger for 999 ms and lift it | The map stays hidden |
| Rest the finger for 1000 ms without pressing | The map appears once without emitting keys |
| Press and release an ExpressKey before 1 s | The shortcut responds at once and the map stays hidden |
| Hold the center for 600 ms and release | Show and close the map without advancing |
| Hold button 6, press and release 1 | Ctrl stays pressed until 6 is released |
| Disconnect with a key pressed | Release every key and hide the panel |

## Transition from Python

The selector installed by Wacom Deck is meant for the Omarchy configuration with the `~/.local/bin/wacom-pad-krita` emitter. The rule in `~/.config/hypr/input.lua` applies a US layout and disables the compositor shortcuts for the virtual keyboard with that name. The new keyboard keeps that identifier.

1. With the PTH-660 connected over USB, run `wacom-deck output rust` in the graphical session. It checks systemd, the profiles, uinput, the tablet, the Hyprland connection and the identity of the previous emitter.
2. The selector keeps a copy of the known configuration in `autostart.lua.before-wacom-deck`. It adds a condition to the emitter line so that Python only starts if the `~/.config/wacom-deck/native` marker is missing. If it finds an unknown Wacom command, it cancels the transition.
3. After stopping the previous emitter it waits for the keyboard to disappear. It creates the marker and restarts the unit. If the initial check of the keyboard and the connections fails, the selector tries to restore the previous emitter. This recovery applies during the transition.
4. Verify `wacom-deck status` and try the eight keys, the four modes in both directions and the pen pressure in a temporary Krita document. Check that each action runs once and that a long press shows the map without switching modes. Leave Krita while holding Ctrl to check that it is released.
5. To go back, run `wacom-deck output python`. The Rust keyboard stops, the marker is removed and the original script is restored. The service works in observation mode again. The startup condition keeps allowing Python in later sessions.

The `bash tests/switch-output.sh` test uses simulated devices, processes and services in a temporary folder. The keyboard tests build the libevdev definition and check the event sequences without sending them to the desktop.

## Checking in Krita and recovery

With the test canvas open, leave `wacom-deck watch` in a terminal and focus Krita again. The "No profile" status is normal while the terminal has the focus.

| Test | Expected result |
| --- | --- |
| Rest the finger for 1 s on button 3 without pressing and then press it once | The map appears first. The eraser changes state only once, on press. |
| Turn in mode 1 and move to 2 with a short press | The brush size changes first. In mode 2 the zoom changes. The map shows Zoom 2/4. |
| Hold the center for 600 ms in mode 2 | The map opens and closes without advancing to mode 3. |
| Advance to mode 3 and then to 4 | The ring rotates the canvas and then changes layers. Use a document with at least two layers. |
| Hold button 6 while leaving Krita | Ctrl is released in the destination window. |
| Reconnect the tablet and draw with different pressure levels | The shortcuts respond again and the pen keeps the sensitivity configured in Krita. |

If a test fails, go back with `wacom-deck output python`. Check in `wacom-deck status` that Rust shows "Read only" and verify in Krita that the original script responds. The read-only status by itself does not confirm that Python is active.

To investigate a failure see `journalctl --user -u wacom-deck.service -b -n 50`. If the selector tried to relaunch Python, its output is saved in `$XDG_RUNTIME_DIR/wacom-pad-krita.log`. Record the result in [INC-009](INCIDENTS.md#inc-009).
