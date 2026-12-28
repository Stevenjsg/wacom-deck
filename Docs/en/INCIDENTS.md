# Wacom Deck incidents

[Español](../INCIDENCIAS.md)

Record each problem with a consecutive identifier, the local Madrid date in YYYY-MM-DD format and a title. Include the status, the symptom, the impact and how to check the solution. Add dated updates to the same entry and keep the history when closing it. Link the changes from the [changelog](CHANGELOG.md). Write the entry in both languages.

<a id="inc-028"></a>
## 2026-12-28 — INC-028 · The pen monitor received changes late and could fail to close

**Closed.** It was found while testing `wacom-deck pen` with a simulated service. Nobody has reported it.

The monitor passes the state of the service to `jq` through a pipe. The copy used `splice`, a kernel operation that locks the pipe while waiting for the next message. `jq` could not read the one that had already arrived, and did not finish when stopped either.

**Impact.** When opened, paused or resumed from the settings, the monitor could wait until the service sent another state, for example on touching a key. When closing because of an error, it could hang. It depends on when each message arrives. Shortcuts and drawing are not affected.

**Solution.** The state is copied with normal reads and writes.

**Check.** `cargo test -p wacom-deck pen` hung before the change and now finishes. With the tablet, open `wacom-deck pen` without touching the keys and turn the pen off and on in the settings. The notice must appear at once.

**2026-12-28 — Closed.** The user confirmed that it works on the PTH-660 over USB with the installed version. In their screenshot, the monitor is paused and becomes active again when the setting changes. On unplugging the cable it ends with `Input/output error (os error 5)` and returns to the terminal.

<a id="inc-027"></a>
## 2026-12-28 — INC-027 · A classic profile with wrong types showed an internal error

**Closed.** It was found while extending the validation tests. Nobody has reported it.

In a profile without `format`, writing `buttons` or `ring` as something other than a table, such as `ring = 3`, produced a Python traceback instead of the usual message. The profile was rejected anyway and the service kept the previous one.

**Solution.** The types are checked before counting the controls. The message names the field and what is expected.

**Check.** `cargo test -p wacom-deck-core --test profiles` verifies the exact message for each wrong type.

<a id="inc-026"></a>
## 2026-12-28 — INC-026 · The editor could lose a comment containing quotes

**Closed.** It was found while extending the editor tests. Nobody has reported it.

When changing a value whose comment contains quotes, such as `name = "Cut"  # my "own" note`, the editor deleted the whole comment. The value was saved correctly and the previous copy keeps the text.

**Solution.** The comment starts at the first `#` that leaves valid TOML before it. Any `#` that is part of a name is still respected.

**Check.** `bash tests/editor.sh` compares the whole file after editing one line, also with Windows line endings and without a final newline.

<a id="inc-025"></a>
## 2026-12-28 — INC-025 · A wrong public checksum was detected after pushing the tag

**Closed.** It was found while extending the publishing tests. It did not happen in any release.

`packaging/publish.sh` checked `SHA256SUMS.public` after sending `main` and the tag to GitHub. If the file was missing or outdated, a public tag was left without a release. On the next attempt the script answered that the version was already published.

**Solution.** All the checksums are verified before pushing anything.

**Check.** `bash tests/publish.sh` alters and deletes that file, and verifies that the simulated GitHub does not change.

<a id="inc-024"></a>
## 2026-12-28 — INC-024 · On the PTH-460 a held key simulated contact on the ring

**Fixed, not checked on the tablet.** It was found while writing tests for evdev reading and reviewing `wacom_wac.c` from Linux 7.3. Nobody has reported it. It does not affect the PTH-660 or the PTH-860, which use direct reports.

When the finger leaves the ring, the kernel sends position 0. The only sign that there is no contact is `ABS_MISC`, which stays active while any key is held. The reader took that 0 for a finger at the left end.

**Impact.** With a key held, placing or lifting the finger near that end sent turn shortcuts. Opening the radial menu and releasing the key without touching the ring ran the action on the left. The output of this model is disabled by default.

**Solution.** With a key or the center held, position 0 does not count as contact. In exchange, turning past that point with a key held loses the accumulated travel and may miss a step.

**Check.** `cargo test -p wacom-deck-core input` reproduces the kernel sequence. With a PTH-460, hold a key, turn near the left end and lift the finger. `wacom-deck watch` must not show a position change when lifting it.

