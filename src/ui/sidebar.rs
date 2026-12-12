use super::theme::ThemePalette;
use crate::domain::ProcessingSettings;
use egui::{ProgressBar, RichText, Slider, Ui};

pub fn show_settings_panel(
    ui: &mut Ui,
    palette: &ThemePalette,
    settings: &mut ProcessingSettings,
    sprite_size: [usize; 2],
    download_progress: Option<f32>,
    status_msg: &str,
    is_compact: bool,
) -> bool {
    let mut changed = false;

    if is_compact {
        ui.columns(2, |cols| {
            changed |= render_slider_block(
                &mut cols[0],
                "Порог альфы",
                &format!("{}", settings.alpha_threshold),
                Slider::new(&mut settings.alpha_threshold, 0..=250).show_value(false),
            );
            changed |= render_slider_block(
                &mut cols[1],
                "Сглаживание края",
                &format!("{:.1} px", settings.feather_radius),
                Slider::new(&mut settings.feather_radius, 0.0..=5.0).show_value(false),
            );
        });

        ui.columns(2, |cols| {
            changed |= render_slider_block(
                &mut cols[0],
                "Убрать ореол фона",
                &format!("{}%", (settings.decontaminate_strength * 100.0) as u32),
                Slider::new(&mut settings.decontaminate_strength, 0.0..=1.0).show_value(false),
            );
            cols[1].vertical(|ui| {
                changed |= ui
                    .checkbox(&mut settings.auto_crop, "Авто-кроп полей")
                    .changed();
                if settings.auto_crop {
                    changed |= ui
                        .add(Slider::new(&mut settings.padding, 0..=64).text("Отступ px"))
                        .changed();
                }
            });
        });
    } else {
        ui.heading("Настройки спрайта");
        ui.add_space(4.0);

        changed |= render_slider_block(
            ui,
            "Порог альфы",
            &format!("{}", settings.alpha_threshold),
            Slider::new(&mut settings.alpha_threshold, 0..=250).show_value(false),
        );

        changed |= render_slider_block(
            ui,
            "Сглаживание края",
            &format!("{:.1} px", settings.feather_radius),
            Slider::new(&mut settings.feather_radius, 0.0..=5.0).show_value(false),
        );

        changed |= render_slider_block(
            ui,
            "Убрать ореол фона",
            &format!("{}%", (settings.decontaminate_strength * 100.0) as u32),
            Slider::new(&mut settings.decontaminate_strength, 0.0..=1.0).show_value(false),
        );

        ui.separator();

        changed |= ui
            .checkbox(&mut settings.auto_crop, "Авто-кроп пустых полей")
            .changed();

        if settings.auto_crop {
            ui.add_space(4.0);
            changed |= render_slider_block(
                ui,
                "Внешний отступ",
                &format!("{} px", settings.padding),
                Slider::new(&mut settings.padding, 0..=64).show_value(false),
            );
        }

        ui.separator();
        ui.label(RichText::new("Результат").strong());
        if sprite_size[0] > 0 {
            ui.label(
                RichText::new(format!("{} x {} px (RGBA)", sprite_size[0], sprite_size[1]))
                    .color(palette.text_secondary),
            );
        } else {
            ui.label(RichText::new("Изображение не загружено").color(palette.text_secondary));
        }
    }

    ui.with_layout(egui::Layout::bottom_up(egui::Align::LEFT), |ui| {
        if let Some(progress) = download_progress {
            ui.add(ProgressBar::new(progress).show_percentage().animate(true));
        }
        ui.label(
            RichText::new(status_msg)
                .small()
                .color(palette.text_secondary),
        );
        ui.separator();
    });

    changed
}

fn render_slider_block(ui: &mut Ui, title: &str, value_text: &str, slider: Slider<'_>) -> bool {
    ui.horizontal(|ui| {
        ui.label(title);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(RichText::new(value_text).monospace());
        });
    });
    let changed = ui.add_sized([ui.available_width(), 20.0], slider).changed();
    ui.add_space(6.0);
    changed
}
