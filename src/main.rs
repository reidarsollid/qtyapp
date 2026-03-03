use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QUrl};

fn main() {
    let mut app = QGuiApplication::new();
    let mut engine = QQmlApplicationEngine::new();

    engine
        .as_mut()
        .expect("Could not create QQmlApplicationEngine")
        .load(&QUrl::from("qrc:/qt/qml/com/qtyapp/qml/main.qml"));

    app.as_mut()
        .expect("Could not create QGuiApplication")
        .exec();
}
