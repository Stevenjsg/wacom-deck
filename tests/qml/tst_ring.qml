import QtQuick
import QtTest
import "../../ui" as DeckUI

Item {
    width: 350; height: 120
    DeckUI.Feed { id: feed }
    DeckUI.RingNotice { id: notice; snapshot: feed.ring; visible: feed.ringVisible }

    TestCase {
        name: "TouchRing"
        when: windowShown
        function initTestCase() { DeckUI.Lang.language = "es" }
        function init() { feed.close() }
        function send(mode, center, extra = {}) {
            feed.update(JSON.stringify(Object.assign({
                version: 1, connected: true, hyprland: true, profile: "Krita", class: "krita",
                focus_id: 1, buttons: Array(8).fill({}), map_visible: false, read_only: false,
                center: center, mode: mode, total: 4, label: ["Pincel", "Zoom", "Rotar", "Capas"][mode-1]
            }, extra)))
        }
        function test_physicalLedQuadrants() {
            const ticks = findChild(notice, "ringTicks")
            // Coordenadas de pantalla relativas al centro. El eje Y crece hacia abajo.
            const quadrants = [[-1, 1], [-1, -1], [1, -1], [1, 1]]
            for (let mode = 1; mode <= 4; mode++) {
                send(mode === 1 ? 4 : mode - 1, true)
                send(mode, false)
                verify(notice.visible)
                let count = 0
                for (let i = 0; i < ticks.count; i++) {
                    const tick = ticks.itemAt(i)
                    if (!tick.visible || !tick.selected) continue
                    const point = tick.mapToItem(tick.parent, tick.width / 2, 0)
                    compare(Math.sign(point.x - tick.parent.width / 2), quadrants[mode - 1][0])
                    compare(Math.sign(point.y - tick.parent.height / 2), quadrants[mode - 1][1])
                    count++
                }
                compare(count, 9)
            }
        }
        function test_shortPressAndTimeout() {
            send(1, false)
            send(1, true)
            verify(!notice.visible)
            send(2, false)
            verify(notice.visible)
            compare(findChild(notice, "modeLabel").text, "Zoom")
            compare(feed.expiry.interval, 1500)
            wait(800)
            send(2, true)
            send(3, false)
            compare(findChild(notice, "modeLabel").text, "Rotar")
            wait(850)
            verify(notice.visible)
            send(3, false, {position: 5})
            tryCompare(notice, "visible", false, 1100)
        }
        function test_customDurationFromProfile() {
            const profile = {settings: {ring: {notification_ms: 120}}}
            send(1, true, profile)
            send(2, false, profile)
            verify(notice.visible)
            compare(feed.expiry.interval, 120)
            tryCompare(notice, "visible", false, 600)
            send(2, true)
            send(3, false)
            compare(feed.expiry.interval, 1500)
        }
        function test_wrapAndMapPriority() {
            send(4, true)
            send(1, false)
            verify(notice.visible)
            send(1, false, {map_visible:true})
            verify(feed.showing)
            verify(!notice.visible)
            send(1, false)
            verify(!notice.visible)
        }
        function test_longPressAndObserver() {
            send(2, true)
            send(2, true, {map_visible:true})
            send(2, false)
            verify(!notice.visible)
            send(2, true, {read_only:true})
            send(3, false, {read_only:true})
            verify(!notice.visible)
        }
        function test_recreateAfterResume() {
            send(2, false, {map_visible:true})
            verify(feed.available && feed.showing)
            send(2, false, {hyprland:false})
            verify(!feed.available && !feed.showing)
            send(2, false, {focus_id:3})
            verify(feed.available && !feed.ringVisible)
            send(2, false, {focus_id:3, map_visible:true})
            verify(feed.showing)
        }
        function test_cancelAndReconnect() {
            for (const change of [{connected:false}, {hyprland:false}, {profile:null},
                                   {focus_id:2}, {class:"other"}, {read_only:true}]) {
                send(1, true)
                send(2, false)
                verify(notice.visible)
                send(2, false, change)
                verify(!notice.visible)
                feed.close()
                send(3, false)
                verify(!notice.visible)
            }
        }
    }
}
