import QtQuick
import QtTest
import "../../ui" as DeckUI

Item {
    id: root
    width: 400
    height: 520
    DeckUI.Feed { id: feed }
    DeckUI.Deck { id: card; snapshot: feed.snapshot }

    TestCase {
        name: "ExpressKeys"
        when: windowShown
        function initTestCase() { DeckUI.Lang.language = "es" }

        function state() {
            const buttons = []
            for (let i = 1; i <= 8; i++) {
                buttons.push({ number: i, name: "Tecla " + i, keys: ["KEY_LEFTCTRL", "KEY_Z"],
                    pressed: false, touched: false })
            }
            return { version: 1, connected: true, hyprland: true, profile: "Krita",
                map_visible: true, center: false, buttons: buttons }
        }

        function test_centerWarning() {
            const data = state()
            data.map_visible = false
            data.center = true
            data.center_warning = true
            feed.update(JSON.stringify(data))
            verify(feed.warning && !feed.showing)
            // Sin perfil no hay mapa, pero la tableta se desconecta igual.
            data.profile = null
            data.buttons = []
            feed.update(JSON.stringify(data))
            verify(feed.warning && !feed.available)
            data.center_warning = false
            feed.update(JSON.stringify(data))
            verify(!feed.warning)
            data.center_warning = true
            data.connected = false
            feed.update(JSON.stringify(data))
            verify(!feed.warning)
        }
        function test_bluetoothReadOnlyMap() {
            const data = state()
            data.device = {code:"PTH-660",keys:8,modes:4}
            data.transport = "bluetooth"
            data.read_only = true
            data.experimental = true
            data.buttons[1].pressed = true
            feed.update(JSON.stringify(data))
            verify(feed.available && feed.showing)
            verify(findChild(card, "button2").down)
            data.buttons[1].pressed = false
            data.map_visible = false
            feed.update(JSON.stringify(data))
            verify(!feed.showing)
            data.center = true
            data.map_visible = true
            feed.update(JSON.stringify(data))
            verify(feed.showing)
            data.connected = false
            feed.update(JSON.stringify(data))
            verify(!feed.available && !feed.showing)
        }

        function test_battery() {
            const data = state()
            const label = findChild(card, "battery")
            feed.update(JSON.stringify(data))
            verify(!label.visible)
            data.battery = {percent: 82, charging: false}
            feed.update(JSON.stringify(data))
            verify(label.visible && !card.batteryLow)
            compare(label.text, "Batería 82 %")
            data.battery = {percent: 20, charging: false}
            feed.update(JSON.stringify(data))
            verify(card.batteryLow)
            compare(label.color, card.accent)
            data.battery.charging = true
            feed.update(JSON.stringify(data))
            verify(!card.batteryLow)
            compare(label.text, "Cargando 20 %")
            data.battery = null
            feed.update(JSON.stringify(data))
            verify(!label.visible)
        }

        function test_smallPad() {
            const data = state()
            data.buttons = data.buttons.slice(0,4)
            data.device = {code:"CTL-4100",keys:4,modes:0}
            data.total = 0
            feed.update(JSON.stringify(data))
            verify(feed.showing)
            compare(card.buttons.length,4)
            verify(!findChild(card,"ringMode").visible)
            verify(card.implicitHeight < 320)
        }
        function test_contactAndPress() {
            const data = state()
            data.buttons[2].touched = true
            feed.update(JSON.stringify(data))
            verify(feed.showing)
            const row = findChild(card, "button3")
            verify(row !== null)
            verify(row.contact)
            verify(!row.down)
            data.buttons[2].pressed = true
            feed.update(JSON.stringify(data))
            verify(row.down)
            tryCompare(row, "color", card.accent)
            data.buttons[2].touched = false
            data.buttons[2].pressed = false
            data.buttons[7].touched = true
            feed.update(JSON.stringify(data))
            verify(!row.contact)
            verify(findChild(card, "button8").contact)
            verify(feed.showing)
            data.map_visible = false
            feed.update(JSON.stringify(data))
            verify(!feed.showing)
        }

        function test_disconnectAndFocus() {
            for (const field of ["connected", "hyprland", "profile", "map_visible", "version"]) {
                const data = state()
                feed.update(JSON.stringify(data))
                verify(feed.showing)
                data[field] = null
                feed.update(JSON.stringify(data))
                verify(!feed.showing)
            }
            feed.update(JSON.stringify(state()))
            feed.close()
            verify(!feed.showing)
        }

        function test_onlyShowsAuthoritativeMode() {
            const data = state()
            data.mode = 2
            data.total = 4
            data.label = "Zoom"
            data.read_only = true
            feed.update(JSON.stringify(data))
            const label = findChild(card, "ringMode")
            compare(label.text, "Touch Ring")
            data.read_only = false
            feed.update(JSON.stringify(data))
            compare(label.text, "Zoom  ·  2/4")
        }

        function test_labelsAndPalette() {
            compare(card.keyName("KEY_LEFTSHIFT"), "Shift")
            compare(card.keyName("KEY_SPACE"), "Espacio")
            compare(card.keyName("KEY_F12"), "F12")
            card.accent = "#003088"
            compare(card.contrastInk, Qt.color("#ffffff"))
            card.accent = "#ffcc66"
            compare(card.contrastInk, Qt.color("#111111"))
        }
    }
}
