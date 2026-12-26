import QtQuick
import QtQuick.Dialogs
import org.kde.kirigami as Kirigami
import bench

Window {
    id: kok
    width: 1060; height: 720; minimumWidth: 860; minimumHeight: 580; visible: true; color: Tema.kutu; title: "Bench"
    property var projeler: []
    property bool yuklendi: false
    property var genel: ({})
    property var p: null            // seçili proje ve ayrıntısı
    property var canli: ({ calisan: {}, pencere: [], sunucu: false, gunluk: "" })
    property bool mesgul: false
    property string hata
    property string haber
    readonly property var liste: { const a = ara.text.toLocaleLowerCase("tr").trim(); return a ? projeler.filter(x => x.ad.toLocaleLowerCase("tr").includes(a) || x.tur.toLowerCase().includes(a)) : projeler }
    readonly property bool acik: canli.pencere.length > 0
    function once(z) { const s = Date.now() / 1000 - z, g = Math.floor(s / 86400); return !z ? "" : s < 3600 ? "az önce" : g < 1 ? "bugün" : g === 1 ? "dün" : g < 30 ? g + " gün önce" : g < 365 ? Math.floor(g / 30) + " ay önce" : "bir yıldan eski" }
    function sec(x) { if (!x || p?.yol === x.yol) return; hata = ""; haber = ""; p = x; canli = { calisan: canli.calisan, pencere: [], sunucu: false, gunluk: "" }; Depo.cagir({ k: "ayrinti", yol: x.yol }); bak() }
    function bak() { Depo.cagir({ k: "durum", yollar: projeler.map(x => x.yol), yol: p?.yol ?? "", birim: p?.birim ?? "" }) }
    function ayarla(a, d) { const n = Object.assign({}, p.ayar); n[a] = d; p = Object.assign({}, p, { ayar: n }); Depo.cagir({ k: "ayarla", yol: p.yol, v: n }) }
    function ac() { if (!p?.ayar || mesgul) return; hata = ""; haber = ""; mesgul = true; Depo.cagir({ k: "ac", p }) }
    onClosing: Qt.quit()
    Component.onCompleted: { Arka.hazir(); Depo.cagir({ k: "projeler" }); ara.forceActiveFocus() }
    Timer { interval: 2500; repeat: true; running: kok.active && kok.yuklendi; triggeredOnStart: true; onTriggered: kok.bak() }
    Connections {
        target: Arka
        function onOlay(m) {
            const o = JSON.parse(m)
            if (o.o === "ac") { kok.show(); kok.raise(); kok.requestActivate() }
            else if (o.o === "projeler") { kok.projeler = o.v; kok.genel = o; kok.yuklendi = true; const y = kok.p?.yol; kok.p = null; kok.sec(o.v.find(x => x.yol === y) ?? o.v[0]) }
            else if (o.o === "ayrinti") { if (kok.p?.yol === o.v.yol) kok.p = Object.assign({}, kok.p, o.v) }
            else if (o.o === "canli") { if ((kok.p?.yol ?? "") === o.yol) kok.canli = o.v }
            else if (o.o === "acildi") { if (o.hata) kok.hata = o.hata; if (o.son || !kok.p?.ayar?.tarayici) kok.mesgul = false; kok.bak() }
            else if (o.o === "kapandi") { kok.mesgul = false; kok.bak() }
            else if (o.o === "yer") { if (Object.keys(o.v).length) { kok.ayarla("yer", Object.assign({}, kok.p.ayar.yer, o.v)); kok.haber = "Yerleşim kaydedildi. Bu proje artık hep böyle açılır." } }
            else if (o.o === "hata") kok.hata = o.m
        }
    }
    Shortcut { sequence: "Esc"; onActivated: ara.text ? ara.text = "" : kok.close() }
    Shortcut { sequence: "F5"; onActivated: Depo.cagir({ k: "projeler" }) }
    FolderDialog { id: klasorP; title: "Projelerinin durduğu klasör"; onAccepted: { Depo.cagir({ k: "genel", ad: "kok", v: [decodeURIComponent(selectedFolder.toString().replace(/^file:\/\//, ""))] }); Depo.cagir({ k: "projeler" }) } }
    component Simge: Item {
        property var proje
        width: 32; height: 32
        Image { id: im; anchors.fill: parent; source: parent.proje?.simge ? "file://" + encodeURI(parent.proje.simge).replace(/#/g, "%23") : ""; sourceSize: Qt.size(64, 64); fillMode: Image.PreserveAspectFit; asynchronous: true; mipmap: true }
        Kirigami.Icon { anchors.fill: parent; visible: im.status !== Image.Ready; source: ({ "Rust": "text-rust", "Python": "text-x-python", "C++": "text-x-c++src", "Go": "text-x-go", "Web sayfası": "text-html" })[parent.proje?.tur] ?? "folder-code"; fallback: "folder-development" }
    }

    Rectangle {
        id: sol
        width: 330; height: parent.height; color: "#171c28"
        Rectangle {
            id: arK
            anchors { left: parent.left; right: parent.right; top: parent.top; margins: 14 } height: 42; radius: 8; color: "#0b0e15"; border { width: ara.activeFocus ? 2 : 0; color: Tema.secili }
            TextInput {
                id: ara
                anchors { fill: parent; leftMargin: 14; rightMargin: 14 } verticalAlignment: Text.AlignVCenter; color: Tema.yazi; selectionColor: Tema.secili; font { family: "Onest"; pixelSize: 15 } clip: true; Accessible.name: "Proje ara"
                Yazi { anchors.verticalCenter: parent.verticalCenter; visible: !ara.text; text: "Proje ara"; opacity: .55; font.pixelSize: 15 }
                Keys.onPressed: e => {
                    const i = kok.liste.findIndex(x => x.yol === kok.p?.yol)
                    if (e.key === Qt.Key_Down) kok.sec(kok.liste[Math.min(kok.liste.length - 1, i + 1)])
                    else if (e.key === Qt.Key_Up) kok.sec(kok.liste[Math.max(0, i - 1)])
                    else if (e.key === Qt.Key_Return || e.key === Qt.Key_Enter) kok.ac()
                    else return
                    e.accepted = true; lv.positionViewAtIndex(kok.liste.findIndex(x => x.yol === kok.p?.yol), ListView.Contain)
                }
                onTextChanged: if (kok.liste.length && !kok.liste.some(x => x.yol === kok.p?.yol)) kok.sec(kok.liste[0])
            }
        }
        ListView {
            id: lv
            anchors { left: parent.left; right: parent.right; top: arK.bottom; bottom: parent.bottom; margins: 10; topMargin: 12 } clip: true; spacing: 2; boundsBehavior: Flickable.StopAtBounds; model: kok.liste
            delegate: Rectangle {
                id: s
                required property var modelData
                readonly property bool one: modelData.yol === kok.p?.yol
                readonly property var kapi: kok.canli.calisan[modelData.yol] ?? []
                width: lv.width; height: 56; radius: 10; color: one ? "#ffffff" : fs.containsMouse ? "#1cffffff" : "transparent"
                Accessible.role: Accessible.Button; Accessible.name: modelData.ad
                Simge { id: sg; proje: s.modelData; anchors { left: parent.left; leftMargin: 12; verticalCenter: parent.verticalCenter } }
                Column {
                    anchors { left: sg.right; leftMargin: 12; right: parent.right; rightMargin: 12; verticalCenter: parent.verticalCenter }
                    Yazi { width: parent.width; elide: Text.ElideRight; text: s.modelData.ad; color: s.one ? "#0f1216" : Tema.yazi; font { pixelSize: 15; weight: Font.DemiBold } }
                    Yazi { width: parent.width; elide: Text.ElideRight; text: s.kapi.length ? s.kapi.join(", ") + " kapısında çalışıyor" : s.modelData.tur + ", " + kok.once(s.modelData.zaman); color: s.kapi.length ? (s.one ? "#0b6b38" : "#7ee0a1") : s.one ? "#0f1216" : Tema.yazi; opacity: s.kapi.length ? 1 : .65; font.pixelSize: 13 }
                }
                MouseArea { id: fs; anchors.fill: parent; hoverEnabled: true; cursorShape: Qt.PointingHandCursor; onClicked: kok.sec(s.modelData); onDoubleClicked: kok.ac() }
            }
        }
        Column {
            visible: kok.yuklendi && kok.projeler.length === 0; anchors.centerIn: parent; width: parent.width - 60; spacing: 14
            Yazi { width: parent.width; wrapMode: Text.Wrap; horizontalAlignment: Text.AlignHCenter; text: "Burada proje bulunamadı. Projelerinin durduğu klasörü seç."; font.pixelSize: 15 }
            Dugme { anchors.horizontalCenter: parent.horizontalCenter; asil: true; yazi: "Klasör seç"; onTiklandi: klasorP.open() }
        }
        Yazi { visible: kok.liste.length === 0 && ara.text !== ""; anchors { horizontalCenter: parent.horizontalCenter; top: arK.bottom; topMargin: 40 } text: "Eşleşen proje yok"; font.pixelSize: 15; opacity: .7 }
    }
    Item {
        visible: kok.p !== null; anchors { left: sol.right; right: parent.right; top: parent.top; bottom: parent.bottom; margins: 28 }
        Item {
            id: ust
            width: parent.width; height: 60
            Simge { id: bs; proje: kok.p; width: 52; height: 52; anchors.verticalCenter: parent.verticalCenter }
            Column {
                anchors { left: bs.right; leftMargin: 16; right: dg.left; rightMargin: 16; verticalCenter: parent.verticalCenter } spacing: 2
                Yazi { width: parent.width; elide: Text.ElideRight; text: kok.p?.ad ?? ""; font { pixelSize: 26; weight: Font.Bold } }
                Yazi { width: parent.width; elide: Text.ElideRight; font.pixelSize: 14; opacity: .75; text: { const g = kok.p?.git; return !g ? kok.p?.tur ?? "" : g.dal + " dalı, " + (g.degisen ? g.degisen + " değişiklik commit bekliyor" : "hepsi commit'li") } }
            }
            Row {
                id: dg
                anchors { right: parent.right; verticalCenter: parent.verticalCenter } spacing: 10
                Dugme { height: 46; visible: kok.acik; enabled: !kok.mesgul; yazi: "Hepsini kapat"; onTiklandi: { kok.mesgul = true; Depo.cagir({ k: "kapat", p: kok.p }) } }
                Dugme { width: 116; height: 46; asil: true; enabled: !kok.mesgul && !!kok.p?.ayar; yazi: kok.mesgul ? "Açılıyor" : kok.acik ? "Öne getir" : "Aç"; onTiklandi: kok.ac() }
            }
        }
        Yazi { id: hy; visible: text !== ""; anchors { top: ust.bottom; topMargin: 14 } width: parent.width; wrapMode: Text.Wrap; font.pixelSize: 14; text: kok.hata || kok.haber; color: kok.hata ? "#ff9d8f" : "#7ee0a1" }
        Column {
            id: ay
            anchors { top: hy.visible ? hy.bottom : ust.bottom; topMargin: 20 } width: parent.width; spacing: 0
            component Satir: Item { property string ad; property string not; property string alan; property bool olur: true; width: ay.width; height: 54
                Rectangle { width: parent.width; height: 1; color: "#14ffffff" }
                Column { anchors { left: parent.left; right: an.left; rightMargin: 16; verticalCenter: parent.verticalCenter } Yazi { text: parent.parent.ad; font { pixelSize: 15; weight: Font.DemiBold } } Yazi { visible: text !== ""; width: parent.width; elide: Text.ElideRight; text: parent.parent.not; font.pixelSize: 13; opacity: .65 } }
                Anahtar { id: an; anchors { right: parent.right; verticalCenter: parent.verticalCenter } enabled: parent.olur; acik: parent.olur && (kok.p?.ayar?.[parent.alan] ?? false); onDegisti: b => kok.ayarla(parent.alan, b) } }
            Satir {
                ad: "Editör"; alan: "editor"
                Row {
                    visible: (kok.genel.editorler?.length ?? 0) > 1; anchors { right: parent.right; rightMargin: 66; verticalCenter: parent.verticalCenter } spacing: 6
                    Repeater { model: kok.genel.editorler ?? []; Dugme { required property var modelData; required property int index; height: 32; yazi: modelData.ad; secili: (kok.genel.editor ?? kok.genel.editorler[0].k) === modelData.k; onTiklandi: { kok.genel = Object.assign({}, kok.genel, { editor: modelData.k }); Depo.cagir({ k: "genel", ad: "editor", v: modelData.k }) } } }
                }
            }
            Satir {
                ad: "Terminal"; alan: "terminal"
                Rectangle {
                    anchors { right: parent.right; rightMargin: 66; verticalCenter: parent.verticalCenter } width: 260; height: 34; radius: 8; color: "#0b0e15"; border { width: kt.activeFocus ? 2 : 0; color: Tema.secili }
                    TextInput { id: kt; anchors { fill: parent; leftMargin: 12; rightMargin: 12 } verticalAlignment: Text.AlignVCenter; clip: true; color: Tema.yazi; selectionColor: Tema.secili; font { family: "Onest"; pixelSize: 14 } text: kok.p?.ayar?.komut ?? ""; Accessible.name: "Terminalde çalışacak komut"; onEditingFinished: if (kok.p?.ayar && text !== kok.p.ayar.komut) kok.ayarla("komut", text)
                        Yazi { anchors.verticalCenter: parent.verticalCenter; visible: !kt.text; text: "Açılınca çalışacak komut"; font.pixelSize: 14; opacity: .5 } }
                }
            }
            Satir { ad: "Sunucu"; alan: "sunucu"; olur: !!kok.p?.sunucu; not: olur ? kok.p.sunucu.komut + (kok.p.sunucu.kapi ? ", kapı " + kok.p.sunucu.kapi : "") : kok.p?.ayar ? "Bu projede geliştirme sunucusu yok" : "" }
            Satir { ad: "Tarayıcı"; alan: "tarayici"; olur: !!kok.p?.sunucu; not: olur ? "Sunucu hazır olunca açılır" : "" }
            Satir { ad: "Ayrı sanal masaüstünde aç"; alan: "ayri" }
            Rectangle { width: parent.width; height: 1; color: "#14ffffff" }
        }
        Row {
            id: ek
            anchors { top: ay.bottom; topMargin: 16 } spacing: 10
            Dugme { visible: kok.acik; yazi: "Bu yerleşimi hatırla"; onTiklandi: Depo.cagir({ k: "yerSakla", yol: kok.p.yol }) }
            Dugme { visible: Object.keys(kok.p?.ayar?.yer ?? {}).length > 0; yazi: "Yerleşimi sıfırla"; onTiklandi: { kok.ayarla("yer", {}); kok.haber = "" } }
            Dugme { visible: !!kok.p?.sunucu && !(kok.canli.calisan[kok.p?.yol]?.length && !kok.canli.sunucu); yazi: kok.canli.sunucu ? "Sunucuyu durdur" : "Yalnız sunucuyu başlat"; onTiklandi: { Depo.cagir({ k: "sunucu", p: kok.p, v: !kok.canli.sunucu }); bs2.restart() } Timer { id: bs2; interval: 700; onTriggered: kok.bak() } }
            Dugme { yazi: "Klasörü aç"; onTiklandi: Qt.openUrlExternally("file://" + encodeURI(kok.p.yol)) }
        }
        Rectangle {
            visible: kok.canli.gunluk !== "" && height > 60; anchors { top: ek.bottom; topMargin: 16; bottom: parent.bottom; left: parent.left; right: parent.right } radius: 12; color: "#0a0d13"
            Flickable { id: gf; anchors { fill: parent; margins: 14 } clip: true; contentHeight: gt.implicitHeight; contentY: Math.max(0, contentHeight - height)
                TextEdit { id: gt; width: gf.width; readOnly: true; selectByMouse: true; wrapMode: Text.WrapAnywhere; textFormat: TextEdit.PlainText; text: kok.canli.gunluk.trim(); color: Tema.yazi; font { family: "monospace"; pixelSize: 12 } } }
        }
    }
}
