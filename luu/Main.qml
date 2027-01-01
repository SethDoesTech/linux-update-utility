
import QtCore
import QtQuick
import QtQuick.Controls
import QtQuick.Layouts
import luu

ApplicationWindow {
    width: 600
    height: 400
    visible: true
    title: "Linux Update Utility"

    header: Row {
        height: 20

        Button {
            width: parent.width / 2
            height: parent.height
            verticalPadding: 0
            text: "Settings"
            onClicked: settingsDialog.open()
        }

        Button {
            width: parent.width / 2
            height: parent.height
            verticalPadding: 0
            text: "System Info"
            onClicked: systemInfoDialog.open()
        }
    }

    Dialog {
        id: settingsDialog
        title: "Settings"
        anchors.centerIn: parent
        modal: true
        standardButtons: Dialog.Close

        CheckBox {
            id: wrapOutput
            text: "Wrap terminal output"
            checked: true
        }
    }

    Dialog {
        id: systemInfoDialog
        title: "System Info"
        anchors.centerIn: parent
        modal: true
        standardButtons: Dialog.Close

        Label {
            text: SystemInformation.prettyProductName
                  + "\nKernel: " + SystemInformation.kernelVersion
        }
    }

    Backend {
        id: backend
    }
    Connections {
        target: backend

        function onOutputReceived(line) {
            terminalOutput.append(line)
        }
    }

    ColumnLayout {
        anchors.centerIn: parent
        width: parent.width - 2 * spacing
        height: Math.min(implicitHeight, parent.height - 2 * spacing)
        spacing: 15

        Button {
            Layout.alignment: Qt.AlignHCenter
            Layout.preferredWidth: 200
            Layout.preferredHeight: 50
            text: "Update System"
            onClicked: backend.update()
        }

        Button {
            id: terminalToggle
            Layout.alignment: Qt.AlignHCenter
            text: checked ? "Hide terminal output"
                          : "Show terminal output"
            checkable: true
        }

        ScrollView {
            id: terminalView
            visible: terminalToggle.checked
            Layout.fillWidth: true
            Layout.preferredHeight: 250

            TextArea {
                id: terminalOutput
                readOnly: true
                font.family: "monospace"
                font.pixelSize: 13
                wrapMode: wrapOutput.checked ? TextEdit.WrapAnywhere : TextEdit.NoWrap
                textFormat: TextEdit.PlainText
                selectByMouse: true
            }
        }
    }
}

