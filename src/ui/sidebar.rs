use crate::domain::ProcessingSettings;
use egui::Ui;

pub fn show_sidebar(
    ui: &mut Ui,
    settings: &mut ProcessingSettings,
    sprite_size: [usize; 2],
    download_progress: Option<f32>,
    status_msg: &str,
) -> bool {
    let mut changed = false;

    ui.heading("Настройки спрайта");
    ui.separator();

    changed |= ui
        .add(egui::Slider::new(&mut settings.alpha_threshold, 0..=250).text("Порог альфы"))
        .changed();

    changed |= ui
        .add(egui::Slider::new(&mut settings.feather_radius, 0.0..=5.0).text("Сглаживание края"))
        .changed();

    changed |= ui
        .add(
            egui::Slider::new(&mut settings.decontaminate_strength, 0.0..=1.0)
                .text("Убрать ореол фона"),
        )
        .changed();

    ui.separator();

    changed |= ui
        .checkbox(&mut settings.auto_crop, "Авто-кроп пустых полей")
        .changed();

    if settings.auto_crop {
        changed |= ui
            .add(egui::Slider::new(&mut settings.padding, 0..=64).text("Отступ (px)"))
            .changed();
    }

    ui.separator();
    ui.heading("Информация");
    if sprite_size[0] > 0 {
        ui.label(format!(
            "Размер спрайта: {} x {} px",
            sprite_size[0], sprite_size[1]
        ));
    } else {
        ui.label("Размер спрайта: -");
    }

    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
        ui.separator();
        if let Some(progress) = download_progress {
            ui.add(
                egui::ProgressBar::new(progress)
                    .show_percentage()
                    .animate(true),
            );
        }
        ui.label(status_msg);
    });

    changed
}
