mod app_state;
mod canvas;
mod commands;
mod config;
mod constraints;
mod document;
mod export;
mod geometry;
mod tools;
mod ui;

use app_state::VectorCadApp;

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([900.0, 600.0]),
        ..Default::default()
    };

    eframe::run_native(
        "Vector CAD",
        native_options,
        Box::new(|creation_context| Ok(Box::new(VectorCadApp::new(creation_context)))),
    )
}
