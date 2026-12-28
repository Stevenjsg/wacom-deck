# Rust architecture

[Español](../02-arquitectura.md)

## Components

The repository is a Cargo workspace. There are three packages today.

| Package | Current responsibility | Planned evolution |
| --- | --- | --- |
| `crates/core` | Identify the pad, validate profiles and calculate button and ring actions | Process real events translated by the service |
| `crates/cli` | Detection, simulation, USB monitor, status and subscription | Ask the service for the map |
| `crates/daemon` | Watch the focus and the tablet and publish their state | Coordinate the shortcut migration |

The Quickshell QML panel can close without losing the state. The uinput output in the diagram opens when Rust is activated with the emitter selector.

```text
Pad ─ hidraw/evdev ┐
Hyprland ── IPC ──┼──► wacom-deckd ──► uinput ──► active application
TOML profiles ────┘         │
                            └── Unix socket ──► Quickshell and CLI
```

## Design decisions

- The [model catalog](06-models.md) validates bus, vendor and product. The hidraw reader interprets the USB and Bluetooth reports of the PTH-660 and PTH-860. For other models the evdev pad node is read. The system keeps control of the stroke and the touch surface.
- The service compares CLOCK_BOOTTIME and the monotonic clock when reading the input and the focus. If it detects a suspend, it renews the connections and cancels the gestures in progress.
- **Active application.** The service first opens `.socket2.sock` for the [Hyprland](https://wiki.hypr.land/ipc/) `activewindow` and `activewindowv2` events. Then it queries `j/activewindow` on `.socket.sock` and extracts the class and the address with jq. A class change cancels the input immediately. Within the same class only a different address cancels it. The title is discarded. When the connection is lost, release the keys and suspend the assignments until the focus is known again.
- **Profiles.** Read TOML from `~/.config/wacom-deck/profiles/`. Validate unique classes, buttons 1 to 8, known codes, four modes and positive steps. If a reload fails, keep the last valid profile and explain the error.
- **Output.** Use [libevdev and uinput](https://docs.kernel.org/input/uinput.html) to emit the keys. The descriptor announces alphanumeric keys and every code in the profiles. Each EV_KEY is followed by SYN_REPORT. Keep a counter per key shared between combinations. Release in reverse order on release, focus loss or disconnection.
- **Interface.** Draw the map with [Quickshell](https://quickshell.org/docs/v0.2.1/types/Quickshell.Wayland/WlrLayershell/) on a layer without keyboard focus, without reserving space and with an empty input region. Apply the Omarchy colors and text size.
- **Execution.** Start with a single loop that orders events and timers. Evaluate Tokio when several descriptors and clients are integrated. Run the service as the user.

## Available engine

`Profiles::load` validates a complete set before publishing it. `Engine::focus` receives an explicit class and selects the profile by full match, ignoring case. Each profile remembers its mode by name during the life of the engine. `Engine::reload` keeps the configuration and the presses if there is an error. If the active assignments change, it returns the releases of the previous keys. When only the delays change it keeps the presses, the running deadlines and the profile mode.

The temporary reader `decode.py` is embedded in the binary and uses Python 3.11+ with tomllib in isolated mode to decode each file and check its structure. It only runs on load or reload. Rust checks the profile rules and asks libevdev to validate the codes. Replacing the adapter with Serde and toml is pending until the Cargo dependencies are available.

Each file must follow the structure of [krita.toml](krita.toml). Names and classes must be unique. Each button needs at least one valid key without repetitions. The center uses BTN_8 and a positive threshold in milliseconds. The four modes accept steps of 1 to 72 positions.

The consumer of the engine must process in order the actions returned by each call, including those of focus change, reload and disconnection. After `center_down`, call `tick` when the threshold is reached with the same monotonic clock, and `center_up` on release. A late release without a timer does not advance the mode either.

## Settings and reload

The service and the monitor read [settings.toml](../../packaging/settings.en.toml) next to the `profiles` folder. The parameters of each profile prevail field by field. When a setting is missing the global one is inherited and, failing that, the factory value. The reader rejects unknown fields, times outside the range of 1 to 2147483647 ms and `pen.enabled` values other than TOML booleans.

A thread checks the metadata every 250 ms. After two stable readings it validates all the files and checks them again before handing the set to the engine. This covers both direct edits and replacement by renaming. An invalid configuration is logged in the journal and the previous one stays in use. If a new assignment needs additional codes, the replacement virtual keyboard is prepared before releasing the keys of the previous one. Changing the delays alone keeps the existing keyboard.

## Language

The source texts are in Spanish with their English translation next to them. `crates/core/src/lang.rs` resolves the language once per process: `WACOM_DECK_LANG`, then `ui.language` and then `LC_ALL`, `LC_MESSAGES` or `LANG`. It reads the setting without validating the file, so that configuration errors also appear in the chosen language. The commands pass `WACOM_DECK_LANG` to Python, Quickshell and the scripts.

The `Lang` singleton translates the interface. The service publishes `language` in its state with the setting in use, and `Feed.qml` applies it, so the panel changes without restarting. `ui/qmldir` must list every type in the folder: with an incomplete list Quickshell does not load the interface, although the Qt tests do.

## Contact and press over USB

The local descriptor of 056a:0357 contains a nine-byte report with identifier `0x11`. Byte 1 represents presses and byte 2 represents capacitive contacts. The low bit of byte 3 is the center button. Byte 4 holds the ring contact state in its high bit and the position in the remaining seven bits. Indexes start at zero. Other reports are discarded.

`PadReport::decode` normalizes the position with `(71 - raw + 13) % 72`. The formula follows the Linux adjustment for this product. See the [HID definitions](https://github.com/torvalds/linux/blob/master/drivers/hid/wacom_wac.h) and the [wacom_wac_pad_event](https://github.com/torvalds/linux/blob/master/drivers/hid/wacom_wac.c) function.

The engine records each contact immediately in `buttons[].touched`. To open the map, the same ExpressKey must keep contact for `expresskeys.hold_ms` (1000 ms by default). Each key has its own deadline. Repeated reports do not restart it and lifting the finger early cancels it. Once opened by contact, the map stays visible while any finger is resting. Over USB, holding the center for `ring.hold_ms` (500 ms by default) also opens the map. Over Bluetooth it does not: after `bluetooth.hold_ms`, with a maximum of 1500 ms, the state publishes `center_warning` and the panel asks you to release it. The notice does not depend on the profile.

`Engine::deadline` gives the next deadline. The service and the monitor call `tick` even if no new USB reports arrive. Contact alone does not trigger a shortcut. The monitor uses the same source for the buttons and the ring to avoid duplicate events. USB reading was verified in the graphical session.

## Ring state

While Python emits the shortcuts, the mode observed by Rust may differ from the real one. With the native output, the same engine selects the keys and provides the label and the mode number to the panel. Counting presses from two independent processes can desynchronize them if one restarts.

The current script uses 72 positions per turn. Calculate the shortest displacement with `(current - previous + 36).rem_euclid(72) - 36` on signed integers. This way, going from 71 to 0 adds one position. Ignore jumps greater than 12 and accumulate the rest until a step is complete. Reset the accumulator when the finger is lifted, the mode changes or the profile changes. Confirm these values with real events before enabling the output.

For the center, distinguish idle, pending press and visible map. Releasing from the pending state advances the mode. Releasing with the map visible only closes it. A focus change cancels both states.

## Service and communication

`wacom-deckd` starts with `graphical-session.target`. It uses `HYPRLAND_INSTANCE_SIGNATURE` or, if it is not available, the only session with an event socket under `$XDG_RUNTIME_DIR/hypr/`. If there are several candidates without a valid signature, it waits. Losing the Hyprland connection suspends profile selection. A USB disconnection cancels contacts, presses and timers. Both connections are retried separately every two seconds.

The USB and IPC readers send messages to a single loop that keeps the state and manages the center and ExpressKeys timers. The pad is always opened for reading. The unit runs `wacom-deckd --session`. If the `native` marker exists next to the profile folder, the service creates the virtual keyboard with libevdev after checking that there is no other with the same name. Only then does it announce `read_only: false`. If a write fails, the process returns an error and destroys the keyboard. When leaving the profile or disconnecting the pad, the pending keys are released. Without the marker, or in a manual run without --session, keyboard actions are discarded. Profiles are loaded at startup and reloaded on save. Changing the shortcut emitter does require restarting the service.

The Unix socket `$XDG_RUNTIME_DIR/wacom-deck.sock` has 0600 permissions. It accepts up to 64 readers. No initial request is needed. Each client receives the complete state in one JSON line on connection and after each change. If it disconnects or does not consume the data in time, it can connect again. The `wacom-deck.lock` file prevents another service process from removing an active socket.

| Protocol v1 fields | Meaning |
| --- | --- |
| `version`, `read_only` | Version 1. read_only is true in observation and false with the native keyboard |
| `language` | `es` or `en`, resolved from `ui.language` |
| `hyprland`, `class`, `focus_id` | Compositor connection, active class and focus change counter. The address and the title stay out of the socket. |
| `connected`, `position`, `center` | USB connected, position 0 to 71 or null, center press |
| `center_warning` | true if the center has been pressed for too long over Bluetooth, even without a profile |
| `battery` | Object with `percent` and `charging` over Bluetooth, or null if there is no data |
| `settings` | Effective values of `expresskeys`, `ring`, `bluetooth` and `pen` for the active window, or the global ones without a profile |
| `menu` | Open radial menu, with `items` and `selected` from 1 or `null` without a choice. It is `null` when closed. In `buttons[]`, `menu` marks the key that opens it |
| `profile`, `mode`, `total`, `label` | Profile, mode number starting at 1, total and current function |
| `clockwise`, `counterclockwise` | Key codes planned for each direction |
| `map_visible`, `buttons` | Requested map visibility and list of buttons with number, name, keys, contact and press |

Without a profile it publishes `profile: null`, `mode: null`, an empty button list and the map hidden. Physical keyboard events stay out of the protocol.

## ExpressKeys panel

The wacom-deck-panel.service unit runs Quickshell independently of the Omarchy bar. The ui/shell.qml file reads the socket with SplitParser and retries every two seconds. Feed.qml filters the version 1 messages. It only accepts a visible map with eight buttons, a profile, the compositor and the tablet connected. It keeps the last image during the 105 ms fade-out.

Overlay.qml selects the focused monitor and uses a layer without reserved space, with an empty input region and without keyboard focus. It watches the Omarchy colors and the font size in shell.toml. Deck.qml draws the map without depending on Wayland. The preview uses the same component and the Rust serializer shared by the CLI and the service.

## Mode notice and LED

`Feed.qml` compares two consecutive states of the Rust keyboard. If the center goes from pressed to free and the mode changes within the same profile, class and `focus_id`, it shows `RingNotice.qml` for `ring.notification_ms` (1500 ms by default). The map takes priority. A window change, a disconnection or the switch to observation cancels the notice. The first socket sample and dial turns do not start the timer.

The PTH-660 used for testing over USB exposes four LEDs and the `wacom_led/status_led0_select` selector of the pad interface. This [kernel compatibility attribute](https://docs.kernel.org/admin-guide/abi-testing.html) is used to select indexes 0 to 3 without changing the brightness. The sysfs path is resolved on connection to avoid depending on a fixed hidraw number. If it is not available or permissions are missing, the screen keeps working.

The [Wacom driver](https://github.com/torvalds/linux/blob/master/drivers/hid/wacom_wac.c) may advance the LED when the center is pressed. Rust decides the mode on release. With write permission, an independent thread checks the selector when a profile becomes active, on reconnection and when the center is released, even after a long press. It only writes if it differs from the active mode. Ring turns do not cause writes. Observation mode and the previews do not control the LEDs. Over Bluetooth the udev rule disables the automatic advance and the LED stays fixed, because each change interrupts the reports for about a second ([INC-022](INCIDENTS.md#inc-022)).
