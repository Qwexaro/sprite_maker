use crate::{
    domain::{ProcessingSettings, Project},
    ui::{
        canvas::CanvasState,
        sidebar::show_settings_panel,
        theme::AppTheme,
        toolbar::{ToolbarAction, show_toolbar},
    },
    worker::{
        protocol::{WorkerCommand, WorkerEvent},
        spawn_worker,
    },
};
use crossbeam_channel::{Receiver, Sender};
use egui::{CentralPanel, SidePanel, TopBottomPanel};
use image::{DynamicImage, RgbaImage};
use std::path::PathBuf;

const DEFAULT_MODEL_PATH: &str = "models/rmbg-1.4.onnx";
const DEFAULT_MODEL_URL: &str = concat!(
    "https://huggingface.co",
    "/briaai/RMBG-1.4/resolve/main/onnx/model.onnx"
);

pub struct SpriteCutterApp {
    cmd_tx: Sender<WorkerCommand>,
    evt_rx: Receiver<WorkerEvent>,
    project: Option<Project>,
    settings: ProcessingSettings,
    canvas: CanvasState,
    theme: AppTheme,
    latest_sprite: Option<RgbaImage>,
    job_counter: u64,
    is_busy: bool,
    download_progress: Option<f32>,
    status_message: String,
}

impl SpriteCutterApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let theme = AppTheme::Dark;
        theme.apply(&cc.egui_ctx);

        let (cmd_tx, evt_rx) = spawn_worker(cc.egui_ctx.clone());

        let default_model = PathBuf::from(DEFAULT_MODEL_PATH);
        let (status_message, download_progress) = if default_model.exists() {
            let _ = cmd_tx.send(WorkerCommand::LoadModel(default_model));
            ("Загрузка модели...".to_string(), None)
        } else {
            let _ = cmd_tx.send(WorkerCommand::DownloadAndLoadModel {
                url: DEFAULT_MODEL_URL.to_string(),
                dest_path: default_model,
            });
            ("Скачивание модели RMBG-1.4...".to_string(), Some(0.0))
        };

        Self {
            cmd_tx,
            evt_rx,
            project: None,
            settings: ProcessingSettings::default(),
            canvas: CanvasState::default(),
            theme,
            latest_sprite: None,
            job_counter: 0,
            is_busy: false,
            download_progress,
            status_message,
        }
    }

    fn next_job_id(&mut self) -> u64 {
        self.job_counter += 1;
        self.job_counter
    }

    fn start_segmentation(&mut self, source_path: Option<PathBuf>, img: DynamicImage) {
        let job_id = self.next_job_id();

        self.is_busy = true;

        self.status_message = "Удаление фона нейросетью...".into();

        self.canvas.texture = None;

        self.latest_sprite = None;

        let proj = Project::new(source_path, img);

        let img_arc = std::sync::Arc::clone(&proj.original);

        self.project = Some(proj);

        let _ = self.cmd_tx.send(WorkerCommand::RunSegmentation {
            job_id,
            image: img_arc,
        });
    }

    fn open_image_file(&mut self, path: PathBuf) {
        match image::open(&path) {
            Ok(img) => self.start_segmentation(Some(path), img),
            Err(e) => {
                self.status_message = format!("Ошибка открытия фото: {e}");
            }
        }
    }

    fn open_image_bytes(&mut self, name: String, bytes: &[u8]) {
        match image::load_from_memory(bytes) {
            Ok(img) => self.start_segmentation(Some(PathBuf::from(name)), img),
            Err(e) => {
                self.status_message = format!("Ошибка чтения файла: {e}");
            }
        }
    }

    fn paste_from_clipboard(&mut self) {
        match arboard::Clipboard::new().and_then(|mut cb| cb.get_image()) {
            Ok(img_data) => {
                if let Some(rgba) = RgbaImage::from_raw(
                    img_data.width as u32,
                    img_data.height as u32,
                    img_data.bytes.into_owned(),
                ) {
                    self.start_segmentation(
                        Some(PathBuf::from("clipboard.png")),
                        DynamicImage::ImageRgba8(rgba),
                    );
                }
            }
            Err(e) => {
                self.status_message = format!("В буфере нет изображения: {e}");
            }
        }
    }

    fn trigger_post_processing(&mut self) {
        if self.project.is_none() {
            return;
        }

        let job_id = self.next_job_id();
        if let Some(proj) = &self.project {
            let _ = self.cmd_tx.send(WorkerCommand::ApplyPostProcessing {
                job_id,
                image: std::sync::Arc::clone(&proj.original),
                mask: std::sync::Arc::clone(&proj.mask),
                settings: self.settings.clone(),
            });
        }
    }

    fn suggested_export_name(&self) -> String {
        self.project
            .as_ref()
            .and_then(|p| p.source_path.as_ref())
            .and_then(|p| p.file_stem())
            .and_then(|s| s.to_str())
            .map(|stem| format!("{stem}_sprite.png"))
            .unwrap_or_else(|| "sprite.png".to_string())
    }

    fn poll_worker_events(&mut self, ctx: &egui::Context) {
        while let Ok(event) = self.evt_rx.try_recv() {
            match event {
                WorkerEvent::ModelDownloadProgress(progress) => {
                    self.download_progress = Some(progress);
                    self.status_message =
                        format!("Скачивание модели: {}%", (progress * 100.0) as u32);
                }
                WorkerEvent::ModelReady => {
                    self.download_progress = None;
                    self.status_message = "Модель готова к работе".into();
                }
                WorkerEvent::ModelError(err) => {
                    self.is_busy = false;
                    self.download_progress = None;
                    self.status_message = format!("Ошибка модели: {err}");
                }
                WorkerEvent::SegmentationDone { job_id, raw_mask } => {
                    if job_id == self.job_counter {
                        if let Some(proj) = &mut self.project {
                            proj.set_initial_mask(raw_mask);
                        }
                        self.trigger_post_processing();
                    }
                }

                WorkerEvent::SpriteReady { job_id, sprite } => {
                    if job_id == self.job_counter {
                        self.is_busy = false;
                        self.status_message = "Готово".into();
                        self.canvas.update_texture(ctx, &sprite);
                        self.latest_sprite = Some(sprite);
                    }
                }
                WorkerEvent::ProcessingError(err) => {
                    self.is_busy = false;
                    self.status_message = err;
                }
            }
        }
    }

    fn handle_drag_and_drop(&mut self, ctx: &egui::Context) {
        let hovered_count = ctx.input(|i| i.raw.hovered_files.len());
        if hovered_count > 0 {
            self.status_message = format!("Отпустите файл для загрузки ({hovered_count})...");
        }

        let dropped_files = ctx.input(|i| i.raw.dropped_files.clone());
        if let Some(file) = dropped_files.into_iter().next() {
            if let Some(path) = file.path {
                self.open_image_file(path);
            } else if let Some(bytes) = file.bytes {
                self.open_image_bytes(file.name, &bytes);
            }
        }
    }
}

