# Wacom Deck changelog

[Español](../CHANGELOG.md)

After each request to the project, add an entry at the top, even if there was only analysis or decisions. Use the local Madrid date in YYYY-MM-DD format and a short title. Summarize the result, the checks and anything pending. Link the related [incidents](INCIDENTS.md). Write the entry in both languages.

## 2026-12-29 — Active area of the tablet

The editor has an [Active area](04-pen.md#active-area) page to make the tablet keep the aspect ratio of the screen or use the whole surface. The service calculates the area for each model and applies it in Hyprland without editing its files. It is off by default and can restore the previous values. The `wacom-deck area` command says whether the strokes are distorted and the pen panel draws the area. The catalog includes the measurements of each tablet. The user's configuration was already correct: 224 × 126 mm for their 16:9 screen. The Rust tests in both languages, the Qt ones and the nine scripts passed, with a simulated Hyprland. The user installed it and tested it in Krita: with the whole tablet a circle came out 18% wider and, back to the Hyprland values, it came out round. Testing it with another screen is pending. It is not included in rc.4.

A Blender profile was also created on the user's computer. It is not part of the repository.

## 2026-12-28 — Updated Spanish screenshots

The Spanish screenshots of the editor, the map and the pen panel now show the current interface, with the choice of action per key and the "Krita…" button. They were drawn in the same way as the English ones, with the same sample data. Only the documentation changes.

## 2026-12-28 — English screenshots in the guides

The English guides now show the English interface: editor, ring, radial menu, pen test, Krita settings and pen panel. The images were drawn off screen with the real components and sample data. The Spanish screenshots of the editor are from an earlier version and do not show the choice of action per key. Only the documentation changes.

## 2026-12-28 — Comparison of the tablet with the catalog

`wacom-deck devices` says whether the buttons, rings and dials that Linux declares [match the catalog](06-models.md) and where to report a difference. It needs no permissions and does not change the shortcuts. The catalog matches captures of a real PTK670 and a real CTL-4100 from the linuxwacom community. There was no capture of the PTH-460. That confirms the number of controls, not the turn direction or the shortcut output. 139 Rust tests in each language, 46 Qt checks and nine scripts passed. The user checked it with their PTH-660 over USB: 9 buttons, one ring and a match with the catalog. It was installed on their computer. It is not included in rc.4.

## 2026-12-28 — References, licenses and Wacom samples

The Wacom samples for Linux were reviewed and compared with the evdev reader. No code was copied. The Wayland tablet protocol cannot replace direct reading: Hyprland 0.57.2 does not forward the ring, and the protocol does not report a finger resting on a key. Two ideas are not done: reading the state at the start and checking the catalog against what the tablet declares. The [References and licenses](12-references.md) page lists the projects used and consulted.

## 2026-12-28 — GitHub description and README introduction

The repository had no description or topics, so it hardly appeared in the GitHub search. An English description and 20 topics were added. Both READMEs now start with what the program does, with Linux, Wayland and Intuos Pro in the first sentence, an image of the panels and a list of features. The English README uses English screenshots. The images were drawn off screen with the real panels and simulated data. The English guides keep the Spanish screenshots. The user set the English image as the preview shown when sharing the link.

## 2026-12-28 — AUR registration closed

The user tried to create their account and AUR has paused new registrations because of a wave of automated accounts. It is temporary and there is no date. The reopening will be announced on [aur-general](https://lists.archlinux.org/mailman3/lists/aur-general.lists.archlinux.org/) and in the [Arch news](https://archlinux.org/news/). Publishing on AUR is waiting for the account and for the package name to be decided.

## 2026-12-28 — Installation of rc.4

rc.4 was published on GitHub and installed on the user's computer. Both services started, the PTH-660 connected over USB and the settings and profiles did not change. Only the documentation changes.

## 2026-12-28 — Version 1.0.0-rc.4

The user authorized publishing rc.4 on GitHub as a pre-release. It brings together the English interface, the fixes from [INC-024](INCIDENTS.md#inc-024) to [INC-028](INCIDENTS.md#inc-028) and the tests added since rc.3. The release notes are in both languages and also summarize everything the program includes. 137 Rust tests in each language, 46 Qt checks and nine scripts passed. [INC-023](INCIDENTS.md#inc-023), checking INC-024 on a PTH-460 and publishing on AUR are pending.

## 2026-12-28 — Disconnection message and notice about the models

When the cable was unplugged, `wacom-deck pen` showed `Input/output error (os error 5)`. It now shows "Tablet disconnected", like `wacom-deck monitor` and the service log. Other read errors keep their cause. Both READMEs warn that the program has only been used on a PTH-660. `.gitignore` excludes the user's personal notes. 137 Rust tests in each language, 46 Qt checks and nine scripts passed. The disconnection was tested with a real system error, not with the tablet. It was installed on the user's computer and the code was pushed to `main`, without publishing a new version.

## 2026-12-28 — Installation and pen monitor check

The version covering the eight gaps in the mutation report was installed. Both services started and the settings and profiles did not change. The user confirmed on the PTH-660 over USB that `wacom-deck pen` pauses, resumes and ends when the cable is unplugged. [INC-028](INCIDENTS.md#inc-028) was closed. Only the documentation changes.

## 2026-12-28 — Tests for the command line clients

Gap 4, the last one in the [mutation report](11-mutation-testing.md#follow-up), was covered. `status`, `watch`, `monitor` and `pen` are tested with a simulated service and tablet. A real bug appeared: `wacom-deck pen` could receive settings changes late and hang on closing ([INC-028](INCIDENTS.md#inc-028)). 208 of 220 errors are detected in the five files, up from 71 of 218. Three new tests failed at random when the computer was busy and were fixed before measuring. 135 Rust tests, 46 Qt checks and nine scripts passed. Checking INC-028 with the tablet is pending. The installed version does not include these changes.

## 2026-12-28 — Tests for the emitter switch and the panel startup

Gap 6 of the [mutation report](11-mutation-testing.md#follow-up) was covered. The tests break each requirement separately and check that `wacom-deck output rust` touches nothing, and that it restores Python if something fails halfway. 116 of 125 errors are detected in `switch-output.sh`, up from 68, and 17 of 18 in `start-panel.sh`, up from 9. No bugs appeared in the scripts. 107 Rust tests and nine scripts passed, with simulated devices and processes. Gap 4 is pending.

## 2026-12-28 — Tests for validation and line endings

Gaps 7 and 8 of the [mutation report](11-mutation-testing.md#follow-up) were covered. The tests check the exact message for each invalid profile and that the editor preserves Windows files and files that do not end in a newline. Two bugs appeared: the editor lost comments containing quotes ([INC-026](INCIDENTS.md#inc-026)) and a classic profile with wrong types showed an internal error ([INC-027](INCIDENTS.md#inc-027)). All 116 errors are detected in `decode.py`, up from 99 of 118, and 78 of 81 in `editor.py`, up from 68. The occasional failure in `tests/models.sh` and `tests/editor.sh` was also fixed. 107 Rust tests and nine scripts passed. Gaps 4 and 6 are pending.

## 2026-12-28 — Tests for the publishing scripts

Gap 5 of the [mutation report](11-mutation-testing.md#follow-up) was covered. The tests check that a personal email, another account, a private repository or a wrong checksum prevent publishing without changing anything on GitHub or AUR. `publish.sh` verified the public checksums after pushing the tag and now does it before ([INC-025](INCIDENTS.md#inc-025)). 52 of 56 errors are detected in `publish.sh`, up from 39, and 44 of 45 in `aur.sh`, up from 30. 103 Rust tests, 46 Qt checks and nine scripts passed. Nothing was published. Gaps 4, 6, 7 and 8 are pending.

## 2026-12-28 — evdev reading of the PTH-460, PTK670 and CTL-4100

Gap 2 of the [mutation report](11-mutation-testing.md#follow-up) was covered with the sequences of the Linux driver. A real bug appeared on the PTH-460: with a key held, lifting the finger from the ring could send shortcuts, and opening the radial menu and releasing ran an action that had not been chosen. It was fixed in [INC-024](INCIDENTS.md#inc-024). 61 of 62 errors are detected in `input.rs`, up from 24 of 56. 103 Rust tests, 46 Qt checks and nine scripts passed. Checking it with a PTH-460 is pending. Nothing changes on the PTH-660.

## 2026-12-28 — Tests for the permission and the service

Gaps 1 and 3 of the [mutation report](11-mutation-testing.md#follow-up) were covered. The tests check that a tablet without permission sends no keys and that held keys are released on losing focus, disconnecting or reloading. The service loop receives the key output through an interface so that it can be tested without creating a keyboard, with no change in its behavior. 21 of 24 errors are detected in the main file of the service, up from 2. 96 Rust tests, 46 Qt checks and nine scripts passed. The other gaps in the report are pending.

## 2026-12-28 — Mutation testing

2468 valid errors were introduced in Rust, Python, QML and the scripts, and the tests detected 1431, 58%. The engine, the profiles and saving are well covered. The service, evdev reading, the permission for unverified tablets and the publishing checks have gaps. The [report](11-mutation-testing.md) gives the details. An occasional failure in `tests/i18n.sh` was fixed, which is also present in `tests/models.sh` and `tests/editor.sh`. No new tests were added. Those gaps are pending.

## 2026-12-28 — Interface and documentation in English and Spanish

The interface, the command line, the service, the installation scripts and the initial profile are available in both languages. They follow the session language or the one chosen in **Global settings**, with `[ui] language`, and the panel changes on save. The main README is now in English and the Spanish one is kept in [README.es.md](../../README.es.md). Everything in the documentation folder has a version in each language. The screenshots are still in Spanish. A notice was added saying that the project is independent of Wacom. `tests/i18n.sh` checks for untranslated texts, the links and that both sets of documents have the same sections. A test in Quickshell found that an incomplete `qmldir` prevented the interface from loading, which the Qt tests do not detect. Another shutdown was recorded in [INC-023](INCIDENTS.md#inc-023). 82 Rust tests in each language, 46 Qt checks and nine scripts passed. It was installed on the user's computer with the language set to Spanish, and both services started without errors. Checking it with the tablet connected is pending. Whether to keep the name must be decided before publishing on AUR.

## 2026-12-28 — Version 1.0.0-rc.3 and phase 10 · AUR

The user confirmed that the radial menu works on the tablet. They chose the GPL-3.0-or-later license and authorized publishing rc.3. The recipe declares the license and downloads the code from GitHub. `packaging/aur.sh` prepares `PKGBUILD` and `.SRCINFO`, and only uploads with `--push` ([guide](10-aur.md)). 77 Rust tests, 41 Qt checks and eight scripts passed. The user's AUR account is needed to upload the package.

## 2026-12-28 — First radial menu in the user's profile

An eight-sector menu was set up on key 7 for Krita, after copying the profile. Freehand selection has no default shortcut in Krita 6.0.5, so F7 was chosen, which is free in Krita and Hyprland. The user must assign it in Krita. The simulation goes through the eight sectors with the expected shortcut. The test with the tablet is pending.

## 2026-12-28 — Bluetooth interruption during use

The interruption at 00:38:38 was analyzed. The editor opened 34 s later, so it was not the cause. The tablet was in use, which rules out inactivity in this case. It was recorded in [INC-023](INCIDENTS.md#inc-023) and a capture of the next interruption was prepared. A capture of the following one, at 00:41:48, shows the ring center held for 3 s, the pairing gesture of the tablet. It happened again at 00:43:04 with the same gesture and the same interval. Another one, at 00:44:26, arrived without any report and is not explained by that gesture. At the user's request, holding the center over Bluetooth no longer opens the map and shows a notice to release it, also without a profile. 77 Rust tests, 41 Qt checks and seven scripts passed. A test by the user confirmed another cause: the tablet turns itself off about 17 s after connecting if it is not used. It was included in the same commit as the radial menu. The notice still has to be tested on the tablet.

## 2026-12-28 — Phase 9 · Radial menu

An ExpressKey can open a [radial menu](09-radial-menu.md) of two to eight actions per profile. You choose with the ring or the dials and it runs on release. The center cancels. The editor page, `wacom-deck preview --menu` and the menu in `status`, `watch`, `monitor` and `simulate` were added. The editor can now remove complete sections from a profile. 75 Rust tests, 40 Qt checks and seven scripts passed, and the panel opened in the session with simulated data. The test with the tablet is pending. [1.0.0-rc.2](https://github.com/Stevenjsg/wacom-deck/releases/tag/v1.0.0-rc.2) was published before and does not include the menu.

## 2026-12-28 — Version 1.0.0-rc.2

The second candidate was prepared with the Bluetooth improvements. The publishing script is no longer limited to rc.1. It adds the new commits to GitHub separately and with the private email, and rejects repeated tags or unrelated changes in `main`. The simulated test covers those cases. [INC-019](INCIDENTS.md#inc-019) was closed and phases 9 and 10 were put in order. See the [release](08-release.md).

## 2026-12-28 — Data interruption when pressing the center over Bluetooth

A btmon capture showed that the automatic LED change stops the PTH-660 reports for about a second, including those of the pen. The udev rule disables that advance over Bluetooth and the LED stays fixed. The user checked the change by hand with 36 correct presses out of 36. The factory delay of `[bluetooth] hold_ms` goes from 1300 to 500 ms ([INC-022](INCIDENTS.md#inc-022)). 67 Rust tests, 34 Qt checks, seven scripts and the rule verification passed. The user installed the rule and it was checked that it applies by itself on reconnection. INC-022 was closed. Two interruptions in a row were recorded in [INC-023](INCIDENTS.md#inc-023).

## 2026-12-27 — Separate center delay over Bluetooth

`[bluetooth] hold_ms` was added to the global settings, the profiles and the editor. Its factory value is 1300 ms and it prevents a short press from being read as a long one when the tablet reports the center release late ([INC-022](INCIDENTS.md#inc-022)). Over USB the 500 ms are kept. A capture also showed that the tablet started the 23:56:21 interruption ([INC-023](INCIDENTS.md#inc-023)). 67 Rust tests, 34 Qt checks and seven scripts passed. The physical check is pending.

## 2026-12-27 — Battery over Bluetooth and log of the interruptions

The map, `wacom-deck status` and `wacom-deck watch` show the battery when the tablet uses Bluetooth. The map highlights it at 20% or less without charging. The service logs the pen and pad inactivity at each interruption to investigate [INC-023](INCIDENTS.md#inc-023). [INC-022](INCIDENTS.md#inc-022) was reopened because of the user's note about the center button. 66 Rust tests, 34 Qt checks and seven scripts passed. The QML analysis keeps two warnings about PanelWindow. The installation, the check on the tablet and the cause of the shutdown are pending.

## 2026-12-27 — Ring shortcuts enabled on the PTH-660 over Bluetooth

The native output was enabled only for the experimental PTH-660 Bluetooth combination with the matching user marker. After restarting the service, the user confirmed turning for the brush size, moving to Zoom with the center and turning for the zoom. [INC-021](INCIDENTS.md#inc-021) and [INC-022](INCIDENTS.md#inc-022) were closed. 63 Rust tests, 33 Qt checks and seven scripts passed. The QML analysis keeps two warnings about PanelWindow. The four modes were tested in simulation. Rotation and layers still have to be tested on the tablet.

## 2026-12-27 — ExpressKeys contact over Bluetooth on the PTH-660

The user's capture showed activity in byte 283 without presses in byte 282. The reader and the map simulation were fixed. A test that failed with the previous version reproduces the contact times of the capture. With a 700 ms delay, the 900 ms gesture shows the map and the 500 ms one is cancelled without shortcuts. 62 Rust tests, 33 Qt checks and seven scripts were verified. Both user executables were updated. Restarting the service from the graphical session and the physical check of [INC-021](INCIDENTS.md#inc-021) are pending.

## 2026-12-27 — Diagnosis of the ExpressKeys map over Bluetooth

The updated rule and the reconnection solved [INC-020](INCIDENTS.md#inc-020). [INC-021](INCIDENTS.md#inc-021) was opened. The candidate recognizes the press and the held center, but discards contact without pressing over Bluetooth. Session and panel tests in read mode were added. 60 Rust tests, 33 Qt checks and seven scripts passed. The physical signal of two keys still has to be compared to find out whether contact can be recovered. The installed service and the permissions were not changed.

## 2026-12-27 — Physical detection of the PTH-660 over Bluetooth

Version 1.0.0-rc.1 recognizes the PTH-660 without a cable and the expected HID descriptor. The installed rule still covers only USB. The read failure was recorded in [INC-020](INCIDENTS.md#inc-020). The three synthetic Bluetooth tests and the verification of the updated rule passed. No permissions were changed and no shortcuts were enabled.

## 2026-12-27 — Code published on GitHub and candidate review

The commits were published by phase on [Stevenjsg/wacom-deck](https://github.com/Stevenjsg/wacom-deck), keeping the initial commit. The complete tree of [a772302](https://github.com/Stevenjsg/wacom-deck/commit/a772302efb6eb088428bcf710808d2159c29382a) was verified against the local candidate. [INC-019](INCIDENTS.md#inc-019) was updated. The remote tag and the pre-release still have to be created from a connection with access to GitHub Releases.

59 Rust tests, 32 Qt checks and seven scripts passed. The publishing test also verifies that the revision already checked can be tagged without altering later changes in main, and that a revision with different content is rejected.

## 2026-12-27 — Public repository and initial commit kept

The visibility of [Stevenjsg/wacom-deck](https://github.com/Stevenjsg/wacom-deck) was checked, origin was configured and the .gitignore of the repository was kept. Publishing hit an access restriction of the connector in [INC-019](INCIDENTS.md#inc-019). The seventh integration script checks on a local remote that the history is kept and that any independent change prevents publishing.

## 2026-12-27 — Phase 8 · Arch package and authorized public release

[1.0.0-rc.1](08-release.md) was prepared with local and system installation, initialization without overwriting profiles, an Arch recipe, sources and checksums. The presentation of the dials was fixed in [INC-018](INCIDENTS.md#inc-018). A public repository on GitHub was authorized. Publishing is blocked by [INC-019](INCIDENTS.md#inc-019). The binary from this machine is kept for local use, and the code and the recipe are prepared for publishing with the GitHub privacy email.

59 Rust tests, 32 Qt checks counting setup and cleanup, and six integration scripts passed. The extracted package was tested with a temporary configuration. The static QML analysis keeps two warnings about PanelWindow. The user files were installed and the integrity of the Wacom Deck and Krita settings and profiles was verified. Restarting the services from the real session because of [INC-005](INCIDENTS.md#inc-005), repeating the suspend and validating the experimental hardware are pending.

## 2026-12-27 — Phase 7 · Experimental Bluetooth

[Bluetooth reading](07-bluetooth.md) of the pad and the pen was added for the PTH-660 and the PTH-860. Shortcuts need to be enabled per transport. Synthetic reports were tested: valid, truncated, with a wrong identifier, out of range and with the pen leaving. The physical check is pending.

## 2026-12-27 — Recovery after suspend and tablet catalog

[INC-016 and INC-017](INCIDENTS.md#inc-016) were recorded. Phase 5.1 renews the input and the focus on resume, creates the map surface again and waits for the Wayland socket. A real suspend with Krita open still has to be tested.

[Phase 6](06-models.md) adds five layouts, evdev reading for three of them, the editor and assignments per model. Only the PTH-660 over USB emits shortcuts without explicitly enabling the model in native mode. The profile, simulation and QML tests passed.

## 2026-12-23 — Support for other models and review of the resume

The user drew for several hours without serious errors. The [proposal to support more tablets](06-models.md) was documented after reviewing the code and comparing the local libwacom entries. It proposes keeping the PTH-660 over USB as the reference, validating the PTH-860 over USB first and testing layouts with different buttons and dials.

The failure of the previews when returning to Krita was recorded in [INC-016](INCIDENTS.md#inc-016). The logs also show a recoverable Quickshell failure at login, recorded separately in [INC-017](INCIDENTS.md#inc-017). A test was prepared to tell apart focus, input and panel. Only documentation was changed.

## 2026-12-21 — Phase 5 commit and drawing test in Krita

Profile creation, the selector fix ([INC-015](INCIDENTS.md#inc-015)), the pressure test and the reversible Krita settings were included. The 51 Rust tests, the 21 QML cases, the three integration scripts and the format check passed. The user is going to test the tablet during a drawing session. Phase 5 is still being validated, with no new incidents reported.

## 2026-12-21 — Phase 5 · Reversible curve and buttons in Krita

After the successful editor test, the [Krita integration](04-pen.md#saving-to-krita) was installed. In **Pen test → Krita…** you can apply the global curve and activate a copy of the input profile with actions for the right and middle clicks. Each section has its own undo control. The editor verifies that Krita is closed, rejects conflicts and saves the recovery values before publishing the change. The service still does not emit pen events.

51 Rust tests, 21 QML cases, the three integration scripts, format, Clippy, qmllint and the launcher validation passed. Quickshell applied and reverted both changes on a copy of the configuration. Reading the new assignments with kreadconfig6 and the byte-by-byte restoration were checked. The installed files and the checksums of the four real configuration files were verified. The user's settings were not changed. The test on the real canvas is pending because of the environment limitation in [INC-005](INCIDENTS.md#inc-005).

## 2026-12-21 — Phase 5 · Profile creation and pressure test

[The editor](05-editor.md) and the user executable were updated. **+** prepares a draft with the controls of the selected profile. Classes of open Hyprland windows can be added. Rust validates the set and publishes the file without replacing an existing one. The selection of the new profile was fixed in [INC-015](INCIDENTS.md#inc-015).

**Pen test** compares strokes with the saved Krita reference and a temporary curve by segments. The installation still shows 700 ms and the reference from 40% to 58%. The checksums of the Wacom Deck settings and profile and of both Krita files were verified.

47 Rust tests, 20 QML cases, the two integration scripts, format, Clippy, qmllint and the launcher validation passed. Quickshell was tested off screen in light and dark themes with temporary files. Because of the restriction in [INC-005](INCIDENTS.md#inc-005), the window list was simulated. Verifying the graphical session and the physical tablet, identifying the button actions and applying the curve reversibly in Krita are pending.

## 2026-12-21 — Commit of the profile and settings editor

The graphical editor, the launcher, the guide and the contrast fix for the drop-downs ([INC-014](INCIDENTS.md#inc-014)) were included. The 47 Rust tests, the 17 QML cases, the saving and emitter switch tests and the format, Clippy, QML and launcher checks passed. Profile creation and editing the pen buttons and curve are still pending in phase 5.

## 2026-12-21 — Drop-down contrast and confirmation of saving

The user confirmed saving in the editor. [INC-014](INCIDENTS.md#inc-014) was fixed in the application and pen monitor selectors. The theme change with the lists open was checked in an off-screen test session. 17 QML cases, the component analysis and the saving tests passed. The fix was installed without changing the profiles or the settings.

## 2026-12-21 — Phase 5, first version of the graphical editor

After commit `150cdd9`, [the editor](05-editor.md) was installed with access from the menu or `wacom-deck edit`. It edits the existing profiles, the eight ExpressKeys, the four ring modes, the delays and the pen monitor. Saving validates every profile, detects external changes and creates a copy before replacing.

47 Rust tests, 16 QML cases, format, Clippy, the launcher validation and the two test scripts passed. The window was tested off screen with temporary files, including the rejection of an unknown key and two later saves. It was verified that the Krita profile and the local settings remain intact. The test in the graphical session is pending because of the limitation in [INC-005](INCIDENTS.md#inc-005).

## 2026-12-21 — Validation and commit of the settings

The user confirmed that the settings work in their session. It was verified that the Krita profile inherits the local contact time of 700 ms. The [template](../../packaging/settings.en.toml) keeps the default value of 1000 ms. The check was documented in [INC-005](INCIDENTS.md#inc-005).

## 2026-12-21 — Global settings, exceptions per profile and automatic reload

[settings.toml](../../packaging/settings.en.toml) was installed with 1000 ms for the ExpressKeys, 500 ms for the center, 1500 ms for the notice and the pen monitor enabled. The Krita profile was copied to the Wacom Deck backup folder and it was verified that it keeps every assignment while inheriting the center time. The `wacom-deck settings` and `wacom-deck settings krita` commands show the saved settings. The service sends the effective values to the panel.

47 Rust tests and 13 QML cases, format, Clippy, the emitter switch simulation and the off-screen preview with a custom duration passed. File replacement, rejection of invalid settings, recovery once fixed, and keeping the mode and the gestures in progress when the delays change were tested. Activation in the graphical session is pending because of [INC-005](INCIDENTS.md#inc-005).

## 2026-12-21 — Question about the delays

The installed Krita profile, the Rust engine and the QML panel were reviewed. Only the long center press is configured from the TOML profile with `ring.hold_ms`. The ExpressKeys delay and the duration of the ring notice are still in the code. The settings were not changed.

## 2026-12-21 — One second of contact to open the ExpressKeys map

The engine waits for 1000 ms of continuous contact on the same key. Shortcuts still respond on press and the center keeps the 500 ms from Krita. `wait:MS` was added to the simulator and the difference between 999 and 1000 ms was verified. 41 Rust tests, 12 QML cases, format, Clippy and both previews in JSON passed. The binaries are installed. The service still has to be restarted in the graphical session according to [INC-005](INCIDENTS.md#inc-005).

## 2026-12-21 — Phase 4 commit and check of the notice

The threshold of the Krita profile was checked. In the simulation, releasing at 499 ms switched to Zoom and holding the center for 500 ms opened the map without advancing. The notice lasts 1.5 seconds and only appears when the mode changes with the Rust keyboard active and the map hidden. 38 Rust tests, 12 QML cases, format, Clippy, the emitter switch simulation and the preview sequence passed. LED sync after a long press still has to be checked in [INC-012](INCIDENTS.md#inc-012).

## 2026-12-21 — Validation of the Touch Ring indicator

The user confirmed the orientation of the indicator. [INC-013](INCIDENTS.md#inc-013) was closed and the notice was marked as complete. Physical sync after a long press still has to be verified in [INC-012](INCIDENTS.md#inc-012).

## 2026-12-21 — Indicator orientation matching the PTH-660 LEDs

[INC-013](INCIDENTS.md#inc-013) was fixed. The indicator starts at the bottom left and advances clockwise. The QML component was installed, the screenshot was updated and the four modes were checked visually. The 12 interface cases and the `qmllint` analysis of `RingNotice.qml` passed. Restarting the panel from this environment was blocked by [INC-005](INCIDENTS.md#inc-005).

## 2026-12-21 — Start of phase 4 and Touch Ring notice

The end of the pen phase was recorded in commit `4187a8d`. The engine reset caused by title changes was fixed ([INC-011](INCIDENTS.md#inc-011)). The panel shows the mode for 1.5 seconds when the center is released after a short press. `wacom-deck preview --ring`, `wacom-deck led` and selector sync when the Rust keyboard has write permission were added.

38 Rust tests, 11 QML cases, format, Clippy, the check of the new QML components and the emitter switch simulation passed. The four Krita modes were rendered off screen. The binaries and the panel were installed locally. The [restart in the graphical session](INCIDENTS.md#inc-005) and the [physical LED validation](INCIDENTS.md#inc-012) are pending.

## 2026-12-21 — End of phase 3, the pen

[INC-010](INCIDENTS.md#inc-010) was closed after the user confirmed the pressure, the eraser and the position of button 1 next to the tip. The [pen guide](04-pen.md) was updated and the diagnostics were marked as complete in the roadmap. The Krita settings are kept.

## 2026-12-21 — Pen panel and side buttons verified

The user confirmed that `wacom-deck pen --panel` is displayed correctly and shows the side button presses. The Qt warning matches [INC-008](INCIDENTS.md#inc-008). The pressure, the eraser and the physical button numbering still have to be confirmed in [INC-010](INCIDENTS.md#inc-010).

## 2026-12-21 — Priorities for phase 4

It was proposed to verify first whether title changes in Krita interrupt held shortcuts or ring turns ([INC-011](INCIDENTS.md#inc-011)). The [pen test](INCIDENTS.md#inc-010) can be completed in the same session. The next planned integration is the Touch Ring mode notice for 1.5 seconds and the evaluation of the physical LEDs. The code was not changed.

## 2026-12-20 — Project review

The three Rust packages, the packaging scripts, the systemd units and the QML model were reviewed. The workspace tests, Clippy without warnings and the format check passed. [INC-011](INCIDENTS.md#inc-011) was recorded: a title change in the active window can release held shortcuts. The code was not changed.

## 2026-12-20 — Commit of the pen monitor

The Rust USB reader, the Quickshell panel, the simulation, the tests and the phase 3 documentation were included. The 34 Rust tests, the seven QML cases, the format check, Clippy and the emitter switch simulation passed. Validation in Krita is still pending in [INC-010](INCIDENTS.md#inc-010).

## 2026-12-20 — First pen test in the terminal

The user reports that `wacom-deck pen` seems to work correctly. [INC-010](INCIDENTS.md#inc-010) stays open to verify the panel over Krita, the eraser and the mapping of the side buttons.

## 2026-12-20 — Phase 3, USB pen monitor

[The pen monitor](04-pen.md) was installed for the terminal, JSON and a Quickshell panel with simulation. It shows pressure, proximity, contact, position, tilt, distance, eraser and side buttons. The service and the Krita settings stay intact. 34 Rust tests, seven QML cases, format, Clippy, the emitter switch simulation and the JSON output check passed. The panel was captured off screen. The physical test is pending in [INC-010](INCIDENTS.md#inc-010).

## 2026-12-20 — Plan for the remaining phases

The [roadmap](03-development.md) was arranged in four pending phases for the extended application. The dial notice and the evaluation of the physical LEDs were grouped. The code was not changed.

## 2026-12-20 — Confirmation of the Rust keyboard and pen capabilities

[INC-009](INCIDENTS.md#inc-009) was closed after the user's confirmation and the review of the service log. The Pen device announces pressure, distance, tilt on two axes, contact, eraser and side buttons. It is proposed to measure them live before editing the curve or the actions. The input settings were not changed.

## 2026-12-20 — Documentation and verification of phase 2

The [guide to testing in Krita and recovery](03-development.md#checking-in-krita-and-recovery) was completed and the pen plan was added to the index. The local links, the format, Clippy, 29 Rust tests, four QML cases and the migration and recovery simulation were verified. Activating the native keyboard in the graphical session is still pending according to [INC-009](INCIDENTS.md#inc-009).

## 2026-12-20 — Phase 2, Rust keyboard and reversible transition

The libevdev and uinput shortcut output was installed, releasing the keys on disconnection or focus loss. The panel shows the mode used by the Rust keyboard when it is active. The emitter switch commands and a [proposal to edit the pen](04-pen.md) were added. 29 Rust tests, four QML cases and the simulated transition and recovery test passed. Activation in the graphical session is pending in [INC-009](INCIDENTS.md#inc-009). The previous script still sends shortcuts and the Krita settings were not changed.

## 2026-12-20 — Validation of the map in Krita and dial planning

[INC-007](INCIDENTS.md#inc-007) was closed after the user's test. Python advances the mode when the center is pressed and Rust does it when a short press is released. It is proposed to unify shortcut output and dial state in Rust before enabling the indicator. The active processes were not changed.

## 2026-12-20 — Verification of the preview and portal diagnosis

The user confirmed the panel preview from `0157f9a`. The Quickshell and systemd logs were reviewed. Both configurations loaded before the Qt warning. [INC-007](INCIDENTS.md#inc-007) and [INC-008](INCIDENTS.md#inc-008) were updated without changing the desktop configuration.

## 2026-12-20 — ExpressKeys panel and preview

The base was saved in `2c9d5e1`. The Quickshell map was added with Omarchy colors, distinct contact and press, the ring position and the `wacom-deck preview` command. The user unit of the panel was installed and enabled. 25 Rust tests and three QML cases passed. The [simulated screenshot](../expresskeys.png) was reviewed with the Krita profile. The Wayland layer still has to be checked in [INC-007](INCIDENTS.md#inc-007) and the mode synchronized before showing it.

## 2026-12-20 — Confirmation of watch and floating panel proposal

The user confirmed the fix for [INC-006](INCIDENTS.md#inc-006). It is proposed to start with the ExpressKeys map in Quickshell and to check the dial sync with the shortcut emitter before showing its mode.

## 2026-12-20 — Repeated lines removed from watch

[INC-006](INCIDENTS.md#inc-006) was reproduced and fixed. The CLI binary was updated without restarting the service. 25 tests and Clippy passed. A test with an open stream confirmed that the first line and the visible changes appear immediately.

## 2026-12-20 — User service, Hyprland focus and live status

`wacom-deckd` was implemented in Rust with shared USB reading, selection by active class, reconnection and state publishing through a Unix socket. `status`, `watch` and the `--json` option were added. The binaries, the Krita profile and the user unit were installed. It was enabled for graphical startup without altering the Python script. 24 tests passed. Immediate startup and verification of the real sockets are pending in [INC-005](INCIDENTS.md#inc-005).

## 2026-12-20 — Access confirmed and next Hyprland milestone

[INC-004](INCIDENTS.md#inc-004) was closed after the user's confirmation and the verification of the installed rule. It is proposed to integrate the Hyprland focus and publish the profile state for the future panel. The active window query is still pending in the graphical session according to [INC-002](INCIDENTS.md#inc-002).

## 2026-12-20 — Monitor permissions for the local session

The user confirmed that the physical test worked with sudo. A udev rule was prepared for USB interface 00 of the PTH-660 and a hint was added to the monitor when permissions are insufficient. The syntax and the device selection were validated with udevadm. It still has to be installed on the system and confirmed to work without sudo in [INC-004](INCIDENTS.md#inc-004).

## 2026-12-20 — USB monitor, Touch Ring and contact on the ExpressKeys

The base was saved in commit `536b09e`. The read-only USB monitor, the ring position conversion and the map on immediate contact with any of the eight buttons were added. The 500 ms apply only to holding the center. The terminal can simulate contact with `touch:3` and lifting with `leave:3`. 18 tests, format and Clippy passed. The physical check of [INC-003](INCIDENTS.md#inc-003) is pending.

## 2026-12-20 — Project logs created

The changelog and the incident log were created. The five previous requests were rebuilt from the conversation and links were added from the README.

## 2026-12-20 — Profile engine and event simulator

Profile selection and reload, the eight buttons, the four ring modes and the mode memory per application were implemented in Rust. The `profiles`, `show` and `simulate` commands were added. The 12 tests, format and Clippy passed. TOML reading uses a temporary adapter because of [INC-001](INCIDENTS.md#inc-001). Reading physical events is still pending.

## 2026-12-20 — Repository created and tablet detection

Git and the Cargo workspace were initialized with the library and terminal packages. The scope, the architecture, the tests and the Krita profile were documented. The `devices` command identified the Intuos Pro M with identifier `056a:0357`. The three initial tests passed.

## 2026-12-20 — Rust and Quickshell chosen

Rust was chosen for the engine and the command line, TOML for the profiles and Quickshell with QML for the future panel. It was proposed to connect the service and the interface through a Unix socket.

## 2026-12-20 — Review of community projects

Tablet, Plasma Wacom Center, Wacom Intuos Pro Scripts and Trazo were reviewed. No solution was confirmed that brings together the desired functions on Hyprland. They were kept as design references.

## 2026-12-20 — Initial scope for the Wacom Intuos Pro M

The existing Krita script was reviewed and eight ExpressKeys and four Touch Ring modes were identified. It was proposed to show the mode with a short press and the button map with a long press. The device query through Hyprland was left to be verified in [INC-002](INCIDENTS.md#inc-002).
