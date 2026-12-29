# Profile editor

[Español](../05-editor.md)

Open **Wacom Deck** from the application menu or run `wacom-deck edit`. The window follows the Omarchy theme and works without the tablet connected.

![Editor for the eight Krita ExpressKeys](editor.png)

Choose the language in **Global settings → Language**.

## Create a profile for another application

1. Open the target application. In Wacom Deck select the profile you want to start from and press **+** next to the application selector. If there is a pending draft, save or discard it first.
2. Type a new name. In **Add window…** choose the class of the application. The list shows classes of open windows that have no profile yet. If no classes are available or the Hyprland query fails, you can type them separated by commas. To identify them use `wacom-deck watch` and focus the window.
3. Review the eight keys, the four modes and the profile's own settings, which have been copied. A Krita shortcut may have a different effect in another application. Fields that inherited global delays keep inheriting them.
4. Press **Create profile** or Ctrl+S. The new profile is selected and the service detects the file. **Discard** drops the draft without writing to disk. Creating a profile never replaces existing files.

The editor generates the file name from the profile name and adds a number if it is taken. If the source profile changes while you edit, reload and prepare the copy again. To edit an empty installation you need at least one starting profile. The installer includes the Krita one.

## Change an assignment

1. Choose the application in the selector on the left. The numbers match the physical keys from top to bottom. The tablet drawing highlights the key you are editing.
2. In **ExpressKeys**, type the name you want to see on the map and the application shortcut. For example, `Ctrl + Shift + Z` is saved as `KEY_LEFTCTRL`, `KEY_LEFTSHIFT` and `KEY_Z`. Linux names such as `KEY_F6` are also accepted. Shortcuts are typed as text. Key names are accepted in English and Spanish, whatever the interface language.
3. Press **Save** or Ctrl+S. The service reloads the profile and keeps the ring mode if the profile keeps its name. Focus Krita again to try the assignment.
4. If you need to change another file, save or discard the current draft first. You can move between ExpressKeys, Touch Ring and Profile without losing the changes. **Discard** returns to the last reading and **Reload** reads the files again.

## Adjust the ring

![Editing the four Touch Ring functions](editor-ring.png)

The mode order follows the physical LEDs from the bottom left, clockwise. In **Touch Ring**, select a field to see its quadrant. Type a single key per direction and a step from 1 to 72. A step of 6 requires moving six positions to trigger the key. A larger value reduces the number of actions per turn.

## Radial menu

In **Radial menu** you can assign to an ExpressKey a menu of two to eight actions that you browse with the ring or the dials. See the [menu guide](09-radial-menu.md).

## Profile and global settings

In **Profile** you can change the name, the window classes and the delays of the application. To identify a class, run `wacom-deck watch` and focus the window you want. Type the classes separated by commas. An empty delay field inherits the global one. For the pen monitor, choose the Global option to inherit its state.

**Global settings** edits the four delays in milliseconds, the state of the pen monitor and the interface language. The file is [settings.toml](../../packaging/settings.en.toml). A profile with its own value keeps using it. The monitor settings do not change the Krita pressure.

## Active area

**Active area** sets which part of the tablet maps to the screen. **Keep the aspect ratio** prevents distorted strokes. The drawing shows the surface in use and the distortion, if any, appears below. The page shares its file with **Global settings** and applies when you save. See the [pen guide](04-pen.md#active-area).

## Pen test

![Comparison of two curves with a simulated stroke in the light theme](editor-pressure.png)

Draw in the box on the right and drag the point on the left to see how the thickness of the same stroke changes. Moving the point up increases the output for that pressure. **Linear** makes input and output equal. **Reference** restores the initial point. **Clear strokes** keeps the test curve.

The header says whether Qt receives the pen or the mouse. With the mouse, drag upwards to simulate more pressure. The percentages show the last sample. The test keeps up to 4096 recent samples in memory and discards them when you leave the tab. It works independently of the USB monitor.

The reference comes from the global curve saved in Krita when its format is compatible. The colored line is the proposal and the thin line keeps the reference. The simulation joins the points with straight lines. The result with a Krita brush may differ. [Details and physical test](04-pen.md#pressure-test-in-the-editor).

## Save the pen changes to Krita

Press **Krita…** in the pen test. Pressure and buttons have separate save and restore controls. Close Krita before using them. If Krita was open when you started the editor, press **Reload** and check the proposal before applying it.

![Krita settings, with the curve and both click selectors](editor-krita.png)

**Apply curve** updates the global Krita sensitivity. **Create and activate copy** selects a new input profile with the chosen actions. **Undo** restores the last value of the matching section. The [pen guide](04-pen.md#saving-to-krita) explains the relationship with the mouse, the files and the recovery.

## Saving and recovery

The editor prepares the changes in a temporary file and Rust validates the set with the same reader the service uses. It checks key codes, delays, the four modes, classes and duplicate names. If the file changed externally, saving is cancelled. Keep a copy of your proposal before discarding the draft and reloading.

Before replacing an existing file a copy is saved in `~/.config/wacom-deck/backups/` with a time prefix. If you customized `XDG_CONFIG_HOME`, look for `wacom-deck/backups/` inside that folder. To restore, keep the current file first and copy the content of the chosen version into the matching file. Check the result with `wacom-deck profiles`.

The editor keeps the comments and the unchanged fields of the templates. With unconventional TOML syntax, such as inline tables or multiline values, it may reject the edit if it cannot reproduce the result without loss. It does not write through symbolic links.

## Checks and scope

- `bash tests/editor.sh` works in a temporary folder. It checks reading the pressure reference, creation, copies, external changes, inheritance and the rejection of invalid paths, unknown keys and duplicate classes.
- `tests/qml/tst_editor.qml` checks editing with the keyboard, the selection of the new profile, discarding and the pressure test.
- `bash tests/krita.sh` verifies saving and restoring in temporary files. It simulates the lock when Krita is open and an external change.
- The interface has been tested off screen. The actions of both physical buttons and the result of the curve on a Krita canvas still have to be confirmed.
