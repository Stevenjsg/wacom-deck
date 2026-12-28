pragma ComponentBehavior: Bound
import QtQuick

// El componente visual no depende de la tableta ni de Wayland.
Rectangle {
    id: deck
    property var snapshot: ({})
    property color surface: "#121212"
    property color ink: "#bebebe"
    property color accent: "#e68e0d"
    property bool demo: false
    readonly property color line: mix(surface, ink, 0.19)
    readonly property color dim: mix(surface, ink, 0.8)
    readonly property color raised: mix(surface, ink, 0.075)
    readonly property color contrastInk: 0.299 * accent.r + 0.587 * accent.g + 0.114 * accent.b > 0.56 ? "#111111" : "#ffffff"
    readonly property var buttons: snapshot.buttons || []
    implicitWidth: 386
    readonly property int splitAt: Math.ceil(buttons.length / 2)
    readonly property var battery: snapshot.battery ?? null
    readonly property bool batteryLow: battery !== null && !battery.charging && battery.percent <= 20
    readonly property bool hasRing: snapshot.total !== 0
    readonly property int ringTop: 84 + splitAt * 39
    implicitHeight: 118 + buttons.length * 39 + (hasRing ? 72 : 0)
    color: surface
    border.color: line

    function mix(a: color, b: color, f: real): color {
        return Qt.rgba(a.r + (b.r-a.r)*f, a.g + (b.g-a.g)*f, a.b + (b.b-a.b)*f, 1)
    }

    function keyName(code: string): string {
        const name = code.replace(/^KEY_/, "")
        const aliases = { LEFTCTRL:"Ctrl", RIGHTCTRL:"Ctrl", LEFTSHIFT:"Shift", RIGHTSHIFT:"Shift",
            LEFTALT:"Alt", RIGHTALT:"Alt Gr", LEFTMETA:"Super", RIGHTMETA:"Super",
            SPACE:Lang.tr("Espacio"), ESC:"Esc", ENTER:Lang.tr("Intro"), PAGEUP:Lang.tr("Re Pág"), PAGEDOWN:Lang.tr("Av Pág"),
            BACKSPACE:Lang.tr("Retroceso"), LEFTBRACE:"[", RIGHTBRACE:"]", MINUS:"-", EQUAL:"=" }
        return aliases[name] || name
    }

    component Label: Text {
        textFormat: Text.PlainText
        color: deck.ink
        font.pixelSize: 15
        font.family: "sans-serif"
        elide: Text.ElideRight
        verticalAlignment: Text.AlignVCenter
    }

    // El icono reproduce la disposición de botones y anillo de la Intuos.
    Rectangle {
        x: 21; y: 20; width: 30; height: 22
        radius: 3
        color: "transparent"
        border.width: 2
        border.color: deck.accent
        Rectangle { x: 9; y: 1; width: 1; height: 20; color: deck.accent }
        Rectangle { x: 3; y: 8; width: 5; height: 5; radius: 3; color: deck.accent }
    }
    Label {
        x: 62; y: 0; height: 62
        text: "Wacom Deck"
        font.pixelSize: 17
        font.bold: true
    }
    Label {
        id: app
        anchors.right: parent.right
        anchors.rightMargin: 22
        width: Math.min(150, implicitWidth)
        height: 62
        text: deck.snapshot.profile || ""
        font.bold: true
        font.pixelSize: 14
    }
    Rectangle {
        anchors.right: app.left
        anchors.rightMargin: 8
        y: 28; width: 6; height: 6; radius: 3
        color: deck.accent
    }
    Rectangle { x: 20; y: 61; height: 1; width: parent.width - 40; color: deck.line }

    Repeater {
        model: deck.buttons.length
        delegate: Rectangle {
            id: row
            required property int index
            readonly property var button: deck.buttons[index] || ({})
            readonly property bool down: !!button.pressed
            readonly property bool contact: !!button.touched
            readonly property color labelColor: down ? deck.contrastInk : deck.ink
            objectName: "button" + (index + 1)
            x: 12; y: 73 + index * 39 + (deck.hasRing && index >= deck.splitAt ? 72 : 0)
            width: deck.width - 24; height: 38
            color: down ? deck.accent : contact ? deck.mix(deck.surface, deck.accent, 0.14) : deck.surface
            Behavior on color { ColorAnimation { duration: 70 } }
            Rectangle {
                x: 9; y: 2; width: 46; height: 34
                radius: 4
                color: row.down ? deck.contrastInk : row.contact ? deck.accent : deck.raised
                border.color: row.contact || row.down ? "transparent" : deck.line
                scale: row.down ? 0.9 : 1
                Behavior on scale { NumberAnimation { duration: 75 } }
                Label {
                    anchors.centerIn: parent
                    text: row.index + 1
                    color: row.down ? deck.accent : row.contact ? deck.contrastInk : deck.dim
                    font.pixelSize: 13
                    font.bold: true
                }
            }
            Label {
                x: 71; height: parent.height
                width: shortcut.x - x - 10
                text: row.button.name || ""
                color: row.labelColor
                font.bold: row.contact || row.down
            }
            Label {
                id: shortcut
                anchors.right: parent.right
                anchors.rightMargin: 12
                height: parent.height
                width: Math.min(148, implicitWidth)
                text: row.button.menu ? Lang.tr("Mantener") : (row.button.keys || []).map(k => deck.keyName(k)).join(" + ")
                horizontalAlignment: Text.AlignRight
                font.family: "monospace"
                font.pixelSize: 12
                color: row.down ? deck.contrastInk : row.contact ? deck.ink : deck.dim
            }
        }
    }

    Item {
        visible: deck.hasRing
        x: 19; y: deck.ringTop; width: 50; height: 50
        Rectangle {
            anchors.fill: parent; radius: 25
            color: deck.raised
            border.color: deck.line
        }
        Repeater {
            model: 32
            delegate: Item {
                required property int index
                width: 50; height: 50
                rotation: index * 360 / 32
                Rectangle {
                    anchors.horizontalCenter: parent.horizontalCenter
                    y: 3; width: 1; height: parent.index % 4 === 0 ? 5 : 2
                    color: parent.index % 4 === 0 ? deck.dim : deck.mix(deck.ink, deck.surface, 0.6)
                }
            }
        }
        Rectangle {
            width: 25; height: 25; radius: 13
            anchors.centerIn: parent
            color: deck.snapshot.center ? deck.accent : deck.surface
            border.color: deck.line
        }
        Rectangle {
            visible: deck.snapshot.position != null
            width: 5; height: 5; radius: 3
            x: 22.5 - 20 * Math.cos((deck.snapshot.position || 0) * Math.PI / 36)
            y: 22.5 - 20 * Math.sin((deck.snapshot.position || 0) * Math.PI / 36)
            color: deck.accent
        }
    }
    Label {
        objectName: "ringMode"
        visible: deck.hasRing
        x: 83; y: deck.ringTop+5; width: deck.width - 104
        text: (deck.snapshot.read_only === false || deck.snapshot.experimental) && deck.snapshot.label
            ? deck.snapshot.label + "  ·  " + deck.snapshot.mode + "/" + deck.snapshot.total
            : "Touch Ring"
        font.bold: true
        font.pixelSize: 14
    }
    Label { visible: deck.hasRing; x: 83; y: deck.ringTop + 27; text: deck.snapshot.device?.relative ? "Dial " + deck.snapshot.dial : deck.snapshot.total === 1 ? "Touch Ring" : Lang.tr("Pulsa el centro para cambiar de modo"); color: deck.dim; font.pixelSize: 13 }
    Rectangle { x: 20; y: deck.height - 35; width: parent.width - 40; height: 1; color: deck.line }
    Label {
        id: model
        x: 21; y: deck.height - 35; height: 35
        text: deck.snapshot.device?.code ?? "INTUOS PRO M"
        font.pixelSize: 10
        font.letterSpacing: 1.4
        font.bold: true
        color: deck.dim
    }
    Label {
        objectName: "battery"
        visible: deck.battery !== null
        anchors.left: model.right
        anchors.leftMargin: 14
        y: deck.height - 35; height: 35
        text: !deck.battery ? "" : (deck.battery.charging ? Lang.tr("Cargando") : Lang.tr("Batería")) + " " + deck.battery.percent + " %"
        font.pixelSize: 12
        font.bold: deck.batteryLow
        color: deck.batteryLow ? deck.accent : deck.dim
    }
    Label {
        anchors.right: parent.right
        anchors.rightMargin: 22
        y: deck.height - 35; height: 35
        text: deck.demo ? Lang.tr("Vista previa") : deck.buttons.some(b => b.pressed) ? Lang.tr("Pulsación") : deck.buttons.some(b => b.touched) ? Lang.tr("Contacto") : "ExpressKeys"
        font.pixelSize: 12
        color: deck.dim
    }
}
