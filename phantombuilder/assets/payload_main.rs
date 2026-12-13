#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod buildjob;
mod junk;

fn main() -> eframe::Result<()> {
    let opts = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([800.0, 640.0])
            .with_min_inner_size([700.0, 560.0]),
        ..Default::default()
    };
    eframe::run_native(
        "Phantom Builder 1.0",
        opts,
        Box::new(|cc| Ok(Box::new(app::App::new(cc)))),
    )
}
