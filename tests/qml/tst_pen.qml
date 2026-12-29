import QtQuick
import QtTest
import "../../ui" as DeckUI

Item {
    width: 360
    height: 360
    DeckUI.PenMeter { id: meter }

    TestCase {
        name: "PenMeter"
        when: windowShown
        function initTestCase() { DeckUI.Lang.language = "es" }
        function init() {
            meter.sample = { tool: "pen", in_range: true, proximity: true, contact: true,
                x: 22400, y: 14800, x_max: 44800, y_max: 29600, tilt_x: -10, tilt_y: 21,
                pressure: 4096, pressure_max: 8191, percent: 50, distance: 0, button: 2 }
            meter.problem = ""
        }
        function test_pressureAndPosition() {
            compare(findChild(meter, "pressureBar").width, 152)
            const marker = findChild(meter, "penPoint")
            verify(marker.visible)
            compare(marker.x + marker.width / 2, 74.5)
            verify(findChild(meter, "side2").down)
            verify(!findChild(meter, "side1").down)
        }
        function test_eraserAndExit() {
            const normal = meter.tool
            meter.sample = Object.assign({}, meter.sample, {tool:"eraser"})
            verify(normal !== meter.tool)
            meter.sample = {in_range:false, proximity:false}
            compare(meter.pressure, 0)
            verify(!findChild(meter, "penPoint").visible)
            verify(!findChild(meter, "side2").down)
        }
        function test_activeArea() {
            const zone = findChild(meter, "penZone")
            verify(!zone.visible)
            meter.zone = [0, 11, 224, 126, 224, 148]
            verify(zone.visible)
            compare(zone.width, 150)
            fuzzyCompare(zone.y, 99 * 11 / 148, 0.01)
            fuzzyCompare(zone.height, 99 * 126 / 148, 0.01)
            meter.zone = null
            verify(!zone.visible)
        }
        function test_disconnect() {
            meter.problem = "Sin señal"
            compare(meter.status, "Sin señal")
            compare(meter.pressure, 0)
            verify(!meter.active)
        }
    }
}
