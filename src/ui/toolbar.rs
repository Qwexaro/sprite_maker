use egui::Ui;

pub enum ToolbarAction {
    None,
    OpenImage,
    LoadModel,
    SaveSprite,
    ResetView,
    Undo,
    Redo,
}

pub fn show_toolbar(
    ui: &mut Ui,
    has_sprite: bool,
    is_busy: bool,
    can_undo: bool,
    can_redo: bool,
) -> ToolbarAction {
    let mut action = ToolbarAction::None;

    ui.horizontal(|ui| {
        if ui.button("Открыть фото").clicked() {
            action = ToolbarAction::OpenImage;
        }
        if ui.button("Загрузить ONNX модель").clicked() {
            action = ToolbarAction::LoadModel;
        }

        ui.separator();

        if ui
            .add_enabled(can_undo && !is_busy, egui::Button::new("Отменить"))
            .clicked()
        {
            action = ToolbarAction::Undo;
        }
        if ui
            .add_enabled(can_redo && !is_busy, egui::Button::new("Вернуть"))
            .clicked()
        {
            action = ToolbarAction::Redo;
        }

        ui.separator();

        if ui
            .add_enabled(
                has_sprite && !is_busy,
                egui::Button::new("Сохранить PNG спрайт"),
            )
            .clicked()
        {
            action = ToolbarAction::SaveSprite;
        }

        if ui.button("Сбросить камеру").clicked() {
            action = ToolbarAction::ResetView;
        }

        if is_busy {
            ui.separator();
            ui.spinner();
            ui.label("Обработка...");
        }
    });

    action
}
