# Phase 7 · Experimental Bluetooth

[Español](../07-bluetooth.md)

The PTH-660 (056a:0360) and the PTH-860 (056a:0361) share the USB profiles. Pair the tablet from the system, update the [udev rule](../../README.md#usb-permissions) and reconnect the tablet. Unplug the cable to test Bluetooth. When the reader opens, USB is preferred if both transports of the same model are found. Only one pad is processed at a time.

```bash
wacom-deck devices
wacom-deck watch --json | jq --unbuffered '{transport,connected,read_only,profile,mode,buttons}'
wacom-deck pen --panel
```

Check the eight presses and releases, turning in both directions, the mode change, the pressure, the eraser and the pen buttons. On the PTH-660, rest a finger on an ExpressKey without pressing for the time in `expresskeys.hold_ms`. Check that the matching key is highlighted and that the map hides when you lift the finger. Contact alone does not generate shortcuts. The map on press is still available. The LEDs are not written and the first one stays on. Turn the tablet off with a key pressed and connect it again with Krita in the foreground. The status must go through disconnected and recover the profile without stuck keys.

Emitting shortcuts over Bluetooth needs the native mode and a separate authorization, for example `touch "${XDG_CONFIG_HOME:-$HOME/.config}/wacom-deck/enable-PTH-660-bluetooth"` and a service restart. Remove that file and restart to disable it. Do not enable it until you have verified the behavior of your model.

## Verify the shortcuts in Krita

`wacom-deck devices` shows whether the model is authorized on disk. After creating or removing the marker, run `systemctl --user restart wacom-deck.service` and check the active output with `wacom-deck status`. It must say "Shortcuts · Rust (uinput)". If it says "Read only", turns do not send keys even if the tablet LED changes.

With the example profile, focus the canvas and turn to change the brush size. Press and release the center to move to Zoom and turn in both directions. A press of `bluetooth.hold_ms` (500 ms) or more does not switch modes. The user confirmed the size change, the Zoom notice and turning in that mode on the PTH-660 over Bluetooth ([INC-022](INCIDENTS.md#inc-022)). Rotation and layers have been checked by simulation.

## Do not hold the center

Holding the ring center for about three seconds starts pairing and the PTH-660 closes the connection ([INC-023](INCIDENTS.md#inc-023)). It is a function of the tablet and Wacom Deck cannot disable it. That is why holding the center does not open the map over Bluetooth. **Release the center** appears instead, with any window focused. To see the map, rest a finger on an ExpressKey.

The notice appears after `bluetooth.hold_ms` and never later than 1.5 s. Over USB, holding the center still opens the map.

## Use it when it connects

The PTH-660 turns itself off about 17 seconds after connecting if it receives no signal. This has been measured twice. Bring the pen close as soon as it connects. In one session this was enough to keep it connected.

After that, [Wacom documents](https://101.wacom.com/UserHelp/en/Wireless_Bluetooth-IntuosPro_Full.htm) that it turns off after 15 minutes without using the pen. This has been measured once, with the pen and the keys idle. Turn it on again to continue.

## Fixed LED over Bluetooth

When the center is pressed, Linux advances the LED with a command to the tablet. Over Bluetooth that command interrupts the pad and pen reports for about a second. The [udev rule](../../packaging/udev/70-wacom-deck.rules) disables the automatic advance on both Bluetooth models. The LED does not show the mode. The active function is shown in the notice and on the map. The rule applies when the tablet connects, not to a connection that is already open. To check it:

```bash
cat /sys/class/leds/*::wacom-0.1/trigger | grep -o '\[.*\]'
```

It must show `[none]`. If it shows the LED name, install the updated rule as described in the [README](../../README.md#usb-permissions) and reconnect. Meanwhile, `hold_ms = 1300` in `[bluetooth]` lets you switch modes, but it does not avoid the interruption of the pen data.

## Battery and shutdown

Byte 284 of each report contains the percentage and the charging bit. The map shows the value at the bottom and highlights it at 20% or less without charging. It also appears in `wacom-deck status` and `wacom-deck watch`. There is no data until the first report after connecting. It is not shown over USB.

If the tablet turns off by itself, look at the activity before the interruption with `journalctl --user -u wacom-deck.service -g "Bluetooth interrupted"`. With the service in Spanish, search for "Bluetooth interrumpido". The investigation continues in [INC-023](INCIDENTS.md#inc-023).

## Tests without a tablet

```bash
cargo test --locked --offline -p wacom-deck-core --test bluetooth
WACOM_DECK_TRANSPORT=bluetooth wacom-deck preview --json
```

The synthetic cases are based on the [Linux Wacom driver](https://github.com/torvalds/linux/blob/master/drivers/hid/wacom_wac.c) and the libwacom entries. Reports 0x80 and 0x81 group pad and pen data. The monitor takes the last valid sample to paint the panel. It does not store identifiers or take part in the Krita stroke. On December 27, 2026 the PTH-660 Bluetooth descriptor was confirmed on real hardware. After [INC-020](INCIDENTS.md#inc-020) was solved, the service can open the pad. The fix after the candidate reads contact from byte 283 and presses from byte 282. The user confirmed that the map appears in [INC-021](INCIDENTS.md#inc-021). The eight keys still have to be verified one by one. The PTH-860 still needs a physical test.
