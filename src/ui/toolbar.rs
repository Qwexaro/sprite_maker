use super::theme::{AppTheme, ThemePalette};
use egui::{Button, RichText, Ui};

pub enum ToolbarAction {
    None,
    OpenImage,
    PasteClipboard,
    LoadModel,
    SaveSprite,
    ResetView,
    Undo,
    Redo,
    ToggleTheme,
}

pub fn show_toolbar(
    ui: &mut Ui,
    theme: AppTheme,
    palette: &ThemePalette,
    has_sprite: bool,
    is_busy: bool,
    can_undo: bool,
    can_redo: bool,
) -> ToolbarAction {
    let mut action = ToolbarAction::None;
    let is_compact = ui.available_width() < 760.0;

    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(!is_busy, Button::new("Открыть фото"))
            .clicked()
        {
            action = ToolbarAction::OpenImage;
        }

        let paste_label = if is_compact { "Ctrl+V" } else { "Вставить (Ctrl+V)" };
        if ui
            .add_enabled(!is_busy, Button::new(paste_label))
            .clicked()
        {
            action = ToolbarAction::PasteClipboard;
        }

        if !is_compact && ui.button("Модель ONNX").clicked() {
            action = ToolbarAction::LoadModel;
        }

        ui.separator();

        if ui
            .add_enabled(can_undo && !is_busy, Button::new("Отменить"))
            .clicked()
        {
            action = ToolbarAction::Undo;
        }
        if ui
            .add_enabled(can_redo && !is_busy, Button::new("Вернуть"))
            .clicked()
        {
            action = ToolbarAction::Redo;
        }

        if has_sprite {
            let reset_label = if is_compact { "100%" } else { "Сброс вида" };
            if ui.button(reset_label).clicked() {
                action = ToolbarAction::ResetView;
            }
        }

        if is_busy {
            ui.separator();
            ui.spinner();
            ui.label("Обработка...");
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let save_enabled = has_sprite && !is_busy;
            let save_btn = if save_enabled {
                Button::new(RichText::new("Сохранить PNG").color(palette.accent_text).strong())
                    .fill(palette.accent)
            } else {
                Button::new("Сохранить PNG")
            };

            if ui.add_enabled(save_enabled, save_btn).clicked() {
                action = ToolbarAction::SaveSprite;
            }

            if ui.button(theme.label()).clicked() {
                action = ToolbarAction::ToggleTheme;
            }
        });
    });

    action
}
