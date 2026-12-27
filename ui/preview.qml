import QtQuick
import Quickshell

ShellRoot {
    id: preview
    readonly property var frames: Quickshell.env("WACOM_DECK_PREVIEW").trim().split("\n")
    readonly property bool menu: Quickshell.env("WACOM_DECK_PREVIEW_KIND") === "menu"
    readonly property bool ring: !menu && frames.length > 1
    Feed { id: model }
    Overlay { feed: model; demo: true }
    Timer {
        id: animation
        // Cada aviso de la simulación debe tener tiempo de desaparecer.
        interval: preview.ring ? Math.min(2147483647, (JSON.parse(preview.frames[0]).settings?.ring?.notification_ms ?? 1500) + 250) : 500
        running: true
        triggeredOnStart: true
        repeat: true
        property int step: 0
        onTriggered: {
            if (preview.menu) {
                if (step < preview.frames.length) model.update(preview.frames[step++])
                else Qt.quit()
                return
            }
            if (preview.ring) {
                if (step >= preview.frames.length) {
                    Qt.quit()
                    return
                }
                model.update(preview.frames[step++])
                model.update(preview.frames[step++])
                return
            }
            const end = JSON.parse(preview.frames[0]).buttons.length * 2
            if (step === end) {
                model.close()
            } else if (step > end) {
                Qt.quit()
            } else {
                const data = JSON.parse(preview.frames[0])
                data.buttons[0].touched = false
                const button = data.buttons[Math.floor(step / 2)]
                button.touched = true
                button.pressed = step % 2 === 1
                model.update(JSON.stringify(data))
            }
            step++
        }
    }
}
