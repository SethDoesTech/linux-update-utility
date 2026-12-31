use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    println!("cargo:rerun-if-changed=src/main.rs");

    let source = include_str!("src/main.rs");
    let qml = source.split("r###\"").nth(1)
        .unwrap()
        .split("\"###").next()
        .unwrap();

    std::fs::write("Main.qml", qml).unwrap();

    CxxQtBuilder::new_qml_module(
        QmlModule::new("luu").qml_file("Main.qml")
    )
    .files(["src/main.rs"])
    .build();
}