impl eframe::App for SpriteCutterApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.poll_worker_events(ctx);
        self.handle_drag_and_drop(ctx);

        let is_downloading = self.download_progress.is_some();

        if !self.is_busy && !is_downloading {
            if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::V)) {
                self.paste_from_clipboard();
            }
            if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Z)) {
                if let Some(proj) = &mut self.project {
                    if proj.undo() {
                        self.trigger_post_processing();
                    }
                }
            }
            if ctx.input(|i| i.modifiers.command && i.key_pressed(egui::Key::Y)) {
                if let Some(proj) = &mut self.project {
                    if proj.redo() {
                        self.trigger_post_processing();
                    }
                }
            }
        }

        let palette = self.theme.palette();
        let (can_undo, can_redo) = self
            .project
            .as_ref()
            .map(|p| (p.can_undo(), p.can_redo()))
            .unwrap_or((false, false));

        TopBottomPanel::top("toolbar")
            .frame(egui::Frame::side_top_panel(&ctx.style()).inner_margin(8.0))
            .show(ctx, |ui| {
                match show_toolbar(
                    ui,
                    self.theme,
                    &palette,
                    self.latest_sprite.is_some(),
                    self.is_busy,
                    can_undo,
                    can_redo,
                ) {
                    ToolbarAction::OpenImage => {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("Изображения", &["png", "jpg", "jpeg", "webp"])
                            .pick_file()
                        {
                            self.open_image_file(path);
                        }
                    }
                    ToolbarAction::PasteClipboard => self.paste_from_clipboard(),
                    ToolbarAction::LoadModel => {
                        if let Some(path) = rfd::FileDialog::new()
                            .add_filter("ONNX Model", &["onnx"])
                            .pick_file()
                        {
                            self.status_message = "Загрузка модели...".into();
                            let _ = self.cmd_tx.send(WorkerCommand::LoadModel(path));
                        }
                    }
                    ToolbarAction::Undo => {
                        if let Some(proj) = &mut self.project {
                            if proj.undo() {
                                self.trigger_post_processing();
                            }
                        }
                    }
                    ToolbarAction::Redo => {
                        if let Some(proj) = &mut self.project {
                            if proj.redo() {
                                self.trigger_post_processing();
                            }
                        }
                    }
                    ToolbarAction::SaveSprite => {
                        if let Some(sprite) = &self.latest_sprite {
                            let default_name = self.suggested_export_name();
                            if let Some(path) = rfd::FileDialog::new()
                                .set_file_name(&default_name)
                                .add_filter("PNG Image", &["png"])
                                .save_file()
                            {
                                if let Err(e) = sprite.save(&path) {
                                    self.status_message = format!("Ошибка сохранения: {e}");
                                } else {
                                    self.status_message = "Спрайт успешно сохранен!".into();
                                }
                            }
                        }
                    }
                    ToolbarAction::ResetView => self.canvas.reset_view(),
                    ToolbarAction::ToggleTheme => {
                        self.theme = self.theme.toggle();
                        self.theme.apply(ctx);
                    }
                    ToolbarAction::None => {}
                }
            });
        // Адаптивный брейкпоинт: < 760px -> нижняя панель, >= 760px -> боковая панель справа
        let is_compact = ctx.screen_rect().width() < 760.0;
        if is_compact {
            TopBottomPanel::bottom("settings_bottom_panel")
                .resizable(false)
                .min_height(185.0)
                .frame(egui::Frame::side_top_panel(&ctx.style()).inner_margin(10.0))
                .show(ctx, |ui| {
                    if show_settings_panel(
                        ui,
                        &palette,
                        &mut self.settings,
                        self.canvas.sprite_size,
                        self.download_progress,
                        &self.status_message,
                        true,
                    ) {
                        self.trigger_post_processing();
                    }
                });
        } else {
            SidePanel::right("settings_side_panel")
                .resizable(false)
                .default_width(270.0)
                .frame(egui::Frame::side_top_panel(&ctx.style()).inner_margin(12.0))
                .show(ctx, |ui| {
                    if show_settings_panel(
                        ui,
                        &palette,
                        &mut self.settings,
                        self.canvas.sprite_size,
                        self.download_progress,
                        &self.status_message,
                        false,
                    ) {
                        self.trigger_post_processing();
                    }
                });
        }
        CentralPanel::default()
            .frame(egui::Frame::none())
            .show(ctx, |ui| {
                self.canvas.show(ui, &palette, is_downloading);
            });
    }
}
