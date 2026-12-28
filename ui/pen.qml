import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Hyprland
import Quickshell.Wayland

ShellRoot {
    id: root
    readonly property bool demo: Quickshell.env("WACOM_DECK_DEMO") === "1"
    property bool monitorEnabled: true
    Component.onCompleted: Lang.language = Quickshell.env("WACOM_DECK_LANG") || Lang.language
    readonly property string home: Quickshell.env("HOME")
    readonly property string executable: Quickshell.env("WACOM_DECK_CLI") || home + "/.local/bin/wacom-deck"

    Process {
        id: reader
        command: root.demo ? [root.executable, "pen", "--json", "--demo"] : [root.executable, "pen", "--json"]
        running: true
        stdout: SplitParser {
            onRead: data => {
                try {
                    const value = JSON.parse(data)
                    if (value.version !== 1) return
                    root.monitorEnabled = value.enabled !== false
                    meter.problem = ""
                    meter.sample = value
                } catch (error) {
                    meter.problem = Lang.tr("Lectura no válida")
                }
            }
        }
        onExited: {
            if (root.demo) {
                Qt.quit()
            } else {
                meter.sample = ({})
                meter.problem = Lang.tr("Sin señal · Reconectando")
                retry.restart()
            }
        }
    }
    Timer { id: retry; interval: 2000; onTriggered: reader.running = true }

    PanelWindow {
        id: win
        readonly property string monitor: Hyprland.focusedMonitor ? Hyprland.focusedMonitor.name : ""
        screen: Quickshell.screens.find(s => s.name === win.monitor) || Quickshell.screens[0]
        anchors.right: true
        mask: Region {}
        color: "transparent"
        exclusionMode: ExclusionMode.Ignore
        WlrLayershell.layer: WlrLayer.Overlay
        WlrLayershell.namespace: "wacom-deck-pen"
        WlrLayershell.keyboardFocus: WlrKeyboardFocus.None
        implicitWidth: meter.implicitWidth + 20
        implicitHeight: meter.implicitHeight
        visible: root.monitorEnabled

        PenMeter { id: meter; demo: root.demo }

        FileView {
            path: (Quickshell.env("XDG_STATE_HOME") || root.home + "/.local/state") + "/omarchy/current/theme/colors.toml"
            printErrors: false
            watchChanges: true
            onFileChanged: reload()
            onLoaded: {
                for (const line of text().split("\n")) {
                    const match = line.match(/^\s*(background|foreground|accent)\s*=\s*["'](#[a-fA-F0-9]{6})["']/)
                    if (!match) continue
                    if (match[1] === "background") meter.surface = match[2]
                    if (match[1] === "foreground") meter.ink = match[2]
                    if (match[1] === "accent") meter.accent = match[2]
                }
            }
        }
    }
}
