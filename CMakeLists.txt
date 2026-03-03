cmake_minimum_required(VERSION 3.24)
project(qtyapp VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_AUTOMOC ON)

find_package(Qt6 6.2 REQUIRED COMPONENTS Core Gui Quick QuickControls2)

# Corrosion: CMake integration for Rust
include(FetchContent)
FetchContent_Declare(
    Corrosion
    GIT_REPOSITORY https://github.com/corrosion-rs/corrosion.git
    GIT_TAG v0.5
)
FetchContent_MakeAvailable(Corrosion)

# Import the Rust crate — creates a CMake target named "qtyapp"
corrosion_import_crate(MANIFEST_PATH "${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml")

# Pass the Qt qmake path to cxx-qt-build (used by build.rs to locate Qt)
find_program(QMAKE_EXECUTABLE qmake6 qmake HINTS "${Qt6_DIR}/../../../bin")
if(QMAKE_EXECUTABLE)
    corrosion_set_env_vars(qtyapp "QMAKE=${QMAKE_EXECUTABLE}")
endif()

# Link Qt into the Rust binary
target_link_libraries(qtyapp
    PRIVATE
        Qt6::Core
        Qt6::Gui
        Qt6::Quick
        Qt6::QuickControls2
)

# List source files so Qt Creator shows them in the project tree
target_sources(qtyapp
    PRIVATE
        src/main.rs
        qml/main.qml
)
