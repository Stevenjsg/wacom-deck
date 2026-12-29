# Wacom Deck

[Español](README.es.md)

Wacom Deck sets up the ExpressKeys and Touch Ring of Wacom Intuos Pro tablets on Linux, for Hyprland on Wayland. Rest a finger on a key and a map on screen shows what every control does, without leaving your drawing.

![ExpressKeys map, radial menu, pen monitor and Touch Ring notice in Wacom Deck](Docs/en/overview.png)

- **Profiles per application**, chosen from the active window and reloaded on save.
- **On-screen map** of the ExpressKeys, and a notice when the ring or the dials switch modes.
- **[Radial menu](#radial-menu)** with two to eight actions, using a key and the ring.
- **[Graphical editor](#graphical-editor)** for shortcuts, ring modes and delays.
- **[Pen monitor](#pen-monitor)** with pressure, tilt and position, and optional Krita integration.
- **[Active area](Docs/en/04-pen.md#active-area)** with the aspect ratio of the screen, so that strokes are not distorted.

**1.0.0-rc.4** · The Intuos Pro M PTH-660 over USB is the model tested on Omarchy. The [catalog of five models](Docs/en/06-models.md) includes experimental readers for four more tablets and [Bluetooth on the PTH-660 and PTH-860](Docs/en/07-bluetooth.md). One tablet is used at a time. Experimental models start in observation mode.

> **Only used on one tablet.** The program has only been used on the author's Intuos Pro M (PTH-660), over USB and Bluetooth. Over Bluetooth the tablet sometimes turns itself off ([INC-023](Docs/en/INCIDENTS.md#inc-023)). Support for the other models is based on libwacom and the Linux driver, with simulated tests. Nobody has checked it on a real tablet, so it may fail. If you have another model, run `wacom-deck devices` and share the result in an [issue](https://github.com/Stevenjsg/wacom-deck/issues).

Wacom Deck is an independent project. It is not affiliated with, endorsed by or sponsored by Wacom. See [Trademarks](#trademarks).

## Getting started

See the [Arch package installation](Docs/en/08-release.md) or, from the source code and with the [service requirements](#user-service), run this in your graphical session.

```bash
./packaging/install-user.sh
wacom-deck devices
wacom-deck preview
wacom-deck edit
```

With the PTH-660 over USB, open Krita and rest a finger on an ExpressKey for one second without pressing it. The map hides when you lift the finger. If permissions are missing, see [the access rule](#usb-permissions). The installation keeps your profiles and the output mode. To enable shortcuts on a new installation see [first run](Docs/en/08-release.md#first-run-of-the-package).

## Language

The interface, the messages and the initial profile are available in English and Spanish. By default they follow the session language: Spanish if it starts with `es`, English otherwise. To choose one, open **Global settings** in `wacom-deck edit` or edit `~/.config/wacom-deck/settings.toml`.

```toml
[ui]
language = "en"
```

It accepts `auto`, `es` and `en`. The on-screen panel changes when you save. The service writes its log in the new language after a restart. `WACOM_DECK_LANG=es wacom-deck status` changes the language of a single command. The names in your profiles are yours and are not translated.

## Graphical editor

Find **Wacom Deck** in the application menu or run `wacom-deck edit`. Choose a profile to edit the eight ExpressKeys, the four Touch Ring modes and the delays. Use **+** to create a profile based on the selected one. In **Pen test** you can compare strokes with different pressure curves without changing Krita. **Global settings** changes the shared values. Saving with Ctrl+S validates the whole set and keeps a copy of the previous file in `~/.config/wacom-deck/backups/`.

To save the curve or change the right and middle clicks on the canvas, close Krita and open **Pen test → Krita…**. [The integration](Docs/en/04-pen.md#saving-to-krita) uses Krita's input profile and also affects the mouse. It needs `pgrep` from procps-ng to check that Krita is closed.

See the [editor guide](Docs/en/05-editor.md) for shortcut examples, screenshots and how to recover a previous configuration.

## Settings and automatic reload

Edit `~/.config/wacom-deck/settings.toml` and save the file. If you use `XDG_CONFIG_HOME`, the folder is `$XDG_CONFIG_HOME/wacom-deck`. The installer keeps your settings if the file already exists. You can read the [commented template](packaging/settings.en.toml).

| Field | Default | Effect |
| --- | --- | --- |
| `expresskeys.hold_ms` | 1000 | Contact time on an ExpressKey before the map opens |
| `ring.hold_ms` | 500 | Center press time to show the map over USB |
| `bluetooth.hold_ms` | 500 | Over Bluetooth, longest center press that still switches modes. After that a [notice to release it](Docs/en/07-bluetooth.md#do-not-hold-the-center) appears. Use 1300 if you cannot install the updated [udev rule](#usb-permissions) |
| `ring.notification_ms` | 1500 | How long the dial mode notice stays visible |
| `ui.language` | auto | [Language](#language) of the interface |
| `pen.enabled` | true | Allows the Wacom Deck pen monitor to read the pen |
| `tablet.area` | hyprland | [Active area](Docs/en/04-pen.md#active-area): `hyprland` changes nothing, `proportional` or `full` |
| `tablet.output` | auto | Screen of the active area |

Times are positive integers in milliseconds. For example, to open the map after 0.7 seconds in every application, change `hold_ms` to `700` inside `[expresskeys]`. To change it only in Krita, add these lines at the end of `~/.config/wacom-deck/profiles/krita.toml` if the section does not exist yet.

```toml
[expresskeys]
hold_ms = 700
```

Each profile field takes priority over the global one. The language and the active area are global only. To customize the dial, write `hold_ms` or `notification_ms` in the existing `[ring]` section, before `[[ring.modes]]`. Old profiles that contain `hold_ms = 500` in that section keep that value. Remove the line to inherit the global setting. You can add `[pen]` with `enabled = false` to pause the monitor in that application only. This does not change how the pen works in Krita.

- `wacom-deck settings` validates the files and shows the global settings on disk.
- `wacom-deck settings krita` shows the effective Krita settings on disk.
- `wacom-deck watch --json | jq --unbuffered '.settings'` shows the settings the service applies as you change windows.

The service and the ExpressKeys monitor detect changes when you save. Delays apply to the next gesture or notice. If there is an error, the last valid configuration stays in memory. Check `journalctl --user -u wacom-deck.service -n 15` and fix the file before restarting. A valid configuration is required at startup.

## Touch Ring notice

![Preview of the second ring mode in Krita](Docs/en/touch-ring.png)

The screenshots show the Spanish interface.

With the Rust keyboard active, press the center briefly. On release, the panel shows the application, the function and the mode number for 1.5 seconds. Another press updates the notice. Hold the center for 500 ms in Krita to see the map without switching modes. The map takes priority over the notice.

- `wacom-deck preview --ring` shows the four Krita modes without sending keys or opening the tablet. It accepts another class after `--ring` and the `--json` option to inspect the four press and release pairs.
- `wacom-deck led` shows the LED selected by the driver and the permissions of the USB selector. If it says "Read only", Linux manages the LED and it may differ from the mode shown by the panel. The service only tries to sync the LED if it already has write permission and the Rust keyboard is active.

After updating the binaries and the panel, activate the new version once in your session with `systemctl --user restart wacom-deck.service wacom-deck-panel.service`. The restart returns the profiles to the first mode. See the [Touch Ring tests](Docs/en/03-development.md#phase-4-tests).

## Radial menu

An ExpressKey can open a menu with two to eight actions. Hold the key, choose with the Touch Ring and release. The center cancels. Enable it in **Radial menu** inside `wacom-deck edit` and view it without a tablet with `wacom-deck preview --menu`. See the [guide](Docs/en/09-radial-menu.md).

## Pen monitor

With the PTH-660 connected over USB, run `wacom-deck pen --panel` and draw in Krita. The panel shows the pressure from 0 to 8191 and as a percentage, the position, tilt, distance, contact, eraser and side buttons. Close it with Ctrl+C in the terminal that started it.

- `wacom-deck pen --panel --demo` plays a short test without a tablet.
- `wacom-deck pen` shows the readings in the terminal.
- `wacom-deck pen --json` prints one sample per line when the data changes.

The monitor starts on demand. It reads the raw signal without changing the curve or the Krita shortcuts. See the [pen test](Docs/en/04-pen.md) to identify buttons 1 and 2.

## Floating ExpressKeys panel

![Krita map with contact on the left and a press on the right](Docs/en/expresskeys.png)

With the default settings, rest a finger on an ExpressKey for **1 second** without pressing to open the map. Lifting it earlier cancels the wait. Pressing runs the shortcut immediately. With the map open, touching lights up the number and pressing lights up the whole row. You can move to another key without waiting again while you keep contact. The map closes when you lift the last finger, leave the application with a profile or lose the connection. Over USB, a long center press also opens the map. The ring draws the finger position. When Rust emits the shortcuts, the center of the map shows the name and number of the active mode.

To see a demonstration of about eight seconds without a tablet, run `wacom-deck preview`. It also accepts a window class, as in `wacom-deck preview org.kde.krita`. It uses an installed profile and simulated data without changing the service state. Adding `--json` prints the initial sample without opening Quickshell.

To start the panel in a session that is already open after installing the files, run

```bash
systemctl --user daemon-reload
systemctl --user start wacom-deck-panel.service
```

The unit starts the observation service if needed. Open Krita and rest a finger on an ExpressKey for one second. The panel appears on the left side of the active monitor. Check that you can keep drawing and that it disappears when you lift the finger. To look for errors use `journalctl --user -u wacom-deck-panel.service -b`. To stop only the panel, run `systemctl --user stop wacom-deck-panel.service`.

## User service

To install or update from the project root, run `./packaging/install-user.sh` in the graphical session, without sudo. It needs Cargo, stable Rust, libevdev with development files, Python 3.11 or later, jq, Quickshell and systemd. The installer builds in release mode, installs both binaries in `~/.local/bin`, copies the Krita profile if the profile folder has no TOML files and installs the service and the [panel](packaging/systemd/wacom-deck-panel.service) as two user units. The QML files are in `~/.local/share/wacom-deck/ui/`. It does not change system permissions.

If it is already installed and enabled, you can start it in the current session with

```bash
systemctl --user daemon-reload
systemctl --user start wacom-deck.service
wacom-deck watch
```

With `watch` in a terminal, switch to Krita, keep a finger on an ExpressKey for one second, turn the ring and return to the terminal. Look for the Krita profile lines and then "No profile" for the terminal. Ctrl+C closes the view and leaves the service running.

| Command | Result |
| --- | --- |
| `wacom-deck status` | Summary of the active window, USB connection and mode. When the terminal gets the focus, its class may replace Krita's. |
| `wacom-deck watch` | Live changes of focus, position, contacts and mode, without repeating identical consecutive lines |
| `wacom-deck status --json` | One complete snapshot |
| `wacom-deck watch --json` | One JSON line per change for a graphical client |
| `journalctl --user -u wacom-deck.service -b` | Connection and startup errors |
| `systemctl --user disable --now wacom-deck-panel.service wacom-deck.service` | Stops both units and disables automatic startup |

## PTH-660 shortcut emitter

On an installation that already uses `~/.local/bin/wacom-pad-krita`, the first run of the service is read only. To switch to Rust, connect the tablet over USB, release the controls and run this in a Hyprland terminal without sudo

```bash
wacom-deck output rust
wacom-deck status
```

The status must say "Shortcuts · Rust (uinput)". In Krita, the first dial position controls the brush size. A short center press advances on release. Holding the center for 500 ms shows the map without advancing. The panel shows the mode used by the virtual keyboard. Switching modes shows the [Touch Ring notice](#touch-ring-notice).

To return to the original emitter run `wacom-deck output python`. The command stops the native emitter before restoring Python. The service goes back to observing the tablet. Do not launch the old script by hand while Rust emits keys.

The switch needs the uinput access rule and the US layout configured for the previous virtual keyboard. See the [transition and checks](Docs/en/03-development.md#transition-from-python). The installer keeps the existing script. Python 3.11+ is still needed to read TOML.

To change assignments edit `~/.config/wacom-deck/profiles/` (or the equivalent XDG folder). The service reloads the files automatically. You can check that they are valid with `wacom-deck profiles`. In Rust mode both the map and the keys are updated. A restart returns to the first mode. In observation mode, the shortcuts are still defined in the Python script.

The pen keeps Krita's input path. See [pressure and buttons](Docs/en/04-pen.md).

## Inspect and simulate a profile

You need stable Rust (2024 edition), Cargo, libevdev with development files and Python 3.11 or later with tomllib. Run the commands from the project root.

```bash
cargo run --offline -- profiles Docs/en
cargo run --offline -- show org.kde.krita Docs/en/krita.toml
cargo run --offline -- simulate krita Docs/en +1 -1 center:100 70 0 4 center:600
```

The last example simulates Undo, switches to the Zoom mode and advances six positions across zero. Then it holds the center for 600 ms. The terminal prints the actions without sending keys or opening a window.

| Event | Effect |
| --- | --- |
| `touch:3` / `leave:3` | Rest or lift the finger on the third ExpressKey without pressing it |
| `+1` / `-1` | Press or release a button from 1 to 8 |
| `0` … `71` | Set the absolute finger position on the ring |
| `lift` | Lift the finger and discard the partial turn |
| `wait:1000` | Advance the simulated clock by one second without changing the contact |
| `center:100` | Press the center for 100 simulated ms |
| `focus:other` / `focus:krita` | Change the active class |
| `reset` | Simulate a disconnection and release the controls |

Each simulation starts in the first mode. To check that it is kept when returning to Krita, run

```bash
cargo run --offline -- simulate krita Docs/en center:100 focus:other +1 -1 focus:krita
```

The `profiles` and `show` commands accept a file or a directory with TOML profiles. Without a path they read `$XDG_CONFIG_HOME/wacom-deck/profiles` or, by default, `~/.config/wacom-deck/profiles`. That folder is not created automatically.

## USB permissions

On Omarchy, if the monitor returns "Permission denied", install the [udev rule](packaging/udev/70-wacom-deck.rules) once from the project root.

```bash
sudo install -m 0644 packaging/udev/70-wacom-deck.rules /etc/udev/rules.d/70-wacom-deck.rules
sudo udevadm control --reload-rules
```

Unplug the tablet and plug it in again over USB. In the active local graphical session run `cargo run --offline -- monitor krita Docs/en` without sudo.

The rule uses `uaccess` to give the active local session read and write access to hidraw interface 00 of the PTH-660 over USB (056a:0357), shared by the pad and the pen. The monitor only opens the device for reading. Interface 02, used for gestures, is left out. For the other tablets, the rule is limited to interface 00 of the PTH-860 over USB, two Bluetooth products and the evdev pad nodes in the catalog. The rule is independent of the Krita configuration.

To revert the change remove only `/etc/udev/rules.d/70-wacom-deck.rules`, reload the rules and reconnect the tablet.

## Test the sensors and the Touch Ring

To simulate a contact, a press and a mode change, run

```bash
cargo run --offline -- simulate krita Docs/en touch:3 wait:1000 +3 -3 leave:3 center:100
```

To observe the PTH-660 connected over USB (056a:0357), run

```bash
cargo run --offline -- monitor krita Docs/en
```

The monitor needs read access to the pad's hidraw node. It selects the interface by USB identifier and descriptor. It uses a fixed profile and starts in mode 1, so its mode may differ from the Krita script. It does not grab the device or emit shortcuts. Press Ctrl+C to quit. After disconnecting the tablet the monitor must be started again.

1. Rest a finger for one second on each ExpressKey without pressing. Check that the map is printed with a dot next to the touched key and no keyboard arrows. Lift the finger to see "Hide map".
2. Press the third ExpressKey. The press and release arrows for KEY_E must appear.
3. Turn three positions clockwise in brush mode. KEY_RIGHTBRACE must appear. Lift the finger and check the opposite direction.
4. Press the center briefly to switch modes. Holding it for 500 ms shows the map without switching modes.

The terminal output stays in the history. The graphical panel receives the events from the service.

## Test detection

On Linux, with stable Rust and Cargo compatible with the 2024 edition, run this from the project root

```bash
cargo run --offline -- devices
```

Sample output

```text
Wacom Intuos Pro M Pad · 056a:0357 · /dev/input/event6
```

The event number may change after reconnecting. The command only reads `/proc/bus/input/devices`. Seeing the pad in this list does not guarantee permission to read its events. If none is found, it says so and exits successfully.

## Documentation

1. [What the user will see and how it is verified](Docs/en/01-scope.md)
2. [Rust architecture and communication with Quickshell](Docs/en/02-architecture.md)
3. [Development plan, tests and migration from Python](Docs/en/03-development.md)
4. [Pressure, pen buttons and Krita](Docs/en/04-pen.md)
5. [Graphical editor for profiles and settings](Docs/en/05-editor.md)
6. [Support for several tablets](Docs/en/06-models.md)
7. [Bluetooth](Docs/en/07-bluetooth.md)
8. [Release and Arch package](Docs/en/08-release.md)
9. [Radial menu](Docs/en/09-radial-menu.md)
10. [Publishing on AUR](Docs/en/10-aur.md)
11. [Mutation testing report](Docs/en/11-mutation-testing.md)
12. [References and licenses](Docs/en/12-references.md)
13. [Reference profile for Krita](Docs/en/krita.toml)

## Project log

After each request, update the [changelog](Docs/en/CHANGELOG.md) with a date and a title. If a problem is found, investigated or solved, also update the [incident log](Docs/en/INCIDENTS.md). Every document exists in English and Spanish, and both versions change together. Code comments are written in Spanish.

## Check the project

```bash
for script in tests/*.sh; do bash "$script" || exit 1; done
cargo fmt --all --check
cargo test --workspace --offline
cargo clippy --workspace --all-targets --offline -- -D warnings
QT_QPA_PLATFORM=offscreen QT_QUICK_BACKEND=software /usr/lib/qt6/bin/qmltestrunner -input tests/qml
```

The tests use simulated data and can run without a tablet. New interface texts are written in Spanish inside `Lang.tr(...)`, with their translation in `ui/Lang.qml`. `tests/i18n.sh` fails if one is missing.

## Trademarks

Wacom, Intuos and Touch Ring are trademarks or registered trademarks of Wacom Co., Ltd. ExpressKey is a trademark used by Wacom under license. Krita, Hyprland and the other names belong to their respective owners. They are used here only to identify the compatible hardware and software.

## License

Wacom Deck is distributed under the [GNU General Public License](LICENSE), version 3 or any later version (`GPL-3.0-or-later`), without any warranty.

The projects it uses or has consulted, with their licenses, are listed in [References](Docs/en/12-references.md).
