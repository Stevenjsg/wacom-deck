import QtQuick
import QtTest
import "../../ui" as DeckUI

Item {
    width: 400; height: 520
    DeckUI.Feed { id: feed }
    DeckUI.Radial { id: radial; menu: feed.menu; visible: feed.choosing }

    TestCase {
        name: "Radial"
        when: windowShown
        function initTestCase() { DeckUI.Lang.language = "es" }
        function init() { feed.close() }
        function send(menu, extra = {}) {
            feed.update(JSON.stringify(Object.assign({
                version: 1, connected: true, hyprland: true, profile: "Krita", class: "krita",
                focus_id: 1, buttons: Array(8).fill({}), map_visible: false, read_only: false,
                center: false, mode: 1, total: 4, label: "Pincel", menu: menu
            }, extra)))
        }
        function items(count) {
            return Array.from({length: count}, (_, i) => ({name: "Acción " + (i + 1), keys: ["KEY_LEFTCTRL", "KEY_" + i]}))
        }
        function test_openSelectAndClose() {
            send(null)
            verify(!feed.choosing)
            send({selected: null, items: items(4)})
            verify(feed.choosing && !feed.showing)
            compare(radial.selected, -1)
            verify(findChild(radial, "menuCenter").text.startsWith("Gira"))
            send({selected: 2, items: items(4)})
            verify(findChild(radial, "sector2").chosen)
            verify(!findChild(radial, "sector1").chosen)
            compare(findChild(radial, "menuCenter").text, "LEFTCTRL + 1")
            send(null)
            verify(!feed.choosing)
            // El último menú se conserva para la animación de cierre.
            compare(radial.items.length, 4)
        }
        function test_sectorsFollowTheRing() {
            for (const total of [2, 3, 5, 8]) {
                send({selected: 1, items: items(total)})
                for (let i = 0; i < total; i++) {
                    const sector = findChild(radial, "sector" + (i + 1))
                    const x = sector.x + sector.width / 2 - radial.width / 2
                    const y = sector.y + sector.height / 2 - radial.height / 2
                    const angle = (Math.atan2(x, -y) * 180 / Math.PI + 360) % 360
                    fuzzyCompare(angle, i * 360 / total, 0.5)
                    verify(sector.x >= 0 && sector.x + sector.width <= radial.width)
                    verify(sector.y >= 0 && sector.y + sector.height <= radial.height)
                }
            }
        }
        function test_menuHidesMapAndDisconnectCloses() {
            send({selected: 1, items: items(4)}, {map_visible: true})
            verify(feed.choosing && !feed.showing)
            for (const field of ["connected", "hyprland", "profile"]) {
                send({selected: 1, items: items(4)})
                verify(feed.choosing)
                send({selected: 1, items: items(4)}, {[field]: null})
                verify(!feed.choosing)
            }
            send({selected: null, items: []})
            verify(!feed.choosing)
        }
    }
}
