# Intuos Pro M pen

[Español](../04-lapiz.md)

## Phase 3 monitor

`wacom-deck pen --panel` shows the PTH-660 USB signal on the right edge of the active monitor. The window lets clicks through and does not ask for focus. It can be opened in any application. To check the panel without the tablet, use `wacom-deck pen --panel --demo`.

![Pen panel during the simulation with button 1 active](pen.png)

### Enable or pause the monitor

With the service active, `wacom-deck pen` follows the `pen.enabled` value of the focused window. If it is `false`, it stops reading the device and hides the panel. If it becomes `true` again, it resumes the monitor that was open. This does not start the monitor by itself or change the Krita input. To try it without a tablet, the `--demo` simulation is still available.

Without a connection to the service, the tool uses the global setting at startup. The JSON mode with the service active reports pauses and resumes with lines that include `version` and `enabled`, without coordinates.

### Test in Krita

1. Connect the tablet over USB and open the panel without `--demo`. Open a test canvas in Krita.
2. Bring the tip close without touching. Check that the dot follows the movement and that the pressure is zero. Tilt the pen on both axes.
3. Draw with different pressures. The bar must rise and return to zero when you lift the tip. The percentage is the input pressure before the Krita curve.
4. With the pen in the air, press the buttons one at a time. **1** must light up when you press the button closest to the tip and **2** when you press the farthest one. Check which action Krita receives in each case.
5. Turn the pen around and check that "Eraser" appears. Move the pen away and verify that the coordinates disappear and the buttons turn off.
6. Return to the terminal and press Ctrl+C. The ExpressKeys and dial service stays active.

If the panel says that it is reconnecting, connect the tablet again. It retries the reading every two seconds. To see the opening error, use `wacom-deck pen` in the terminal.

### Data and assignments

The monitor opens the same USB interface as the pad in read mode. It selects the 27-byte `0x10` pen reports according to the PTH-660 descriptor. Pressure goes from 0 to 8191, position from 0 to 44800 in X and from 0 to 29600 in Y. Distance is the raw value from 0 to 63, not converted to millimeters. When valid coordinates are lost, the monitor clears the last position and sets the pressure to zero.

