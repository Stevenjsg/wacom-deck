# Mutation testing report

[Español](../11-pruebas-de-mutacion.md)

Done on 28 December 2026. Small errors are introduced in the code, one at a time, and the tests are run. If any test fails, the error was detected. If they all pass, the mutant survives and points to something the tests do not check.

## Result

| Layer | Valid mutants | Detected | Survivors | Detection |
| --- | --- | --- | --- | --- |
| Rust | 1079 | 766 | 313 | 71% |
| Python | 199 | 167 | 32 | 84% |
| Scripts | 244 | 146 | 98 | 60% |
| QML | 946 | 352 | 594 | 37% |
| Total | 2468 | 1431 | 1037 | 58% |

Another 78 Rust mutants do not compile and are not counted. Those that block the tests until the time limit count as detected: 5 in Rust and 3 in QML.

The tests are good at detecting errors in the engine, the profiles and saving. They are weak in everything that talks to the tablet, to Hyprland or to the running service.

## Rust by file

| Part | Detection | Files |
| --- | --- | --- |
| Well covered | 84–100% | `lang` 27/27, `hid` 64/65, `state` 46/47, `profiles` 72/75, `krita` 95/102, `engine` 164/182, `pen` (core) 62/69, `config` 7/8, `editor` 42/50 |
| Partial | 50–77% | `lib` 7/9, `activity` 10/13, `resume` 12/16, `led` 7/10, `hypr` 9/14, `main` (CLI) 55/98, `model` 30/57, `keyboard` 8/16 |
| Weak | 0–42% | `input` 24/56, `pen_control` 7/17, `usb` 7/21, `client` 3/17, `main` (service) 2/24, `pen` (CLI) 6/68, `monitor` 0/18 |

## Important gaps

This list and the tables describe the state when the report was made. The eight gaps were addressed [afterwards](#follow-up).

1. **Permission for unverified tablets.** `Device::allowed` can always return "yes" without any test failing. It is the protection that prevents sending keys on a model or connection that has not been enabled.
2. **evdev reading.** The keys, the center and the dials that arrive through `input.rs` are barely checked. The models that do not use the direct reports depend on it.
3. **Running service.** There are no tests for the main loop, sending keys, the LED or releasing the keys when the input is reset (`State::reset_input`).
4. **CLI clients.** `watch`, `monitor` and the pen monitor are only tested by hand.
5. **Publishing.** In `publish.sh` and `aur.sh` the private email check can be deleted without any test failing. In `publish.sh` the same happens with the repository, visibility and checksum checks.
6. **Switching the emitter.** Almost none of the preliminary errors in `switch-output.sh` are forced, such as a switch already in progress or several active emitters.
7. **Profile validation.** Cases are missing for unknown fields in some sections, wrong types and a menu with nine actions.
8. **Files with Windows line endings** or without a final newline. The editor handles them, but no test uses them.

## QML

About 340 of the 594 survivors concern appearance: positions, margins, colors and strokes. They are reviewed with screenshots. The rest, about 260, include logic. The split was made with an automatic rule and is approximate.

`Feed.qml` detects 85 of 110. Editor cases are missing: buttons disabled while saving, changing the model on a page that does not exist for it and clearing the messages. The pressure test only detects 32 of 140, although much of it is drawing.

## Defect in the tests

`tests/i18n.sh` failed at random when the computer was busy. `grep -q` closed the pipe before `wacom-deck` finished writing. It was fixed, and later in `tests/models.sh` and `tests/editor.sh` too.

The defect counted chance failures as detections. The 135 doubtful ones in Rust were repeated, of which 124 survived, and so was the whole Python run. With the fixed scripts, the unmutated suite passed 240 control runs under load without any failure.

## Limits

- Some survivors are equivalent, meaning that they do not change the behavior. There are at least four in `engine.rs`. They were not reviewed one by one, so the real detection is somewhat higher.
- Rust was mutated with `cargo-mutants` 27.1.0 and the others with a simpler mutator written for this. The percentages of the layers are not exactly comparable.
- `install-user.sh`, `release.sh`, `shell.qml`, `Overlay.qml`, `preview.qml`, `pen.qml` and `editor.qml` were not mutated. They have no automatic test of their own.
- Everything ran in isolated copies, without network or access to the tablet.
- No tests were added for the survivors when the report was made.

## Follow-up

On the same day, tests were added for the eight gaps and their mutants were run again.

| File | Before | After |
| --- | --- | --- |
| `input` | 24/56 | 61/62 |
| `main` (service) | 2/24 | 21/24 |
| `hypr` | 9/14 | 13/14 |
| `led` | 7/10 | 10/11 |
| `keyboard` | 8/16 | 10/16 |
| `publish.sh` | 39/56 | 52/56 |
| `aur.sh` | 30/45 | 44/45 |
| `client` | 3/17 | 16/17 |
| `monitor` | 0/18 | 17/19 |
| `pen` (CLI) | 6/68 | 65/69 |
| `pen_control` | 7/17 | 12/17 |
| `main` (CLI) | 55/98 | 98/98 |
| `switch-output.sh` | 68/125 | 116/125 |
| `start-panel.sh` | 9/18 | 17/18 |
| `decode.py` | 99/118 | 116/116 |
| `editor.py` | 68/81 | 78/81 |
| `profiles` | 72/75 | 75/75 |
| `editor` | 42/50 | 49/50 |
| `krita` | 95/102 | 102/102 |

- **Permission.** All the changes to `Device::allowed` are detected, and so are those to the manual model selection. One test goes through the models with and without permission, and another checks that the service sends nothing without it.
- **evdev reading.** The keys, the center, the dials and the ring of the three models are checked with the sequences of the Linux driver. This revealed [INC-024](INCIDENTS.md#inc-024), now fixed.
- **Service.** The main loop is tested with a log instead of the keyboard. It covers releasing the keys on losing focus, disconnecting or reloading. The real executable is tested in read-only mode with a simulated Hyprland.
- **CLI clients.** The real executable is tested with a simulated service: waiting for startup, a single read, following, silence and closing. `monitor` and `pen` receive simulated reports instead of the tablet. This revealed [INC-028](INCIDENTS.md#inc-028), now fixed. The survivors are equivalent, depend on a terminal or handle kernel errors that cannot be provoked.
- **Publishing.** Each rejection is forced from a correct release, checking that the simulated GitHub and AUR do not change: personal email, another account, private repository, checksums, release notes and version. This revealed [INC-025](INCIDENTS.md#inc-025), now fixed. The four survivors in `publish.sh` are checks that another line also covers.
- **Emitter switch.** Each requirement is broken separately in a simulated session that could otherwise switch, checking that Python is not stopped and the startup file is not changed. Recovery is also tested when the service fails, the switch is interrupted or the keyboard does not disappear. Of the nine survivors, two are pauses and the rest repeat what another line already covers or need another system user.
- **Profile validation.** The exact message is checked for each unknown field or wrong type, and the limits of modes, sectors and assignments on both sides of the value. This revealed [INC-027](INCIDENTS.md#inc-027), now fixed.
- **Line endings.** The editor is tested with Windows files, without a final newline and with `#` inside a name, comparing the whole file. This revealed [INC-026](INCIDENTS.md#inc-026), now fixed. The three survivors in `editor.py` do not change the behavior.
- **Not covered.** Creating the uinput keyboard, writing to it and reading a real tablet need the device. They are checked by hand.
