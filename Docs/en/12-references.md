# References and licenses

[Español](../12-referencias.md)

Projects that Wacom Deck uses or has consulted. Wacom Deck is distributed under GPL-3.0-or-later. The licenses were checked at their source on December 28, 2026.

## Programs and libraries it uses

They are not included in this repository. They are installed separately.

| Project | Purpose | License |
| --- | --- | --- |
| [libevdev](https://gitlab.freedesktop.org/libevdev/libevdev) | Create the virtual keyboard and translate key names | MIT |
| [Quickshell](https://github.com/quickshell-mirror/quickshell) | Show the map, the notices and the editor | LGPL-3.0 |
| [Qt](https://code.qt.io/cgit/qt/qtdeclarative.git/) | Draw the QML interface | LGPL-3.0 or GPL-3.0 |
| [Hyprland](https://github.com/hyprwm/Hyprland) | Know the active window | BSD-3-Clause |
| [Python](https://github.com/python/cpython) | Read and save the TOML files | PSF-2.0 |
| [jq](https://github.com/jqlang/jq) | Process the state of the service | MIT |
| [libwacom](https://github.com/linuxwacom/libwacom) | Tablet catalog names. Optional | Permissive, MIT style |
| [Krita](https://github.com/KDE/krita) | Save the pressure curve and the clicks. Optional | GPL-3.0 |
| [Omarchy](https://github.com/omacom/omarchy) | Take the colors of the active theme. Optional | MIT |

## Code consulted

| Project | What was taken | License |
| --- | --- | --- |
| [Linux Wacom driver](https://github.com/torvalds/linux/blob/master/drivers/hid/wacom_wac.c) | Report format, order of the events and formula for the ring position | GPL-2.0-or-later |
| [libwacom entries](https://github.com/linuxwacom/libwacom/tree/master/data) | Identifiers, number of keys, dials and modes of each model | Permissive, MIT style |
| [Krita input](https://github.com/KDE/krita/tree/master/libs/ui/input) | Format of the input profiles | GPL-2.0-or-later |
| [linuxwacom tablet captures](https://github.com/linuxwacom/wacom-hid-descriptors) | Controls declared by a real PTK670 and a real CTL-4100, for the tests | ODbL-1.0 |

The first three are compatible with GPL-3.0-or-later. The ODbL applies to databases. Only a few values from the captures are used and no file is included.

## Wacom samples

[wacom-device-kit-linux](https://github.com/Wacom-Developer/wacom-device-kit-linux) contains official samples for programmers. The `Kernel Events` and `Wayland` folders have been reviewed. **No code has been copied.** The repository has no general license, so each file has to be checked.

| Files | License | Can they be reused here? |
| --- | --- | --- |
| `Kernel Events`: `event-log.c`, `pressure.c`, `find-leds.c` | MIT, according to the README of the folder | Yes, keeping the notice |
| `Kernel Events`: `devices.c`, `supported-event-types.c` | GPL-2.0-or-later, in the file itself | Yes, keeping the notice |
| `Kernel Events`: `ioctl.c` | MIT according to the README, but based on a Linux Journal article | Better not, the origin is unclear |
| `Wayland`: `client.c` | Not stated | Not without permission from Wacom |
| `GTK+` | GPL-2.0 according to the README, and LGPL-2.0 in the `COPYING` file | Better not, the information does not match |

### Comparison with the Wacom Deck reader

This compares the evdev reader, used by the PTH-460, the PTK670 and the CTL-4100. The PTH-660 and the PTH-860 send complete reports directly.

| | `Kernel Events` samples | Wacom Deck |
| --- | --- | --- |
| Finding the tablet | Opens every device with sudo and compares the name | Reads `/proc/bus/input/devices` without permissions and compares vendor and product |
| Interpreting the events | Prints the numbers | Turns them into the keys, ring, dials and center of each model |
| Dropped events | Not detected | Restarts the reading |
| Disconnection and suspend | Not handled | Releases the keys and connects again |
| State at the start | `ioctl.c` reads the current position and pressure | Waits for the first change |
| Capabilities | `supported-event-types.c` lists the declared keys and axes | `wacom-deck devices` compares them with the catalog |
| LED | Reads `status_led0_select` | Reads and writes the same selector, and checks that it belongs to the tablet |

The review produced two ideas. Checking the catalog against the declared capabilities is done, with our own code. Reading the state at the start is pending.

## Before copying code

1. Look for the license in the file, in its folder and at the root. Without a license, do not copy.
2. Check that it is compatible with GPL-3.0-or-later. MIT, BSD, LGPL-3.0 and GPL-2.0-or-later are. GPL-2.0 without "or later" is not.
3. Keep the copyright notice and record the file and its origin here.
