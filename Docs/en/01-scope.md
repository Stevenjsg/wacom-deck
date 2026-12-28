# First version of Wacom Deck

[Español](../01-alcance.md)

The person drawing must be able to answer two questions without leaving the canvas. What will the next turn of the ring do? What does each button do in the active application?

## Expected flow in Krita

1. Entering Krita activates its profile. The first mode is Brush size. The map shows the current mode without changing it.
2. A short center press advances one mode on release. After Layers it returns to Brush size.
3. Keeping a finger on the same ExpressKey for one second shows the map. A shorter contact is cancelled. Shortcuts run on press without waiting for that second. Lifting the last finger hides the map. The long center press (500 ms in Krita) is still available as an alternative over USB.
4. While the map is visible, the touched buttons are highlighted. Only a press triggers the shortcut. Turning the ring does not produce a notification per step.
5. Changing windows closes pending notices. Each profile keeps its mode during the session. Outside configured applications the pad shortcuts are suspended.

Example of the 1.5-second notice when moving to the second mode in the simulation

![Zoom mode in the Touch Ring preview](../touch-ring.png)

The 2/4 figure identifies the selected function. The finger position on the circle is used to calculate the turn. The program does not know the zoom percentage of the canvas either.

## Reference map

The assignments come from the local script `~/.local/bin/wacom-pad-krita`. The interface shows what is configured in the [profile](krita.toml). If you change a shortcut inside Krita, update the profile so that they match.

| Position from top to bottom | Function | Shortcut |
| --- | --- | --- |
| 1 | Undo | Ctrl + Z |
| 2 | Redo | Ctrl + Shift + Z |
| 3 | Eraser | E |
| 4 | Brush | B |
| Center | Switch mode or show the map | Short or long press |
| 5 | Size on drag | Shift |
| 6 | Color picker | Ctrl |
| 7 | Straight line | V |
| 8 | Pan | Space |

| Mode | Clockwise | Counterclockwise | Positions per step |
| --- | --- | --- | --- |
| Brush size | ] | [ | 3 |
| Zoom | = | - | 6 |
| Rotate canvas | 6 | 4 | 6 |
| Layers | Page Up | Page Down | 9 |

## Acceptance criteria

- The panel appears over the canvas without changing the active window or intercepting the pen. A new notice replaces the previous one.
- The mode shown matches the action of the next turn, even after returning from another application.
- The eight buttons respect how long they are pressed. Changing applications with Ctrl pressed releases Ctrl.
- Disconnecting the tablet hides the map. On reconnection the service finds the pad again even if its event number changes.
- An application without a profile does not inherit the Krita shortcuts.

The [graphical editor](05-editor.md) is being tested. The battery is shown [over Bluetooth](07-bluetooth.md). The [radial menu](09-radial-menu.md) works on the PTH-660. The [AUR package](10-aur.md) is ready to publish.
