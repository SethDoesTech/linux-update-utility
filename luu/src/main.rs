use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};
use std::pin::Pin;
use std::process::Command;

#[cxx_qt::bridge]
mod ffi {
    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn update(self: Pin<&mut Backend>) -> bool;
    }
}

#[derive(Default)]
pub struct BackendRust;

impl ffi::Backend {
    fn update(self: Pin<&mut Self>) -> bool {
        Command::new("/bin/bash")
            .arg("scripts/update.sh")
            .spawn()
            .is_ok()
    }
}

#[allow(dead_code)]
const GUI: &str = r###"
import QtQuick
import QtQuick.Controls
import luu

ApplicationWindow {
    width: 600
    height: 400
    visible: true
    title: "LUU"

    Backend {
        id: backend
    }

    Column {
        anchors.centerIn: parent
        spacing: 15

        Label {
            text: "Linux Update Utility"
            font.pixelSize: 24
        }

        Button {
            text: "Update System"
            onClicked: {
                status.text = backend.update()
                    ? "Update launched"
                    : "Launch failed"
            }
        }

        Label {
            id: status
            text: "Ready"
        }

        Button {
            text: "Exit"
            onClicked: Qt.quit()
        }
    }
}
"###;

fn main() {
    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();

    engine.as_mut().unwrap().load(
        &QUrl::from("qrc:/qt/qml/luu/Main.qml")
    );

    app.as_mut().unwrap().exec();
}