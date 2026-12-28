import QtQuick
import QtTest
import "../../ui" as DeckUI

Item {
    width: 970; height: 676
    DeckUI.Feed { id: feed }
    DeckUI.EditorView { id: view }
    SignalSpy { id: saved; target: view; signalName: "saveRequested" }
    TestCase {
        name: "Lang"
        when: windowShown
        function data(language) {
            const buttons = {}
            for (let i=1; i<=8; i++) buttons[i] = {name:"Tecla " + i, keys:["KEY_SPACE"]}
            const modes = [1,2,3,4].map(i => ({name:"Modo " + i, step:3, clockwise:"KEY_A", counterclockwise:"KEY_B"}))
            return {language:language,
                system:{file:"settings.toml", original:"", data:{expresskeys:{hold_ms:1000}, ring:{hold_ms:500, notification_ms:1500},
                    bluetooth:{hold_ms:500}, pen:{enabled:true}, ui:{language:language}}},
                profiles:[{file:"krita.toml", original:"", data:{profile:{name:"Krita", applications:["krita"]},
                    buttons:buttons, ring:{button:"BTN_8", modes:modes}}}]}
        }
        function init() { DeckUI.Lang.language = "es" }
        function test_serviceSwitchesLive() {
            compare(DeckUI.Lang.tr("Suelta el centro"), "Suelta el centro")
            feed.update(JSON.stringify({version:1, language:"en", connected:false}))
            compare(DeckUI.Lang.tr("Suelta el centro"), "Release the center")
            compare(DeckUI.Lang.tr("Zoom"), "Zoom")
            // Un valor extraño o un servicio anterior no cambian el idioma.
            feed.update(JSON.stringify({version:1, language:"fr", connected:false}))
            feed.update(JSON.stringify({version:1, connected:false}))
            compare(DeckUI.Lang.language, "en")
        }
        function test_editorFollowsSetting() {
            view.load(data("en"))
            compare(view.pages[3], "Global settings")
            compare(view.label("KEY_SPACE"), "Space")
            // Los nombres de teclas se aceptan en los dos idiomas.
            for (const name of ["Space", "Espacio", "KEY_SPACE"]) compare(view.code(name), "KEY_SPACE")
            for (const name of ["Page Up", "Re Pág"]) compare(view.code(name), "KEY_PAGEUP")
            view.load(data("es"))
            compare(view.pages[3], "Ajustes globales")
            compare(view.label("KEY_SPACE"), "Espacio")
            compare(view.code("Page Up"), "KEY_PAGEUP")
        }
        function test_picker() {
            view.load(data("en"))
            view.go(3)
            const picker = findChild(view, "languagePicker")
            compare(picker.currentIndex, 2)
            picker.activated(1)
            verify(view.dirty)
            saved.clear()
            view.save()
            compare(JSON.parse(saved.signalArguments[0][1]).data.ui.language, "es")
        }
    }
}
