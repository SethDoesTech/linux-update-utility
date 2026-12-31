use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};
use std::pin::Pin;
use cxx_qt::Threading;
use std::thread;

mod terminal;
use terminal::terminal_output;

#[cxx_qt::bridge]
mod ffi {
    unsafe extern "C++" {
        include!("cxx-qt-lib/qstring.h");
        type QString = cxx_qt_lib::QString;
    }

    extern "RustQt" {
        #[qobject]
        #[qml_element]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn update(self: Pin<&mut Backend>) -> bool;

        #[qsignal]
        #[cxx_name = "outputReceived"]
            fn output_received(
            self: Pin<&mut Backend>,
            line: QString
            );
    }

    impl cxx_qt::Threading for Backend {}
}

#[derive(Default)]
pub struct BackendRust;

impl ffi::Backend {
    fn update(self: Pin<&mut Self>) -> bool {
        let qt_thread = self.qt_thread();

        thread::spawn(move || {
            let script = concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/scripts/update.sh"
            );

            let result = terminal_output(script, |line| {
                let _ = qt_thread.queue(move |mut backend| {
                    backend.as_mut().output_received(
                        cxx_qt_lib::QString::from(line.as_str())
                    );
                });
            });

            let message = match result {
                Ok(true) => "Script completed successfully.".to_string(),
                Ok(false) => "Script exited unsuccessfully.".to_string(),
                Err(error) => format!("Error: {}", error),
            };

            let _ = qt_thread.queue(move |mut backend| {
                backend.as_mut().output_received(
                    cxx_qt_lib::QString::from(message.as_str())
                );
            });
        });

        true
    }
}

fn main() {
    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();

    engine.as_mut().unwrap().load(
        &QUrl::from("qrc:/qt/qml/luu/Main.qml")
    );

    app.as_mut().unwrap().exec();
}