pragma ComponentBehavior: Bound
import QtQuick
import QtQuick.Layouts

ColumnLayout {
    id: lab
    required property color ink
    required property color accent
    required property color surface
    required property var reference
    readonly property color soft: Qt.alpha(ink, 0.72)
    readonly property color grid: Qt.alpha(ink, 0.16)
    readonly property var initial: reference ?? [0.5, 0.5]
    property var control: initial
    property real pressure: 0
    property string input: Lang.tr("Dibuja en el recuadro")
    property var samples: []
    property bool newStroke: true
    property bool empty: true
    spacing: 12

    function response(p, mid) {
        return p <= mid[0] ? p * mid[1] / mid[0]
            : mid[1] + (p - mid[0]) * (1 - mid[1]) / (1 - mid[0])
    }
    function percent(p) { return Math.round(100 * p) + " %" }
    function movePoint(x, y) {
        control = [Math.max(0.01, Math.min(0.99, Math.round(x * 100) / 100)),
                   Math.max(0, Math.min(1, Math.round(y * 100) / 100))]
    }
    function clear() {
        samples = []
        empty = true
        pressure = 0
        input = Lang.tr("Dibuja en el recuadro")
        newStroke = true
        paper.redraw()
    }
    function add(x, y, p) {
        if (x < 0 || x > 1 || y < 0 || y > 1 || !(p > 0)) {
            newStroke = true
            return
        }
        pressure = Math.min(1, p)
        if (samples.length >= 4096) {
            samples.splice(0, 512)
            paper.drawn = 0
        }
        samples.push({x:x, y:y, p:pressure, start:newStroke})
        newStroke = false
        empty = false
        paper.requestPaint()
    }
    onControlChanged: { graph.requestPaint(); paper.redraw() }
    onInkChanged: { graph.requestPaint(); paper.redraw() }
    onAccentChanged: graph.requestPaint()

    component Label: Text {
        color: lab.ink
        font.pixelSize: 14
        font.family: "sans-serif"
        textFormat: Text.PlainText
        elide: Text.ElideRight
    }
    RowLayout {
        spacing: 18
        ColumnLayout {
            spacing: 10
            Label { text: Lang.tr("Curva de prueba"); font.bold: true }
            Rectangle {
                implicitWidth: 214; implicitHeight: 214
                color: Qt.tint(lab.surface, Qt.alpha(lab.ink, 0.04))
                border.color: lab.grid
                radius: 6
                Canvas {
                    id: graph
                    objectName: "pressureGraph"
                    anchors.fill: parent
                    anchors.margins: 12
                    onPaint: {
                        const ctx = getContext("2d")
                        ctx.clearRect(0, 0, width, height)
                        ctx.strokeStyle = lab.grid
                        ctx.lineWidth = 1
                        ctx.beginPath()
                        for (let i = 0; i <= 4; i++) {
                            ctx.moveTo(i*width/4, 0); ctx.lineTo(i*width/4, height)
                            ctx.moveTo(0, i*height/4); ctx.lineTo(width, i*height/4)
                        }
                        ctx.stroke()
                        for (const mid of [lab.initial, lab.control]) {
                            ctx.strokeStyle = mid === lab.control ? lab.accent : lab.soft
                            ctx.lineWidth = mid === lab.control ? 3 : 1.5
                            ctx.beginPath()
                            ctx.moveTo(0, height)
                            ctx.lineTo(mid[0]*width, (1-mid[1])*height)
                            ctx.lineTo(width, 0)
                            ctx.stroke()
                        }
                    }
                    Rectangle {
                        x: lab.control[0] * graph.width - width/2
                        y: (1 - lab.control[1]) * graph.height - height/2
                        width: 16; height: 16; radius: 8
                        color: lab.accent
                        border.color: lab.surface; border.width: 2
                    }
                    MouseArea {
                        anchors.fill: parent
                        preventStealing: true
                        cursorShape: Qt.CrossCursor
                        onPressed: event => lab.movePoint(event.x / width, 1 - event.y / height)
                        onPositionChanged: event => lab.movePoint(event.x / width, 1 - event.y / height)
                    }
                }
            }
            Label { text: Lang.tr("Punto    ") + lab.percent(lab.control[0]) + "  →  " + lab.percent(lab.control[1]) }
        }
        ColumnLayout {
            spacing: 10
            Layout.fillWidth: true
            Label { Layout.fillWidth: true; text: lab.input; font.bold: true }
            Rectangle {
                Layout.fillWidth: true
                implicitHeight: 214
                color: Qt.tint(lab.surface, Qt.alpha(lab.ink, 0.04))
                border.color: lab.grid
                radius: 6
                Label {
                    visible: lab.empty
                    width: parent.width - 30
                    anchors.centerIn: parent
                    horizontalAlignment: Text.AlignHCenter
                    wrapMode: Text.WordWrap
                    color: lab.soft
                    text: Lang.tr("Usa el lápiz o arrastra el ratón hacia arriba para simular más presión.")
                }
                Canvas {
                    id: paper
                    objectName: "pressurePaper"
                    anchors.fill: parent
                    anchors.margins: 2
                    property int drawn: 0
                    function redraw() { drawn = 0; requestPaint() }
                    onCanvasSizeChanged: redraw()
                    onAvailableChanged: if (available) redraw()
                    onPaint: {
                        const ctx = getContext("2d")
                        if (!drawn) ctx.clearRect(0, 0, width, height)
                        ctx.strokeStyle = lab.ink
                        ctx.lineCap = "round"
                        // Al dibujar, pintar solo los segmentos nuevos.
                        for (let i = drawn; i < lab.samples.length; i++) {
                            const s = lab.samples[i]
                            const prev = s.start || !i ? s : lab.samples[i-1]
                            ctx.lineWidth = 1 + 22 * lab.response(s.p, lab.control)
                            ctx.beginPath()
                            ctx.moveTo(prev.x * width, prev.y * height)
                            ctx.lineTo(s.x * width + 0.01, s.y * height)
                            ctx.stroke()
                        }
                        drawn = lab.samples.length
                    }
                    PointHandler {
                        acceptedButtons: Qt.AllButtons
                        acceptedDevices: PointerDevice.Stylus | PointerDevice.Mouse
                        onActiveChanged: if (!active) lab.newStroke = true
                        onPointChanged: {
                            if (!active) return
                            const stylus = point.device.type === PointerDevice.Stylus
                            const x = point.position.x / paper.width
                            const y = point.position.y / paper.height
                            const buttons = point.pressedButtons
                            lab.input = stylus ? (point.device.pointerType === PointerDevice.Eraser ? Lang.tr("Goma") : Lang.tr("Lápiz")) : Lang.tr("Ratón · Simulación")
                            if (buttons & Qt.RightButton) lab.input += Lang.tr(" · Derecho")
                            if (buttons & Qt.MiddleButton) lab.input += Lang.tr(" · Central")
                            if (buttons & Qt.LeftButton) lab.add(x, y, stylus ? point.pressure : 1-y)
                            else lab.newStroke = true
                        }
                    }
                }
            }
            Label {
                Layout.fillWidth: true
                text: Lang.tr("Entrada ") + lab.percent(lab.pressure) + Lang.tr("    →    Salida ") + lab.percent(lab.response(lab.pressure, lab.control))
            }
        }
    }
    Label {
        Layout.fillWidth: true
        wrapMode: Text.WordWrap
        color: lab.soft
        text: (lab.reference ? Lang.tr("Referencia de Krita    ") + lab.percent(lab.initial[0]) + " → " + lab.percent(lab.initial[1]) + ". "
                             : Lang.tr("Referencia lineal. No se encontró una curva compatible de Krita. "))
            + Lang.tr("Arrastra el punto para recalcular los trazos. La simulación une los puntos con rectas.")
    }
}
