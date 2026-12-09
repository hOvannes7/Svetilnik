#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod content;
mod crypto;
mod model;

use std::path::PathBuf;

fn main() -> eframe::Result<()> {
    let data_path = parse_data_path();
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1180.0, 820.0])
            .with_resizable(false),
        ..Default::default()
    };
    eframe::run_native(
        "Светильник — хранитель чистоты",
        options,
        Box::new(move |cc| Box::new(app::SvetilnikApp::new(cc, data_path))),
    )
}

fn parse_data_path() -> Option<PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--data" {
            return args.next().map(PathBuf::from);
        }
    }
    None
}
