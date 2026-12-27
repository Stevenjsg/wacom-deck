pragma ComponentBehavior: Bound
import QtQuick
import Quickshell
import Quickshell.Io
import Quickshell.Hyprland
import Quickshell.Wayland

PanelWindow {
    id: win
    required property Feed feed
    property bool demo: false
    readonly property string home: Quickshell.env("HOME")
    readonly property string current: (Quickshell.env("XDG_STATE_HOME") || home + "/.local/state") + "/omarchy/current"
    readonly property string monitor: Hyprland.focusedMonitor ? Hyprland.focusedMonitor.name : ""
    screen: Quickshell.screens.find(s => s.name === win.monitor) || Quickshell.screens[0]
    anchors.left: true
    mask: Region {}
    color: "transparent"
    exclusionMode: ExclusionMode.Ignore
    WlrLayershell.layer: WlrLayer.Overlay
    WlrLayershell.namespace: "wacom-deck"
    WlrLayershell.keyboardFocus: WlrKeyboardFocus.None

    readonly property real factor: !screen ? 1 : Math.min(baseSize / 12,
        (screen.width - 40) / card.implicitWidth, (screen.height - 70) / card.implicitHeight)
    property int baseSize: 12
    implicitWidth: 20 + Math.ceil(Math.max(card.implicitWidth, radial.implicitWidth) * factor)
    implicitHeight: Math.ceil(Math.max(card.implicitHeight, radial.implicitHeight) * factor)
    visible: feed.warning || feed.showing || card.opacity > 0 || feed.choosing || radial.opacity > 0 || feed.ringVisible

    FileView {
        path: win.current + "/theme.generation"
        printErrors: false
        watchChanges: true
        onFileChanged: { reload(); colors.reload() }
    }
    FileView {
        id: colors
        path: win.current + "/theme/colors.toml"
        printErrors: false
        watchChanges: true
        onFileChanged: reload()
        onLoaded: {
            const lines = text().split("\n")
            for (const line of lines) {
                const match = line.match(/^\s*(background|foreground|accent)\s*=\s*["'](#[a-fA-F0-9]{6})["']/)
                if (!match) continue
                if (match[1] === "background") card.surface = match[2]
                if (match[1] === "foreground") card.ink = match[2]
                if (match[1] === "accent") card.accent = match[2]
            }
        }
    }
    FileView {
        path: (Quickshell.env("XDG_CONFIG_HOME") || win.home + "/.config") + "/omarchy/shell.toml"
        printErrors: false
        watchChanges: true
        onFileChanged: reload()
        onLoaded: {
            const match = text().match(/^\s*base-size\s*=\s*(\d+)/m)
            win.baseSize = match ? Math.max(10, Number(match[1])) : 12
        }
    }
    CenterNotice {
        x: 20
        anchors.verticalCenter: parent.verticalCenter
        scale: win.factor
        transformOrigin: Item.Left
        visible: win.feed.warning
        surface: card.surface
        ink: card.ink
        accent: card.accent
    }
    RingNotice {
        x: 20
        anchors.verticalCenter: parent.verticalCenter
        scale: win.factor
        transformOrigin: Item.Left
        visible: win.feed.ringVisible && !win.feed.warning
        snapshot: win.feed.ring
        surface: card.surface
        ink: card.ink
        accent: card.accent
        demo: win.demo
    }
    Radial {
        id: radial
        visible: !win.feed.warning
        x: 20
        anchors.verticalCenter: parent.verticalCenter
        menu: win.feed.menu
        surface: card.surface
        ink: card.ink
        accent: card.accent
        keyName: card.keyName
        transformOrigin: Item.Left
        scale: win.factor
        opacity: win.feed.choosing ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 90; easing.type: Easing.OutCubic } }
    }
    Deck {
        id: card
        x: 20
        snapshot: win.feed.snapshot
        demo: win.demo
        transformOrigin: Item.TopLeft
        scale: win.factor
        visible: !win.feed.ringVisible && !win.feed.choosing && !win.feed.warning
        opacity: win.feed.showing ? 1 : 0
        Behavior on opacity { NumberAnimation { duration: 105; easing.type: Easing.OutCubic } }
    }
}
