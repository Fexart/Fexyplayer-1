#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod audio;
mod library;
mod settings;
mod theme;
mod ui;

use app::FexPlayerApp;
use eframe::egui;

fn main() -> eframe::Result<()> {
    let icon_data = load_window_icon();

    let mut viewport = egui::ViewportBuilder::default()
        .with_title("FexPlayer")
        .with_inner_size([1200.0, 780.0])
        .with_min_inner_size([920.0, 620.0])
        .with_decorations(false)
        .with_drag_and_drop(true);

    if let Some(icon) = icon_data {
        viewport = viewport.with_icon(icon);
    }

    let options = eframe::NativeOptions {
        viewport,
        vsync: true,
        ..Default::default()
    };

    eframe::run_native(
        "FexPlayer",
        options,
        Box::new(|cc| Ok(Box::new(FexPlayerApp::new(cc)))),
    )
}

fn load_window_icon() -> Option<egui::IconData> {
    let bytes = include_bytes!("../assets/app_icon.ico");
    let img = image::load_from_memory(bytes).ok()?.to_rgba8();
    let (width, height) = img.dimensions();
    Some(egui::IconData {
        rgba: img.into_raw(),
        width,
        height,
    })
}
