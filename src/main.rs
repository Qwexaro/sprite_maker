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
    let size = 64u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    for y in 0..size {
        for x in 0..size {
            let idx = ((y * size + x) * 4) as usize;
            let nx = (x as f32 / size as f32) * 2.0 - 1.0;
            let ny = (y as f32 / size as f32) * 2.0 - 1.0;

            let corner = nx.abs().max(ny.abs());
            if corner > 0.92 {
                continue;
            }

            let is_checker = ((x / 8) + (y / 8)) % 2 == 0;
            let dist_center = (nx * nx + ny * ny).sqrt();

            if dist_center < 0.48 {
                rgba[idx] = 56;
                rgba[idx + 1] = 189;
                rgba[idx + 2] = 248;
                rgba[idx + 3] = 255;
            } else if is_checker {
                rgba[idx] = 210;
                rgba[idx + 1] = 215;
                rgba[idx + 2] = 225;
                rgba[idx + 3] = 255;
            } else {
                rgba[idx] = 45;
                rgba[idx + 1] = 52;
                rgba[idx + 2] = 66;
                rgba[idx + 3] = 255;
            }
        }
    }

    egui::IconData {
        rgba,
        width: size,
        height: size,
    }
}