`wacom-deck pen --json` prints the state changes to standard output, including the coordinates. The service does not store or broadcast the strokes. The buttons are identified by code. Following the interpretation of the [Linux Wacom driver](https://github.com/torvalds/linux/blob/master/drivers/hid/wacom_wac.c), the combination of both bits is reported as code 3. This alone does not confirm that a third physical button exists.

The USB reports identify the control pressed. The action depends on how the application interprets the event. The editor identifies the right and middle clicks without assuming which physical number corresponds to each event. Emitting another shortcut from the service could duplicate the action.

## Active area

The tablet and the screen usually have different aspect ratios. The PTH-660 measures 224 × 148 mm and a 16:9 screen is longer, so using the whole tablet widens the strokes by 17%. In `wacom-deck edit`, the **Active area** page corrects this:

- **Keep the Hyprland one** is the initial option and changes nothing.
- **Keep the aspect ratio** uses the largest centered rectangle with the shape of the screen. In the example, 224 × 126 mm.
- **Use the whole tablet** takes the full surface, even if it distorts the strokes.

In **Screen** you can keep the one set in Hyprland or choose another. If the chosen one is disconnected, the Hyprland one is used. The part of the tablet left outside still works and takes the pointer to the edge of the screen.

```bash
wacom-deck area
```

It shows the area in use, the screen and whether the strokes are distorted. It needs no permissions and changes nothing. The pen panel also draws that area.

In `settings.toml` it takes this section. `area` accepts `hyprland`, `proportional` and `full`:

```toml
[tablet]
area = "proportional"
output = "auto"
```

The service applies the area when you save, when the tablet connects, when the screens change and when Hyprland reloads its configuration. It changes the `output`, `active_area_size` and `active_area_position` options of `input:tablet` at run time, without editing your files. Going back to the first option restores your values. If you stop the service, the area stays in place until you run `hyprctl reload`. Options that you have set for a specific device in Hyprland take priority over these and `wacom-deck area` does not see them.

The measurements come from the Linux driver and the tablet descriptors, because the libwacom data rounds them.

## Current configuration

The shortcut service processes the 0x11 USB pad report and discards the pen reports. The tip, pressure, tilt, side buttons and eraser follow the normal driver path to Hyprland and Krita. The virtual keyboard is limited to the ExpressKeys and the ring.

On this installation, Krita has the "Wacom Intuos Pro M" profile selected in `~/.local/share/krita/input/wacomintuosprom.profile`. The curve saved in `~/.config/kritarc` is `0,0;0.4,0.58;1,1;`. The middle point maps 40% of input pressure to 58% of output on the global curve. The selected brush can apply its own response.

To adjust the global curve now, open the [tablet settings](https://docs.krita.org/en/reference_manual/preferences/tablet_settings.html) in Configure Krita. The tablet tester lets you check the signal. To change the actions of the buttons that Krita recognizes, see the [canvas input settings](https://docs.krita.org/en/reference_manual/preferences/canvas_input_settings.html).

## Pressure test in the editor

Open `wacom-deck edit` and choose **Pen test**. The editor takes the reference from the `tabletPressureCurve` value in the initial section of `kritarc`. The end points (0, 0) and (1, 1) and an optional middle point are accepted. If the value is missing or the format differs, it says that a linear reference is being used. The temporary proposal only affects the strokes in the box.

1. Draw with low and high pressure. Check that the header says "Pen", that the input changes and that the thickness responds. If it says "Mouse · Simulation", Qt is delivering mouse events and the pointer height simulates the pressure.
2. Move the curve point and compare the stroke with **Linear** and **Reference**. The calculation by segments is approximate.
3. With the tip in the air over the box, press the button closest to the tip and the farthest one separately. Note whether Qt shows "Right" or "Middle" for each one. Compare the result with the Krita tester before assigning an action to each button.

## Saving to Krita

1. Close every Krita window. In **Pen test** press **Krita…**. If you have just closed Krita, press **Reload** to read the current settings.
2. **Apply curve** saves the proposed point for the global Krita pressure. The end points of the curve are kept. The button is disabled if the saved curve is not compatible or if the proposal is already applied.
3. The **Right click** and **Middle click** selectors show the actions of the active profile. You can choose pan canvas, color picker, pop-up palette or leave the click unassigned. **Create and activate copy** prepares a new "Wacom Deck 1", "Wacom Deck 2", etc. profile. The original profile, the tip, the keyboard and the combinations with modifiers are kept.
4. Open Krita and use a test canvas. Check the profile name in the canvas input settings, both actions and the pressure response. Clicks without modifiers also affect the mouse. Wacom Deck does not emit additional events.
5. To go back, close Krita and press **Undo** in the matching section. Each section lets you alternate between the last applied setting and the previous one. Changing profiles keeps the copy that was created.

### Format and recovery

The integration has been checked with files from the native installation of Krita 6.0.5. It uses `currentInputProfile` and `tabletPressureCurve` in `~/.config/kritarc`. It reads format 6 input profiles from `~/.local/share/krita/input/` or `/usr/share/krita/input/`. Copies are saved in the first location. `XDG_CONFIG_HOME` and `XDG_DATA_HOME` are respected. The editor rejects unknown or duplicate assignments for those clicks.

Rust checks for the user's `krita` process with `pgrep` before preparing the change and again when publishing it. Do not start Krita while saving. If the curve, the profile name or its content changed since they were read, a reload is required. Changes are published through a temporary file and a rename. The recovery copies are in `~/.config/wacom-deck/backups/krita/`. Each file has the previous value on the first line and the applied one on the second. **Undo** is enabled when the current value matches the last one applied and the previous one is compatible.

If you changed the configuration by hand from Krita, you can choose the original profile again in the canvas input settings. To recover an earlier curve, look at the points on the first line of the matching recovery file.

The format was checked against the [Krita profile manager](https://github.com/KDE/krita/blob/master/libs/ui/input/kis_input_profile_manager.cpp) and the [Krita shortcut serialization](https://github.com/KDE/krita/blob/master/libs/ui/input/kis_shortcut_configuration.cpp).
