use cxx_qt_build::{CxxQtBuilder, QmlModule};

fn main() {
    CxxQtBuilder::new_qml_module(
        QmlModule::new("com.qtyapp")
            .qml_files(["qml/main.qml"]),
    )
    .qrc_resources(["images/whimsical_terror.png"])
    .build();
}
