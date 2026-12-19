#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod apps;

use eframe::egui;

fn main() -> eframe::Result<()> {
    let viewport = egui::ViewportBuilder::default()
        .with_title("Rustydex Hub")
        .with_inner_size([840.0, 440.0])
        .with_min_inner_size([660.0, 360.0]);

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "Rustydex Hub",
        options,
        Box::new(|cc| Ok(Box::new(app::RustydexHubApp::new(cc)))),
    )
}
