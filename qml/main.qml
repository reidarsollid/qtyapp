import QtQuick
import QtQuick.Controls
import QtQuick.Window

ApplicationWindow {
    visible: true
    width: 800
    height: 600
    title: "qtyapp"

    Rectangle {
        anchors.centerIn: parent
        width: image.implicitWidth
        height: image.implicitHeight
        color: "transparent"

        Image {
            id: image
            anchors.centerIn: parent
            source: "../images/whimsical_terror.png"
        }
    }
}
