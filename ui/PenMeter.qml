pragma ComponentBehavior: Bound
import QtQuick

Rectangle {
    id: card
    property var sample: ({})
    property bool demo: false
    // Zona útil en milímetros: x, y, ancho, alto y medidas de la tableta.
    property var zone: null
    property string problem: ""
    property color surface: "#121212"
    property color ink: "#bebebe"
    property color accent: "#e68e0d"
    readonly property color soft: Qt.alpha(ink, 0.12)
    readonly property bool active: sample.in_range === true && !problem
    readonly property real pressure: active ? sample.percent / 100 : 0
    readonly property string tool: active && sample.tool === "eraser" ? Lang.tr("Goma") : Lang.tr("Lápiz")
    readonly property string status: problem || (!sample.proximity ? Lang.tr("Acerca el lápiz")
        : !active ? Lang.tr("En proximidad") : sample.contact ? Lang.tr("Contacto") : Lang.tr("En el aire"))
    implicitWidth: 344
    implicitHeight: 348
    color: surface
    border.color: Qt.alpha(ink, 0.24)

    component Label: Text {
        color: card.ink
        font.pixelSize: 14
        font.family: "sans-serif"
        textFormat: Text.PlainText
        elide: Text.ElideRight
    }
    Label {
        x: 20; y: 17
        text: card.tool
        font.bold: true
        font.pixelSize: 19
    }
    Label {
        anchors.right: parent.right
        anchors.rightMargin: 20
        y: 21; width: 205
        horizontalAlignment: Text.AlignRight
        text: card.status
        font.bold: card.active && !!card.sample.contact
        color: card.active ? card.accent : card.ink
    }
    Rectangle { x: 20; y: 54; width: 304; height: 1; color: card.soft }
    Label { x: 20; y: 73; text: Lang.tr("Presión") }
    Label {
        x: 20; y: 94
        text: card.active ? card.sample.pressure + " / " + card.sample.pressure_max : "—"
        font.pixelSize: 12
        font.family: "monospace"
    }
    Label {
        anchors.right: parent.right
        anchors.rightMargin: 20
        y: 70; font.pixelSize: 30; font.bold: true
        text: (card.pressure * 100).toLocaleString(Qt.locale(), 'f', 1) + " %"
    }
    Rectangle {
        x: 20; y: 122; width: 304; height: 8; radius: 4; color: card.soft
        Rectangle {
            objectName: "pressureBar"
            width: parent.width * card.pressure
            height: parent.height; radius: 4; color: card.accent
        }
    }

    Rectangle {
        id: tablet
        x: 20; y: 155; width: 150; height: 99
        color: Qt.alpha(card.ink, 0.04)
        border.color: Qt.alpha(card.ink, 0.3)
        radius: 4
        Repeater {
            model: 3
            delegate: Rectangle {
                required property int index
                x: Math.round((index+1)*tablet.width/4)
                y: 1; width: 1; height: tablet.height - 2
                color: card.soft
            }
        }
        Repeater {
            model: 2
            delegate: Rectangle {
                required property int index
                y: Math.round((index+1)*tablet.height/3)
                x: 1; width: tablet.width - 2; height: 1
                color: card.soft
            }
        }
        Rectangle {
            objectName: "penZone"
            visible: !!card.zone
            x: card.zone ? tablet.width * card.zone[0] / card.zone[4] : 0
            y: card.zone ? tablet.height * card.zone[1] / card.zone[5] : 0
            width: card.zone ? tablet.width * card.zone[2] / card.zone[4] : 0
            height: card.zone ? tablet.height * card.zone[3] / card.zone[5] : 0
            color: Qt.alpha(card.accent, 0.08)
            border.color: Qt.alpha(card.accent, 0.45)
            radius: 3
        }
        Rectangle {
            objectName: "penPoint"
            visible: card.active
            width: 10 + 10 * card.pressure
            height: width; radius: width/2
            color: card.sample.contact ? card.accent : card.surface
            border.color: card.accent; border.width: 2
            x: (card.active ? (tablet.width-1) * card.sample.x / card.sample.x_max : 0) - width/2
            y: (card.active ? (tablet.height-1) * card.sample.y / card.sample.y_max : 0) - height/2
        }
    }
    Label { x: 191; y: 156; text: Lang.tr("Inclinación") }
    Label {
        x: 191; y: 178; font.family: "monospace"; font.pixelSize: 13
        text: card.active ? "X " + card.sample.tilt_x + "°  Y " + card.sample.tilt_y + "°" : "—"
    }
    Label { x: 191; y: 211; text: Lang.tr("Distancia") }
    Label {
        x: 191; y: 233; font.family: "monospace"; font.pixelSize: 13
        text: card.active ? card.sample.distance + " / 63" : "—"
    }
    Rectangle { x: 20; y: 275; width: 304; height: 1; color: card.soft }
    Label {
        x: 20; y: 295
        text: card.demo ? Lang.tr("Simulación") : Lang.tr("Botones laterales")
        font.bold: true
    }
    Repeater {
        model: 3
        delegate: Rectangle {
            id: side
            required property int index
            visible: index < 2 || down
            readonly property bool down: card.active && card.sample.button === index + 1
            objectName: "side" + (index + 1)
            x: (card.sample.button === 3 ? 198 : 242) + index * 44; y: 289; height: 30; width: 38
            radius: 4
            border.color: down ? card.accent : card.soft
            color: down ? Qt.alpha(card.accent, 0.22) : card.soft
            Label {
                anchors.centerIn: parent
                text: side.index + 1
                font.bold: parent.down
            }
        }
    }
    Label {
        x: 20; y: 325; font.pixelSize: 11
        text: card.active ? "X " + card.sample.x + "    Y " + card.sample.y : "Wacom Deck  ·  " + (card.sample.model || "Intuos Pro")
    }
}