<a id="inc-023"></a>
## 2026-12-27 — INC-023 · The PTH-660 turns off over Bluetooth even while in use

**Open, with three causes identified.** The user reports that the tablet turns off during use. The log shows two interruptions on December 27, at 23:31:22 and 23:42:19, after 12 min 44 s and 9 min 29 s of connection according to the kernel. The first one matches the reconnection requested to apply the udev rule and may have been manual. The battery was at 100% at 23:47.

The [Wacom help](https://101.wacom.com/UserHelp/en/Wireless_Bluetooth-IntuosPro_Full.htm) says that over Bluetooth the device turns off if the pen is inactive for 15 minutes. The "Wireless timeout" option of its driver disables it. Using only the ring or the keys could count as inactivity, but the observed times are shorter. No documented way of changing that option from Linux is known, and no reports are written to the tablet to try it.

**Check.** When the Bluetooth connection is lost, the service logs the duration, the time since the last report, the last use of the pen and the pad, and the battery. Run `journalctl --user -u wacom-deck.service -g "Bluetooth interrupted"` ("Bluetooth interrumpido" with the service in Spanish). About 15 minutes without the pen point to the timer. An interruption with recent activity points to the radio, the battery or the firmware. To learn the reason received by BlueZ, leave `gdbus monitor --system --dest org.bluez` open and look for the `Disconnected` signal.

**2026-12-27 — Interruption captured at 23:56:21.** BlueZ reported `org.bluez.Reason.Remote`: the tablet started the disconnection, it was not a signal loss. It had been connected for 13 min 29 s and 14 s without sending reports, with the pen in proximity in the last one and the battery at 100%. It does not match 15 minutes without the pen. The user still has to confirm whether they turned it off by hand.

**2026-12-28 — Two interruptions in a row on reconnection.** The first, at 00:18:03, came 25 s after installing the udev rule, when the user was asked to turn the tablet off and on. It had not sent reports for 3 min 12 s and was still connected, so that inactivity time is not enough to turn it off. It came back at 00:18:19 and was interrupted again at 00:18:36, without having sent any report. It returned at 00:18:49. The battery was at 100%. The user confirmed later that they turned the tablet off both times.

**2026-12-28 — Turned off without being touched.** The user reports that the tablet also turned off right away without touching it or bringing the pen close, without giving the time. The 23:56:21 interruption, after 14 s without reports, matches that description. After 00:18:49 there is no interruption on record and at 00:25 it was still connected. If it seems off again, check with `wacom-deck status` whether it keeps the connection, to tell a real shutdown from dimmed lights.

**2026-12-28 — Interruption during use at 00:38:38.** The user relates it to opening the editor, but the editor window started at 00:39:12, with the tablet already disconnected, and the editor does not access it. It had been connected for 20 min, the last report, the pen and the pad were less than a second old and the battery was at 100%. It is the first recorded interruption with simultaneous use. It rules out inactivity in this case. There are no kernel or BlueZ errors. It came back at 00:39:42. The reason for the disconnection was not captured. Wacom says that the [power button](https://101.wacom.com/UserHelp/en/Features_IntuosPro2.htm) turns the tablet off when held for two seconds, so an accidental press still has to be ruled out. For the next interruption a read-only watcher was left running that records the BlueZ reason and the last changes of the pen and the pad.

**2026-12-28 — Probable cause: holding the ring center.** In the 00:41:48 interruption the center appears pressed from 00:41:45.657 and is never released. The last report is from 00:41:48.672, 3.0 s later, and BlueZ receives `org.bluez.Reason.Remote` at 00:41:48.880. There were no gaps longer than 0.2 s and the battery was at 100%. Wacom says that holding that button for [three seconds](https://101.wacom.com/UserHelp/en/Features_IntuosPro2.htm) starts pairing, which forces the tablet to close the connection. The 00:38:38 interruption is compatible, because the pad was in use, but which control it was is not recorded. The 23:56:21 one, after 14 s without reports, is not explained. Wacom Deck contributes to the problem: it suggests holding the center to see the map and does not warn about the limit. It still has to be repeated on purpose, and the tablet used without holding the center.

**2026-12-28 — Repeated at 00:43:04.** After reconnecting at 00:42:53, the center was pressed at 00:43:00.909, without the pen or other controls, and there is no record of a release. The tablet closed the connection 3.25 s later, compared with 3.22 s in the previous capture, again with `Reason.Remote`. It still has to be used for a while without holding the center to check that there is no other cause.

**2026-12-28 — Interruption without any report at 00:44:26.** The tablet connected at 00:44:08.979 and closed the connection 17.3 s later (`Reason.Remote`) without having sent any data. The center does not appear pressed, so that gesture does not explain every interruption. It is similar to the one at 00:18:36, about 16 s after connecting and also without reports, and to the one at 23:56:21, 14.2 s after the last report. The user attributed the 00:18:36 one to a manual shutdown. It is not known whether they turned the tablet off in this case. If they did not, check whether it disconnects when left unused shortly after turning it on. A period of 3 min 12 s without reports before 00:18:03 did not cause the interruption by itself.

**2026-12-28 — Notice to release the center.** Over Bluetooth, holding the center no longer opens the map and shows a notice before the disconnection. It only avoids interruptions of that type. The user believes that the tablet also turns off if it receives no signal after being turned on or connected. That matches the 00:44:26 interruption and still has to be checked. Installation and testing on the tablet are pending.

**2026-12-28 — It turns itself off if it is not used after connecting.** The user turned it on and did not touch it. It connected at 00:48:41.622 and closed the connection at 00:48:58.791, 17.2 s later and without sending any report. At 00:44:26 it took 17.3 s. The user confirms that it turned off by itself. Two causes are identified: holding the center for about 3.2 s and no use in the first 17 s. It still has to be checked that bringing the pen close on connection avoids it. The 23:56:21 interruption, 14.2 s after the last report, is still unexplained.

**2026-12-28 — Stable connection when used right away.** At 00:52:26 the tablet connected and sent the first report 2 s later. At 01:08 it was still connected, without interruptions. This supports that initial use avoids the 17 s shutdown. It is a single session, so the incident stays open.

**2026-12-28 — Shutdown after 15 minutes without use.** The same session ended at 01:22:57, after 30 min 29 s. The last pen report was at 01:07:57, 14 min 59 s earlier, and the pad had been idle for 15 min 0 s. BlueZ received `Reason.Remote` and the battery was at 98%. It matches the 15-minute timer documented by Wacom, so it is the expected behavior of the tablet and not a failure. It is the third cause identified. Turning it on again and using it is enough. The 23:56:21 interruption is still unexplained.

<a id="inc-022"></a>
## 2026-12-27 — INC-022 · The Bluetooth ring changes the LED but does not control Krita

**Solved on the PTH-660.** The user saw the LED change, but turning did not change the brush and switching functions did not work. The service had the Rust keyboard and the tablet connected. The output had not been authorized for the specific model and transport. Observation makes it possible to calculate the mode, but blocks sending the keys to Krita. The LED depends on the hardware and is no use for checking the output.

The `enable-PTH-660-bluetooth` user marker was created and the service was restarted. The user confirmed on the canvas that turning changes the brush size, that Zoom appears when the center is pressed and released and that turning controls the zoom. There is a test of Bluetooth reports with repeated center presses during a single physical press and turns in both directions. Rotation and layers still have to be verified on hardware. See [Bluetooth](07-bluetooth.md).

**2026-12-27 — Reopened.** A later note from the user says that the center does not switch functions. No failure was found in the reader or the engine, and the mode change tests pass. The kernel advances the LED with each center press, also if it lasts 500 ms or more or if Krita does not have the focus. Wacom Deck only switches functions with a short press and an active profile. On reconnection, the service keeps the mode even if the LED resets. Over Bluetooth the LED may not match the active function. The test still has to be repeated with `wacom-deck watch` open, noting how long the press lasts.

**2026-12-27 — Reproduced in a capture.** Between 23:52:33 and 23:52:46, four presses of 105 to 130 ms went through the four modes. From 23:54:39, the next 17 presses lasted between 1080 and 1103 ms according to the reports, and the three before the service restart did not switch modes. Such a constant duration suggests that the release arrives late. Above the 500 ms of `ring.hold_ms`, Wacom Deck reads it as a request for the map. The complete reports still have to be captured to know what causes the delay.

**2026-12-27 — Temporary solution.** At the user's suggestion `[bluetooth] hold_ms` is added, with a factory value of 1300 ms, replacing `ring.hold_ms` only over Bluetooth. A test reproduces the durations of 105, 1080 and 1103 ms and switches modes in all three. In exchange, showing the map with the center takes 1.3 s. It still has to be confirmed on the tablet.

**2026-12-28 — Cause located with btmon.** The seven presses captured with the pen close repeat the same sequence. On receiving the press, the kernel sends the 0x82 report to change the LED in less than 1 ms. When sending data, Linux also takes the link out of its low-power mode (`Exit Sniff`). The tablet confirms the command and stops transmitting until the link returns to that mode, a little over a second later. The gap lasts between 1035 and 1062 ms, also affects the pen, and the reports of that interval do not arrive afterwards. Outside the gaps a report arrives every 11 ms. It is not radio latency and a debounce filter does not fix it. It still has to be checked that it disappears when the automatic LED change is prevented.

**2026-12-28 — Solution verified on the tablet.** With the automatic LED advance disabled by hand, the user repeated the 45 s test. The 36 presses were received correctly: 15 with the pen away (35 to 169 ms) and 21 with the pen close (79 to 158 ms). The longest gap with the pen close went down from about 1060 ms to 20 ms. The previous run gave 26 out of 26. The same change was added to the udev rule, only for the Bluetooth models, and the factory delay of `[bluetooth] hold_ms` goes down to 500 ms. In exchange, the LED stays fixed over Bluetooth. The incident closes once the installed rule is confirmed after reconnecting.

**2026-12-28 — Solved.** With the rule installed and the tablet reconnected at 00:18:49, LEDs 2, 3 and 4 show `[none]` without manual intervention and the first one stays on. It is the same state in which the 36 correct presses were measured. Rotation and layers still need a physical test.

<a id="inc-021"></a>
## 2026-12-27 — INC-021 · The ExpressKeys map does not appear over Bluetooth

**Initial diagnosis.** The missing map was reported. During the first diagnosis Linux did not see the tablet. After reconnecting it, the service opened the pad. The candidate supports pressing ExpressKeys and holding the center. The Bluetooth reader always delivers a contact mask of zero. Resting a finger without pressing does not start the profile delay.

**Check.** Focus Krita and tell apart contact without pressure, the pressed key and the center held for more than 500 ms. The synthetic Rust and QML tests verify the map on press and center in read only, and hiding it on release or disconnection.

**2026-12-27 — Fix installed, physical verification pending.** In the 175 reports observed by the user, byte 283 alternated between 00, 04 and 01 while byte 282 stayed at zero. Byte 283 is used as the contact mask with the same bit order as over USB. Only byte 282 identifies ExpressKeys presses. The engine applies the configured time and cancels the notice when the finger is lifted. The capture times were reproduced in tests, with a 700 ms delay and no shortcuts. The record does not include a physical press that confirms the key order.

Restart `wacom-deck.service`, focus the Krita canvas and check that the map appears when a finger rests for one second without pressing, that the right key is highlighted and that it hides when the finger is lifted.

**2026-12-27 — Solved.** The user confirmed that the ExpressKeys map appears again over Bluetooth when resting a finger. The ring output was investigated separately in [INC-022](#inc-022).

<a id="inc-020"></a>
## 2026-12-27 — INC-020 · The PTH-660 is detected over Bluetooth but the service cannot read it

**Initial diagnosis.** The system identifies the PTH-660 over Bluetooth (056a:0360) and its descriptor includes reports 0x80 and 0x81. The service logs a permission error when opening hidraw. The rule installed in /etc/udev/rules.d only includes the PTH-660 over USB. The project rule includes the correct Bluetooth ID and passes `udevadm verify`.

**2026-12-27 — Permissions solved.** After installing the updated rule and reconnecting the tablet, the wacom-deck.service log recorded "Pad conectado · PTH-660 · bluetooth". Opening works in read only. The map problem is followed in [INC-021](#inc-021).

<a id="inc-019"></a>
## 2026-12-27 — INC-019 · Publishing on GitHub without a connection

**2026-12-27.** At first the repository did not exist and the gh client could not connect to api.github.com. Later the existence of the public repository was verified, the remote was configured and the ignore file of the initial commit was added. The first write returned 403 because the connector only had access to a selection of repositories. The local package works independently. The published content and the pre-release still have to be verified.

**2026-12-27 — Code published.** After granting access to the connector, the phases were published on [main](https://github.com/Stevenjsg/wacom-deck) with the initial commit intact. The 85 files of [a772302](https://github.com/Stevenjsg/wacom-deck/commit/a772302efb6eb088428bcf710808d2159c29382a) match the candidate. The write access of the connector is solved. The [pre-release](08-release.md#publish-a-version) is pending because the connector has no operations for tags and Releases and the terminal does not resolve the GitHub domains.

**2026-12-28 — Solved.** Candidate 1.0.0-rc.1 is listed as a pre-release on GitHub Releases. The publishing script now supports later versions.

<a id="inc-018"></a>
## 2026-12-27 — INC-018 · The terminal shows the original modes when a dial is reassigned

**Fixed.** The `show` command went through every mode of the profile and ignored the specific assignments. Now it asks for the same assigned mode as the engine for each position of each dial. The `tests/models.sh` test verifies that the first position of the second dial calls the fourth profile action. Null values are also no longer shown in `watch` when the model has no ring.

<a id="inc-017"></a>
## 2026-12-23 — INC-017 · The panel starts before Wayland is available

**Status** — Reproduced in the login logs.

**2026-12-27 — Phase 5.1.** The launcher waits for the socket given by WAYLAND_DISPLAY and queries the systemd environment again during startup. To be verified at the next login.

On December 22 and 23, in four startups, Quickshell reported `Failed to create wl_display` when starting `wacom-deck-panel.service`. The first process ended and systemd launched it again after five seconds. Then `Configuration Loaded` appeared. The panel takes longer to become available and leaves crash reports. These entries happened when the session started and do not prove the cause of [INC-016](#inc-016).

**Check** — Review `journalctl --user -b -u wacom-deck-panel.service`. Test that the panel waits until the session has a valid Wayland socket and that it loads the first time without hard-coding the display name or adding an unconditional wait.

<a id="inc-016"></a>
## 2026-12-23 — INC-016 · The previews fail in Krita after resuming from suspend

**Status** — Reported by the user after several hours of drawing. Not reproduced yet.

**2026-12-27 — Phase 5.1.** A recovery measure was added without attributing the failure to a confirmed cause. The service readers compare the boot and activity clocks. After a suspend longer than half a second the descriptors are renewed, the keys are released and the focus is queried again. The panel recreates the surface when it receives a valid state again. A clock jump and the recovery of the map with the same profile were tested. The physical suspend test is pending.

The user saw the failure on December 22 and recovered the previews by closing and reopening Krita. It is not known whether contact detection, profile selection or the on-screen presentation failed. The log for the 22nd does not show a suspend and resume transition that can be related to the symptom. The development environment cannot query the session socket either because of [INC-005](#inc-005).

**Hypothesis** — The service queries the active window when it connects to Hyprland and then follows events. If a focus change is lost while the connection stays open, it may keep another class. The panel may also lose its surface when the display changes. Reopening Krita involves a focus change and does not identify the origin by itself.

**Reproduction test** — Start observing before suspending, to look at what happened without changing the Krita focus during the failure. The output is limited to the pad state and the profile, without titles or strokes.

```bash
wacom-deck watch --json | jq --unbuffered -c '{
  time: (now | todateiso8601), connected, hyprland, focus_id, profile,
  contacts: [.buttons[] | select(.touched) | .number], map_visible, mode
}'
```

With Krita focused, rest a finger for more than one second, lift it and switch modes. Repeat after resuming and unlocking. Verify separately whether the shortcuts still work. The time is shown in UTC.

| State observed during the test | What to review |
| --- | --- |
| `connected` is false | Check the connection, the USB reader and the permissions. The report reader at that time did not accept Bluetooth. |
| `hyprland` is false or the profile is missing with Krita focused | Review the reconnection and the active window class. |
| The profile is correct and contacts are missing | Review the reading of the pad reports. |
| There is continuous contact but `map_visible` stays false | Review the configured contact time and whether focus changes interrupt it. |
| `map_visible` becomes true and the map does not appear | Review the panel socket and the Quickshell target display. |

**Recovery without closing the drawing** — Try changing windows and returning to Krita. If the service is sending the map and it is still not visible, try `systemctl --user restart wacom-deck-panel.service`. This command only restarts the panel. If the failure was reproduced, also note whether only the display turned off or the computer was suspended, and the type of tablet connection.

<a id="inc-015"></a>
## 2026-12-21 — INC-015 · The selector could keep the previous profile after creating another

**Status** — Fixed on 2026-12-21 during the phase 5 tests.

When creating a profile whose index was outside the previous list, the selector kept showing the source application. The index was loaded before updating the list. The editor now loads the list first and selects by file. The use of `flatMap`, which prevented getting the window classes in the installed QML environment, was also replaced.

**Check** — `test_newProfile` checks the class filter and that the correct name and file are shown. Quickshell created and selected Inkscape with a simulated window list and temporary profiles.

<a id="inc-014"></a>
## 2026-12-21 — INC-014 · Unreadable text in the editor drop-downs with a light theme

**Status** — Fixed on 2026-12-21. Verified off screen with Lupine and Matte Black.

The user confirmed that the changes are saved and showed a screenshot with "Krita" in white on a light background. The highlighted option of Qt Basic combined the text meant for the accent color with a light background. The application and pen monitor selectors now use the theme text on a background tinted with the accent color.

**Check** — Change the theme with the drop-down open and check the normal and highlighted rows. The `test_openMenusFollowTheme` test covers the application, profile and global settings selectors.

<a id="inc-013"></a>
## 2026-12-21 — INC-013 · The Touch Ring notice started in the opposite quadrant

**Status** — Closed on 2026-12-21 after the user's confirmation.

The notice placed mode 1 at the top right. The user confirmed that on the PTH-660 it starts at the bottom left and advances clockwise. The indicator marks were rotated 180° without changing the numbering, the shortcuts or the physical selector.

**Check** — The four preview screenshots were reviewed and a QML test was added that verifies the coordinates of the active marks in each mode. The installed file is up to date. Restarting the panel from the development environment is still limited by [INC-005](#inc-005).

**2026-12-21 — Validation.** The user confirmed that the corrected orientation of the notice matches the layout of the tablet LEDs.

<a id="inc-012"></a>
## 2026-12-21 — INC-012 · PTH-660 LED selector in read-only mode

**Status** — To be checked in the graphical session.

The system exposes the four LEDs. `wacom-deck led` detected LED 1 of 4 and read-only access to `wacom_led/status_led0_select` in the development environment. The brightness values were 255, 0, 0 and 0. The permissions were not changed. The service can correct the LED when the center is released if it has write access. Without it, a long press may leave the LED on a different mode from the panel.

**Check** — Follow the [phase 4 tests](03-development.md#phase-4-tests) and record whether the LED matches the notice and the next turn. The automated test uses a simulated selector.

<a id="inc-011"></a>
## 2026-12-20 — INC-011 · A title change in the active window resets the engine

**Status** — Fixed in the code on 2026-12-21. To be verified in the graphical session.

`hypr::events` sends `Message::Focus` with each `activewindow>>` line, and `Engine::focus` always calls `reset`, even if the class does not change. Hyprland also emits `activewindow` when the title of the focused window changes. Krita changes the title when an unsaved document is modified or when moving from one document to another. The event stream could not be observed from the development environment.

**Impact** — In "Rust keyboard" mode, a title change while an ExpressKey is held releases its keys. For example, Ctrl or Shift are released on the first stroke in a new document. It also hides the map, cancels the long center press and discards the accumulated ring turn.

**Proposal** — Read `activewindowv2>>ADDRESS` and reset only if the window address or the class changes. This keeps the expected reset when moving to a dialog of the same class. Add a test with a repeated title event without an address change.

**2026-12-21 — Fix.** Class and address are combined to tell a title update from a window change. A regression test keeps Ctrl and a partial turn during a simulated title change and releases Ctrl only once when moving to a Krita dialog.

**Check** — With the Rust keyboard active, open a new document in Krita, hold button 6 (Ctrl) and draw a stroke. Check that Ctrl stays active when the title changes. Move to another window to verify that Ctrl is released. The button mask in `watch` only shows the physical press.

<a id="inc-010"></a>
## 2026-12-20 — INC-010 · Physical validation of the pen monitor

**Status** — Closed on 2026-12-21 after the user's physical test.

The development environment can read the USB descriptor in sysfs, but opening `/dev/hidraw0` returns "No such file or directory". It does not give access to the compositor either. Decoding was verified with synthetic reports and the panel with simulated data off screen. Live reading, the physical mapping of the buttons and the behavior over the canvas still have to be confirmed.

**2026-12-20 — First test in the terminal.** The user reports that `wacom-deck pen` seems to work well. The panel over the canvas, the response of the pressure and the eraser, and which code corresponds to each side button still have to be checked.

**2026-12-21 — Panel and side buttons.** The user confirmed that the panel is displayed correctly and that the indicators respond to the pen buttons. The screenshot shows the idle panel with "Bring the pen closer" and 0% pressure.

**2026-12-21 — Final validation.** The user confirmed that the bar rises with the pressure, that "Eraser" appears when the pen is turned around and that button 1 is the closest to the tip. Button 2 is the farthest. The [Krita test](04-pen.md#test-in-krita) records this mapping for future checks.

<a id="inc-009"></a>
## 2026-12-20 — INC-009 · Activating the native keyboard in the graphical session

**Status** — Closed on 2026-12-20. The user confirmed that it works. The wacom-deckd log recorded the start in "Rust keyboard" mode at 20:58:56 and the native marker is present.

Running `wacom-deck output rust` stopped when trying to reload systemd because of the user bus restriction described in [INC-005](#inc-005). The development environment does not expose /dev/uinput or the hidraw nodes either. It was checked that the Python keyboard was still present and that the native output marker was not created.

**Regression tests** — After updating the service, check the shortcuts, the dial and the pen response according to the [transition guide](03-development.md#transition-from-python). The simulation covers the switch, the return to Python and the recovery after a startup failure.

<a id="inc-008"></a>
## 2026-12-20 — INC-008 · Qt warning when registering the application identifier

**Status** — Under observation. No visible impact on the preview or the pen panel.

**2026-12-21 — Pen panel.** The `pen.qml` log shows the same warning after `Configuration Loaded`. The user confirmed that the panel is displayed and detects the side buttons.

The Quickshell logs from 20:22 and 20:23 show that both `preview.qml` and `shell.qml` loaded their configuration. Then Qt received the `Connection already associated with an application ID` warning when trying to register the connection with the portal. The user confirmed that the preview is displayed correctly. The systemd log confirms that both units started.

The [discussion about registration in xdg-desktop-portal](https://github.com/flatpak/xdg-desktop-portal/issues/1612) describes the same warning. The message alone does not identify which component registered the connection first. The Qt diagnostics are kept. If the panel stops appearing, check the state of both units and the errors after loading.

<a id="inc-007"></a>
## 2026-12-20 — INC-007 · The Wayland layer needs verification on the desktop

**Status** — Closed on 2026-12-20. The user confirmed in their session that the map appears only in Krita when a physical ExpressKey is touched and disappears when the finger is lifted.

Qt could render the contact and press map off screen. Quickshell needs the Wayland backend to create PanelWindow, which qmllint marks as not creatable in its static metadata. The development environment cannot start the unit on the user bus either, according to [INC-005](#inc-005).

**Additional checks** — Changing monitors and using the pen during the overlay remain as regression tests.

<a id="inc-006"></a>
## 2026-12-20 — INC-006 · Repeated consecutive lines in watch

**Status** — Closed on 2026-12-20. The user confirmed the fix in their session after the tests with a simulated stream.

The text view represented the contact and the press of an ExpressKey in the same way. It did not show the change of the center field either. The symptom was reproduced with different JSON states that produced the same line.

**Solution** — Compare the text with the last line shown. The test covers contact, press, release, change of the center button and return to a previous state. The JSON output keeps every change. Checking the physical session from the development environment is still limited by [INC-005](#inc-005).

<a id="inc-005"></a>
## 2026-12-20 — INC-005 · The development environment blocks Unix sockets

**Status** — The user confirmed receiving watch messages in their session on 2026-12-20. The restriction of the development environment persists. USB reconnection and focus change still have to be verified.

The environment returns EPERM when creating or connecting Unix sockets, including the user bus. The verification with systemd-analyze could not be completed either. The startup link was checked with `systemctl --user --root=/ is-enabled wacom-deck.service`, which answered `enabled`. This does not verify that the process is active.

**2026-12-21 — Phase 4 activation.** The binaries and the QML files are installed. The user bus rejected the restart of both units from the development environment. To activate the update, run `systemctl --user restart wacom-deck.service wacom-deck-panel.service` in the graphical session.

**2026-12-21 — ExpressKeys delay.** The updated binaries were installed. The user bus rejected the restart from the development environment. To activate the one-second delay just run `systemctl --user restart wacom-deck.service` in the graphical session.

**2026-12-21 — Activation of the automatic reload.** The user bus rejected the restart after installing the Rust and QML changes. To load this version, run `systemctl --user restart wacom-deck.service wacom-deck-panel.service` once from the graphical session. Later changes to settings and profiles are reloaded on save. The watcher was checked with temporary files.

**2026-12-21 — Confirmation of the settings.** The user confirmed that it works after the update. The Krita profile shows the 700 ms chosen in the global configuration. The bus restriction is still limited to the development environment.

**Expected closing** — Start the unit in the graphical session, run [watch](../../README.md#user-service) and verify the change to Krita, the return to the terminal, the pad contacts and the USB reconnection. Check the output of `status --json`.

<a id="inc-004"></a>
## 2026-12-20 — INC-004 · The USB monitor needed sudo

**Status** — Closed on 2026-12-20.

The user confirmed that the monitor works with elevated privileges. The Krita rule covers the pad events and uinput. The hidraw node of interface 00 lacked the uaccess tag.

[70-wacom-deck.rules](../../packaging/udev/70-wacom-deck.rules) was added. The validation with udevadm verify was successful. In udevadm test it applied to hidraw0 and excluded hidraw1 and hidraw2. The node numbers may change after reconnecting.

**2026-12-20 — Verification of user access.** The user confirms that it works after the permission change. The installed rule matches the one in the repository. Interface 00 has the uaccess tag and 02 is excluded.

<a id="inc-003"></a>
## 2026-12-20 — INC-003 · The development environment does not expose the hidraw node

**Status** — Physical test confirmed by the user on 2026-12-20 with sudo. The isolation of the development environment persists. User access is followed in [INC-004](#inc-004).

The descriptor of the 056a:0357 USB pad could be read in sysfs. The monitor selected hidraw0, but opening `/dev/hidraw0` returned ENOENT. `/dev/input/event6` is not visible in this environment either. The permissions and the device rules were not changed.

**Impact** — The simulated reports cover contact and turning. The real events, the physical key order and the turn direction still have to be verified.

**Expected closing** — Run the [monitor test](../../README.md#test-the-sensors-and-the-touch-ring) in the session with access to the device and record the result.

<a id="inc-001"></a>
## 2026-12-20 — INC-001 · Cargo could not access crates.io

**Status** — Open with a temporary solution.

When running `cargo search toml --limit 1`, Cargo could not resolve `index.crates.io`. The environment had no local copies of Serde and toml either.

**Impact** — Loading and reloading profiles needs Python 3.11 or later. The `crates/core/src/decode.py` adapter uses tomllib to read the files. Event processing stays in Rust.

**Expected closing** — When Cargo has the dependencies available, replace the adapter with Serde and toml. Check loading and the rejection of invalid profiles, run the tests and verify that the CLI accepts the profiles without Python.

<a id="inc-002"></a>
## 2026-12-20 — INC-002 · The Hyprland device query did not return valid JSON

**Status** — To be verified.

During the initial diagnosis, the JSON reader failed when processing the output of `hyprctl -j devices`. The cause was not confirmed.

**Impact** — The pad was identified through `/proc/bus/input/devices`. The `wacom-deck devices` command works with that source. The observed failure does not say whether active window detection works.

**Expected closing** — Repeat the query inside a Hyprland session, review the error output and the return code and check that the answer contains valid JSON.

**2026-12-20 — Focus check.** From the development environment, `hyprctl activewindow -j` returned `Couldn't set socket timeout (2)`. The query still has to be checked in the graphical session, and the handling of a lost connection tested.

**2026-12-20 — IPC integration.** The service listens to the focus events and queries the initial window directly through the socket. The tests with fragmented events, a title with commas, an empty window and disconnection passed. Checking the real session depends on [INC-005](#inc-005).
