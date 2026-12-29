import QtQuick
import QtTest
import "../../ui" as DeckUI

Item {
    width: 970; height: 676
    DeckUI.EditorView { id: view }
    SignalSpy { id: saved; target: view; signalName: "saveRequested" }
    SignalSpy { id: created; target: view; signalName: "createRequested" }
    SignalSpy { id: applied; target: view; signalName: "kritaRequested" }
    TestCase {
        name: "Editor"
        when: windowShown
        function initTestCase() { DeckUI.Lang.language = "es" }
        function init() {
            const buttons = {}
            for (let i=1; i<=8; i++) buttons[i] = {name:"Tecla " + i, keys:["KEY_LEFTCTRL","KEY_Z"]}
            const modes = Array.from({length:4}, (_, i) => ({name:"Modo " + i, step:3, clockwise:"KEY_EQUAL", counterclockwise:"KEY_MINUS"}))
            const profile = {profile:{name:"Krita",applications:["krita"]},buttons:buttons,ring:{button:"BTN_8",modes:modes}}
            const settings = {expresskeys:{hold_ms:700},ring:{hold_ms:500,notification_ms:1500},bluetooth:{hold_ms:1300},pen:{enabled:true}}
            view.page = 0
            view.load({profiles:[{file:"krita.toml",original:"perfil",data:profile}],
                system:{file:"settings.toml",original:"global",data:settings}})
            saved.clear()
            created.clear()
            applied.clear()
            view.windowClasses = []
        }
        function edit(name, text) {
            const field = findChild(view,name)
            verify(field !== null)
            field.forceActiveFocus()
            field.selectAll()
            if (!text.length) keyClick(Qt.Key_Backspace)
            for (const c of text) keyClick(c)
        }
        function test_modelLayouts() {
            view.load({profiles:view.library.profiles,system:view.library.system,catalog:{
                models:[{code:"CTL-4100",keys:4,dials:0,modes:0,relative:false},
                    {code:"PTK670",keys:8,dials:2,modes:3,relative:true}]}})
            compare(view.keyCount,4)
            verify(!findChild(view,"page1").visible)
            findChild(view,"assignKey0").activated(6)
            compare(findChild(view,"buttonName0").text,"Tecla 7")
            findChild(view,"tabletPicker").activated(1)
            compare(view.keyCount,8)
            view.go(1)
            compare(view.modeCount,3)
            findChild(view,"dialPicker").activated(1)
            findChild(view,"assignMode0").activated(3)
            compare(view.slot("dial2",0),3)
            compare(view.slot("dial1",0),0)
            view.save()
            const data = JSON.parse(saved.signalArguments[0][1]).data
            compare(data.devices["CTL-4100"].keys[0],7)
            compare(data.devices.PTK670.dial2[0],4)
            compare(data.ring.modes.length,4)
        }
        function test_radialMenu() {
            view.go(5)
            const picker = findChild(view, "menuButton")
            compare(picker.currentIndex, 0)
            picker.activated(8)
            compare(view.draft.menu.button, 8)
            compare(view.menuNumbers.length, 4)
            compare(findChild(view, "menuName1").text, "Tecla 2")
            edit("menuKeys1", "ctrl+s")
            edit("menuName1", "Guardar")
            compare(view.draft.menu.items[2].keys.join(), "KEY_LEFTCTRL,KEY_S")
            // La copia inicial no comparte datos con las acciones de las teclas.
            compare(view.draft.buttons[2].name, "Tecla 2")
            compare(findChild(view, "menuPreview").selected, 1)
            findChild(view, "menuSize").activated(4)
            compare(view.menuNumbers.length, 6)
            compare(view.draft.menu.items[2].name, "Guardar")
            view.go(0)
            compare(view.page, 0)
            view.go(3)
            compare(view.page, 0)
            view.go(5)
            view.save()
            compare(JSON.parse(saved.signalArguments[0][1]).data.menu.button, 8)
            findChild(view, "menuButton").activated(0)
            verify(view.draft.menu === undefined)
            verify(!view.dirty)
        }
        function test_newProfile() {
            view.windowClasses = view.availableClasses([{class:"KRITA"}, {class:"inkscape"}, {class:"Inkscape"}, {class:""}])
            compare(view.windowClasses.join(","), "inkscape")
            mouseClick(findChild(view, "newProfile"))
            verify(view.creating && view.dirty)
            compare(view.page, 2)
            compare(findChild(view, "profileClasses").text, "")
            view.save()
            verify(!!view.problem)
            compare(created.count, 0)
            edit("profileName","inkscape")
            findChild(view,"windowPicker").activated(0)
            compare(findChild(view,"profileClasses").text, "inkscape")
            view.go(0)
            edit("buttonKeys0","f5")
            view.save()
            compare(saved.count, 0)
            compare(created.count, 1)
            const args = created.signalArguments[0]
            compare(args[0],"krita.toml")
            compare(args[1],"inkscape.toml")
            const request = JSON.parse(args[2])
            compare(request.data.buttons[1].keys[0],"KEY_F5")
            compare(request.original,"perfil")
            compare(view.current.data.buttons[1].keys[0],"KEY_LEFTCTRL")
            view.load({profiles:[view.current,{file:args[1],data:request.data}], system:view.library.system},args[1])
            compare(view.profileIndex,1)
            verify(!view.creating && !view.dirty)
            compare(findChild(view,"profilePicker").currentText,"inkscape")
        }
        function test_discardNew() {
            view.go(3)
            view.startProfile()
            edit("profileName","test")
            edit("profileClasses","test")
            compare(view.destination("../Kríta"),"krita-2.toml")
            compare(view.destination("Settings"),"settings-2.toml")
            compare(view.destination("🖌"),"perfil.toml")
            view.reset()
            verify(!view.creating && !view.dirty)
            compare(findChild(view,"profileName").text, "Krita")
            compare(findChild(view,"profileClasses").text, "krita")
            edit("profileName","test")
            view.startProfile()
            verify(!view.creating)
        }
        function test_kritaActions() {
            view.load({profiles:view.library.profiles,system:view.library.system,
                krita:{point:[0.4,0.58],name:"Prueba",buttons:[1,2],token:"abc"}})
            view.go(4)
            wait(20)
            const lab = findChild(view,"pressureLab")
            lab.movePoint(0.35,0.75)
            mouseClick(findChild(view,"openKrita"))
            const dialog = findChild(view,"kritaDialog")
            tryCompare(dialog,"opened",true)
            const root = dialog.contentItem
            const left = findChild(root,"rightClick")
            const middle = findChild(root,"middleClick")
            compare(left.currentIndex,1)
            compare(middle.currentIndex,2)
            verify(!findChild(root,"saveButtons").enabled)
            verify(!findChild(root,"undoCurve").enabled)
            left.currentIndex = 3
            mouseClick(findChild(root,"saveCurve"))
            compare(applied.signalArguments[0][1].join(","),"abc,curve,0.35,0.75")
            view.kritaDone({point:[0.35,0.75],buttons:[1,2],token:"def",undoCurve:true},"curve")
            verify(!findChild(root,"saveCurve").enabled)
            verify(findChild(root,"undoCurve").enabled)
            compare(left.currentIndex,3)
            mouseClick(findChild(root,"saveButtons"))
            compare(applied.signalArguments[1][1].join(","),"def,buttons,3,2")
            view.kritaDone({point:[0.35,0.75],buttons:[3,2],token:"ghi",undoButtons:true},"buttons")
            verify(!findChild(root,"saveButtons").enabled)
            mouseClick(findChild(root,"undoButtons"))
            compare(applied.signalArguments[2][1].join(","),"ghi,undo-buttons")
            mouseClick(findChild(root,"closeKrita"))
            tryCompare(dialog,"opened",false)
        }
        function test_pressureLab() {
            view.load({profiles:view.library.profiles,system:view.library.system,kritaPoint:[0.4,0.58]})
            view.go(4)
            wait(20)
            const lab = findChild(view, "pressureLab")
            verify(!!lab)
            compare(lab.response(0,lab.control),0)
            compare(lab.response(0.4,lab.control),0.58)
            compare(lab.response(1,lab.control),1)
            const graph = findChild(view,"pressureGraph")
            mouseClick(graph, graph.width*0.25, graph.height*0.25)
            fuzzyCompare(lab.control[0],0.25,0.01)
            fuzzyCompare(lab.control[1],0.75,0.01)
            const paper = findChild(view,"pressurePaper")
            mouseDrag(paper,20,110,90,-40,Qt.LeftButton)
            verify(lab.samples.length > 1)
            verify(lab.pressure > 0.5)
            verify(!view.dirty)
            mouseClick(findChild(view,"linear"))
            compare(lab.control[0],0.5)
            verify(lab.samples.length > 1)
            mouseClick(findChild(view,"restoreReference"))
            compare(lab.control[1],0.58)
            mouseClick(findChild(view,"clearPaper"))
            compare(lab.samples.length,0)
            view.go(0)
            view.go(4)
            compare(findChild(view,"pressureLab").control[1],0.58)
        }
        function test_openMenusFollowTheme() {
            for (const page of [0, 2, 3]) {
                view.go(page)
                const picker = findChild(view, page === 0 ? "profilePicker" : "penPicker")
                picker.popup.open()
                tryCompare(picker.popup, "opened", true)
                const list = picker.popup.contentItem
                tryVerify(() => list.itemAtIndex(0) !== null)
                const selected = list.itemAtIndex(0)
                verify(selected.highlighted)
                for (const colors of [["#fafafa", "#212121", "#3264eb"], ["#121212", "#bebebe", "#e68e0d"]]) {
                    view.surface = colors[0]
                    view.ink = colors[1]
                    view.accent = colors[2]
                    compare(selected.contentItem.text, picker.currentText)
                    compare(selected.contentItem.color, view.ink)
                    compare(selected.background.color, Qt.tint(view.raised, Qt.alpha(view.accent, 0.13)))
                    if (picker.count > 1) {
                        const other = list.itemAtIndex(1)
                        compare(other.contentItem.color, view.ink)
                        compare(other.background.color, view.raised)
                    }
                }
                picker.popup.close()
                tryCompare(picker.popup, "opened", false)
            }
        }
        function test_shortcutAndReset() {
            const keys = findChild(view,"buttonKeys0")
            compare(keys.text,"Ctrl + Z")
            edit("buttonKeys0", "ctrl+x")
            compare(view.draft.buttons[1].keys.join(","), "KEY_LEFTCTRL,KEY_X")
            verify(view.dirty)
            view.go(3)
            compare(view.page, 0)
            view.save()
            compare(saved.count, 1)
            compare(saved.signalArguments[0][0], "krita.toml")
            compare(JSON.parse(saved.signalArguments[0][1]).original,"perfil")
            view.reset()
            verify(!view.dirty)
            compare(keys.text,"Ctrl + Z")
        }
        function test_inheritanceAndGlobalSettings() {
            view.go(2)
            edit("expresskeys_hold_ms", "220")
            compare(view.draft.expresskeys.hold_ms, 220)
            compare(view.defaults.expresskeys.hold_ms, 700)
            edit("expresskeys_hold_ms", "")
            verify(!view.dirty)
            edit("bluetooth_hold_ms", "900")
            compare(view.draft.bluetooth.hold_ms, 900)
            compare(view.defaults.bluetooth.hold_ms, 1300)
            edit("bluetooth_hold_ms", "")
            verify(!view.dirty)
            view.go(3)
            edit("ring_notification_ms", "950")
            view.save()
            compare(saved.signalArguments[0][0],"settings.toml")
            compare(JSON.parse(saved.signalArguments[0][1]).data.ring.notification_ms,950)
        }
        function screens(output, size) {
            return {region:[0,0], transform:0,
                monitors:[{name:"eDP-1",description:"Portátil",focused:true,position:[0,0],size:[1920,1080]},
                          {name:"DP-1",description:"Marca Modelo 1",focused:false,position:[1920,0],size:[3440,1440]}],
                original:{output:output,size:size,position:[0,(148-size[1])/2]}}
        }
        function test_activeAreaKeepsTheShape() {
            view.go(6)
            const zone = () => view.areaPlan.zone.map(v => Math.round(v * 100) / 100).join(",")
            // Sin cambios se muestra lo que tenga Hyprland. Ceros es la tableta entera.
            view.desk = screens("eDP-1", [224,126])
            compare(zone(), "0,11,224,126")
            compare(view.areaStretch, 0)
            view.desk = screens("eDP-1", [0,0])
            compare(zone(), "0,0,224,148")
            compare(view.areaStretch, 17)
            verify(!findChild(view,"outputPicker").enabled)
            const area = findChild(view,"areaPicker")
            area.activated(1)
            verify(view.dirty)
            compare(zone(), "0,11,224,126")
            verify(findChild(view,"outputPicker").enabled)
            findChild(view,"outputPicker").activated(2)
            compare(view.draft.tablet.output, "DP-1")
            compare(zone(), "0,27.12,224,93.77")
            compare(view.areaStretch, 0)
            // La página de ajustes globales edita el mismo archivo y conserva el borrador.
            view.go(3)
            compare(view.page, 3)
            compare(view.draft.tablet.area, "proportional")
            view.go(0)
            compare(view.page, 3)
            view.save()
            compare(saved.signalArguments[0][0], "settings.toml")
            compare(JSON.parse(saved.signalArguments[0][1]).data.tablet, {area:"proportional", output:"DP-1"})
        }
        function test_activeAreaScreens() {
            view.go(6)
            // Sin una pantalla asignada Hyprland usa todas a la vez.
            view.desk = screens("", [0,0])
            compare(view.areaPlan.screen.join("x"), "5360x1440")
            view.desk = screens("current", [0,0])
            compare(view.areaPlan.name, "eDP-1")
            view.desk = screens("desc:Marca Modelo", [0,0])
            compare(view.areaPlan.name, "DP-1")
            // Una pantalla guardada y desconectada sigue en la lista.
            view.desk = screens("eDP-1", [0,0])
            view.setOption("tablet", "area", "full")
            view.setOption("tablet", "output", "HDMI-A-1")
            view.draft = Object.assign({}, view.draft)
            const output = findChild(view,"outputPicker")
            compare(output.currentIndex, 3)
            verify(output.currentText.startsWith("HDMI-A-1"))
            compare(view.areaPlan.name, "eDP-1")
            const turned = screens("eDP-1", [0,0])
            turned.transform = 1
            view.desk = turned
            compare(view.areaPlan.full.join("x"), "148x224")
            view.desk = null
            compare(view.areaPlan.zone.join(","), "0,0,224,148")
        }
        function test_ringAndKeyboard() {
            view.go(1)
            edit("clockwise2","f6")
            edit("step2","12")
            compare(view.draft.ring.modes[2].clockwise, "KEY_F6")
            compare(view.draft.ring.modes[2].step, 12)
            compare(view.highlight, 2)
            view.go(0)
            verify(view.dirty)
            view.go(1)
            compare(findChild(view,"step2").text,"12")
        }
    }
}
