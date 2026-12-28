pragma ComponentBehavior: Bound
import QtQuick

// Menú radial. El primer sector está arriba y siguen el sentido horario.
Item {
    id: radial
    property var menu: null
    property color surface: "#121212"
    property color ink: "#bebebe"
    property color accent: "#e68e0d"
    readonly property var items: menu?.items ?? []
    readonly property int selected: (menu?.selected ?? 0) - 1
    readonly property var current: items[selected] ?? null
    readonly property color contrastInk: 0.299 * accent.r + 0.587 * accent.g + 0.114 * accent.b > 0.56 ? "#111111" : "#ffffff"
    readonly property real outer: 188
    readonly property real inner: 72
    implicitWidth: 380
    implicitHeight: 380

    property var keyName: code => code.replace(/^KEY_/, "")

    onSelectedChanged: wheel.requestPaint()
    onItemsChanged: wheel.requestPaint()
    onSurfaceChanged: wheel.requestPaint()
    onInkChanged: wheel.requestPaint()
    onAccentChanged: wheel.requestPaint()

    Canvas {
        id: wheel
        anchors.fill: parent
        onPaint: {
            const ctx = getContext("2d")
            ctx.reset()
            const total = radial.items.length
            if (!total) return
            ctx.translate(width / 2, height / 2)
            const arc = 2 * Math.PI / total
            for (let i = 0; i < total; i++) {
                const start = -Math.PI / 2 + (i - 0.5) * arc
                ctx.beginPath()
                ctx.arc(0, 0, radial.outer, start, start + arc, false)
                ctx.arc(0, 0, radial.inner, start + arc, start, true)
                ctx.closePath()
                ctx.fillStyle = i === radial.selected ? radial.accent : radial.surface
                ctx.fill()
                ctx.lineWidth = 1.5
                ctx.strokeStyle = Qt.alpha(radial.ink, 0.24)
                ctx.stroke()
            }
            ctx.beginPath()
            ctx.arc(0, 0, radial.inner - 5, 0, 2 * Math.PI)
            ctx.fillStyle = radial.surface
            ctx.fill()
            ctx.stroke()
        }
    }

    component Label: Text {
        color: radial.ink
        font.family: "sans-serif"
        textFormat: Text.PlainText
        horizontalAlignment: Text.AlignHCenter
        verticalAlignment: Text.AlignVCenter
        wrapMode: Text.Wrap
        elide: Text.ElideRight
    }

    Repeater {
        model: radial.items.length
        delegate: Label {
            required property int index
            readonly property bool chosen: index === radial.selected
            readonly property real angle: index * 2 * Math.PI / radial.items.length
            readonly property real middle: (radial.outer + radial.inner) / 2
            objectName: "sector" + (index + 1)
            width: radial.items.length > 6 ? 88 : 104
            height: 56
            x: radial.width / 2 + Math.sin(angle) * middle - width / 2
            y: radial.height / 2 - Math.cos(angle) * middle - height / 2
            text: radial.items[index]?.name ?? ""
            color: chosen ? radial.contrastInk : radial.ink
            font.pixelSize: 14
            font.bold: chosen
            maximumLineCount: 3
        }
    }
    Label {
        objectName: "menuCenter"
        anchors.centerIn: parent
        width: 2 * radial.inner - 34
        height: 80
        text: radial.current ? radial.current.keys.map(k => radial.keyName(k)).join(" + ") : Lang.tr("Gira para\nelegir")
        font.family: radial.current ? "monospace" : "sans-serif"
        font.pixelSize: 13
        maximumLineCount: 4
        color: Qt.alpha(radial.ink, 0.85)
    }
}
