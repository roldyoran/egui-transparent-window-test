#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

//! Punto de entrada: solo arranca `eframe`, sin lógica.
//!
//! En release el binario usa el subsistema `windows`: al abrir el `.exe` no
//! aparece ninguna consola. En debug se conserva para ver mensajes.

use egui_transparent_window_test::{TransparentApp, config, create_app};

fn main() -> eframe::Result {
    let options = TransparentApp::native_options();
    eframe::run_native(config::WINDOW_TITLE, options, Box::new(create_app))
}
