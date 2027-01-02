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
        #[qproperty(bool, running)]
        type Backend = super::BackendRust;

        #[qinvokable]
        fn update(self: Pin<&mut Backend>) -> bool;

        #[qsignal]
        #[cxx_name = "outputReceived"]
        fn output_received(self: Pin<&mut Backend>, line: QString);

        #[qsignal]
        #[cxx_name = "updateFinished"]
        fn update_finished(self: Pin<&mut Backend>, success: bool);
    }

    impl cxx_qt::Threading for Backend {}
}

#[derive(Default)]
pub struct BackendRust {
    running: bool,
}

impl ffi::Backend {
    fn update(mut self: Pin<&mut Self>) -> bool {
        if *self.running() {
            return false;
        }

        self.as_mut().set_running(true);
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

            let (success, message) = match result {
                Ok(true) => (true, "Script completed successfully.".to_string()),
                Ok(false) => (false, "Script exited unsuccessfully.".to_string()),
                Err(error) => (false, format!("Error: {error}")),
            };

            let _ = qt_thread.queue(move |mut backend| {
                backend.as_mut().output_received(
                    cxx_qt_lib::QString::from(message.as_str())
                );
                backend.as_mut().set_running(false);
                backend.as_mut().update_finished(success);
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
