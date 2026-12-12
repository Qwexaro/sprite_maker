#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

mod app;
mod domain;
mod image_ops;
mod inference;
mod ui;
mod worker;

use app::SpriteCutterApp;
use eframe::NativeOptions;
use std::sync::Arc;

fn main() -> eframe::Result<()> {
    #[cfg(target_os = "linux")]
    if std::env::var("DISPLAY").is_ok() {
        unsafe {
            std::env::remove_var("WAYLAND_DISPLAY");
        }
    }

    env_logger::init();

    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_app_id("sprite-maker")
            .with_inner_size([1200.0, 800.0])
            .with_min_inner_size([800.0, 600.0])
            .with_drag_and_drop(true)
            .with_icon(Arc::new(generate_app_icon())),
        ..Default::default()
    };

    eframe::run_native(
        "SpriteMaker - AI Background Remover",
        options,
        Box::new(|cc| Ok(Box::new(SpriteCutterApp::new(cc)))),
    )
}

fn generate_app_icon() -> egui::IconData {
    let svg_bytes = include_bytes!("../assets/icon.svg");
    let tree = resvg::usvg::Tree::from_data(
        svg_bytes,
        &resvg::usvg::Options::default(),
        &resvg::usvg::Resolvers::default(),
    )
    .expect("Не удалось разобрать assets/icon.svg");

    let size = 128u32;
    let mut pixmap =
        resvg::tiny_skia::Pixmap::new(size, size).expect("Не удалось выделить буфер для иконки");

    let sx = size as f32 / tree.size().width();
    let sy = size as f32 / tree.size().height();
    let transform = resvg::tiny_skia::Transform::from_scale(sx, sy);

    resvg::render(&tree, transform, &mut pixmap.as_mut());

    egui::IconData {
        rgba: pixmap.take(),
        width: size,
        height: size,
    }
}
