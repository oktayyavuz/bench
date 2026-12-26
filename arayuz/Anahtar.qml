import QtQuick

Row {
    id: a
    property string ad
    property bool acik: false
    signal degisti(bool b)
    spacing: 10; opacity: enabled ? 1 : .4; activeFocusOnTab: true
    Accessible.role: Accessible.CheckBox; Accessible.name: ad; Accessible.checked: acik; Accessible.onPressAction: degisti(!acik)
    Keys.onSpacePressed: degisti(!acik)
    Yazi { text: a.ad; font { pixelSize: 15; weight: Font.DemiBold } anchors.verticalCenter: parent.verticalCenter }
    Rectangle {
        width: 44; height: 26; radius: 13; color: a.acik ? "#ffffff" : "#2cffffff"; border { width: a.activeFocus ? 2 : 0; color: Tema.secili }
        Rectangle { width: 20; height: 20; radius: 10; y: 3; x: a.acik ? 21 : 3; color: a.acik ? "#10141d" : "#c9ced8"; Behavior on x { enabled: !Tema.duragan; NumberAnimation { duration: 120; easing.type: Easing.OutCubic } } }
        MouseArea { anchors.fill: parent; cursorShape: Qt.PointingHandCursor; onClicked: a.degisti(!a.acik) }
    }
}
