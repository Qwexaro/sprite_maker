mod app;
mod domain;
mod image_ops;
mod inference;
mod ui;
mod worker;

use app::SpriteCutterApp;
use eframe::NativeOptions;

fn main() -> eframe::Result<()> {
    env_logger::init();

    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0])
            .with_drag_and_drop(true),
        ..Default::default()
    };

    eframe::run_native(
        "Sprite Maker - AI Background Remover",
        options,
        Box::new(|cc| Ok(Box::new(SpriteCutterApp::new(cc)))),
    )
}
