pragma ComponentBehavior: Bound
import QtQuick

Rectangle {
    id: notice
    property var snapshot: ({})
    property color surface: "#121212"
    property color ink: "#bebebe"
    property color accent: "#e68e0d"
    property bool demo: false
    implicitWidth: 326
    implicitHeight: 88
    color: surface
    border.color: Qt.alpha(ink, 0.21)

    component Label: Text {
        color: notice.ink
        font.family: "sans-serif"
        textFormat: Text.PlainText
        elide: Text.ElideRight
    }

    Item {
        x: 16; y: 14; width: 60; height: 60
        Repeater {
            objectName: "ringTicks"
            model: (notice.snapshot.total || 4) * 10
            delegate: Item {
                required property int index
                width: 60; height: 60
                visible: index % 10 !== 0
                // La PTH-660 empieza a las seis y avanza en sentido horario.
                rotation: 180 + index * 36 / (notice.snapshot.total || 4)
                readonly property bool selected: Math.floor(index / 10) + 1 === notice.snapshot.mode
                Rectangle {
                    anchors.horizontalCenter: parent.horizontalCenter
                    width: parent.selected ? 3 : 2
                    height: parent.selected ? 8 : 5
                    radius: 1
                    color: parent.selected ? notice.accent : Qt.alpha(notice.ink, 0.38)
                }
            }
        }
        Label {
            anchors.centerIn: parent
            text: notice.snapshot.mode || ""
            color: notice.accent
            font.pixelSize: 22
            font.bold: true
        }
    }
    Label {
        x: 94; y: 18; width: parent.width - x - 60
        text: (notice.snapshot.profile || "") + "  ·  " + (notice.demo ? Lang.tr("Vista previa") : notice.snapshot.device?.relative ? "Dial " + notice.snapshot.dial : "Touch Ring")
        font.pixelSize: 13
        color: Qt.alpha(notice.ink, 0.82)
    }
    Label {
        anchors.right: parent.right
        anchors.rightMargin: 18
        y: 18
        text: notice.snapshot.mode ? notice.snapshot.mode + "/" + notice.snapshot.total : ""
        color: notice.accent
        font.pixelSize: 13
        font.bold: true
    }
    Label {
        objectName: "modeLabel"
        x: 94; y: 39; width: parent.width - x - 18
        text: notice.snapshot.label || ""
        font.pixelSize: 21
        font.bold: true
        fontSizeMode: Text.HorizontalFit
        minimumPixelSize: 14
    }
}
