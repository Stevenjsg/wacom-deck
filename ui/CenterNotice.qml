import QtQuick

// Mantener el centro unos tres segundos por Bluetooth inicia el emparejamiento
// y la tableta cierra la conexión (INC-023).
Rectangle {
    id: notice
    property color surface: "#121212"
    property color ink: "#bebebe"
    property color accent: "#e68e0d"
    implicitWidth: 326
    implicitHeight: 88
    color: surface
    border.color: accent
    border.width: 2

    Rectangle {
        x: 20; y: 20; width: 48; height: 48; radius: 24
        color: "transparent"
        border.color: Qt.alpha(notice.ink, 0.38)
        border.width: 5
        Rectangle { anchors.centerIn: parent; width: 18; height: 18; radius: 9; color: notice.accent }
    }
    Text {
        objectName: "centerTitle"
        x: 88; y: 17; width: parent.width - x - 14
        text: Lang.tr("Suelta el centro")
        color: notice.ink
        font.family: "sans-serif"
        font.pixelSize: 21
        font.bold: true
        elide: Text.ElideRight
    }
    Text {
        x: 88; y: 49; width: parent.width - x - 14
        text: Lang.tr("La tableta se va a desconectar")
        color: Qt.alpha(notice.ink, 0.82)
        font.family: "sans-serif"
        font.pixelSize: 13
        elide: Text.ElideRight
    }
}
