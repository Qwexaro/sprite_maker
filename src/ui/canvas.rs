use super::theme::ThemePalette;
use egui::{Color32, ColorImage, Pos2, Rect, Sense, Stroke, TextureHandle, TextureOptions, Ui, Vec2};
use image::RgbaImage;

pub struct CanvasState {
    pub zoom: f32,
    pub pan: Vec2,
    pub texture: Option<TextureHandle>,
    pub sprite_size: [usize; 2],
}

impl Default for CanvasState {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan: Vec2::ZERO,
            texture: None,
            sprite_size: [0, 0],
        }
    }
}

impl CanvasState {
    pub fn update_texture(&mut self, ctx: &egui::Context, rgba: &RgbaImage) {
        let size = [rgba.width() as usize, rgba.height() as usize];
        let pixels = rgba.as_flat_samples();
        let color_image = ColorImage::from_rgba_unmultiplied(size, pixels.as_slice());

        self.sprite_size = size;
        self.texture = Some(ctx.load_texture("sprite_preview", color_image, TextureOptions::LINEAR));
    }

    pub fn reset_view(&mut self) {
        self.zoom = 1.0;
        self.pan = Vec2::ZERO;
    }

    pub fn show(&mut self, ui: &mut Ui, palette: &ThemePalette, is_downloading_model: bool) {
        let (rect, response) = ui.allocate_exact_size(ui.available_size(), Sense::drag());

        if response.hovered() {
            let scroll = ui.input(|i| i.raw_scroll_delta.y);
            if scroll != 0.0 {
                let factor = if scroll > 0.0 { 1.1 } else { 0.9 };
                self.zoom = (self.zoom * factor).clamp(0.05, 20.0);
            }
        }

        if response.dragged() {
            self.pan += response.drag_delta();
        }

        let painter = ui.painter_at(rect);
        draw_workspace_background(&painter, rect, palette);

        if let Some(tex) = &self.texture {
            let img_size =
                Vec2::new(self.sprite_size[0] as f32, self.sprite_size[1] as f32) * self.zoom;
            let center = rect.center() + self.pan;
            let img_rect = Rect::from_center_size(center, img_size);

            draw_checkerboard(&painter, img_rect, palette);

            painter.image(
                tex.id(),
                img_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
            painter.rect_stroke(img_rect, 0.0, Stroke::new(1.0_f32, palette.image_border));
        } else {
            draw_empty_state(&painter, rect, palette, is_downloading_model);
        }

        let is_hovering_file = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
        if is_hovering_file {
            painter.rect_filled(
                rect,
                0.0,
                Color32::from_rgba_unmultiplied(
                    palette.accent.r(),
                    palette.accent.g(),
                    palette.accent.b(),
                    35,
                ),
            );
            painter.rect_stroke(
                rect.shrink(4.0),
                8.0,
                Stroke::new(2.5_f32, palette.accent),
            );
        }
    }
}

fn draw_workspace_background(painter: &egui::Painter, rect: Rect, palette: &ThemePalette) {
    painter.rect_filled(rect, 0.0, palette.canvas_bg);

    let grid_step = 32.0;
    let stroke = Stroke::new(1.0_f32, palette.grid_line);

    let mut x = rect.min.x;
    while x <= rect.max.x {
        painter.line_segment([Pos2::new(x, rect.min.y), Pos2::new(x, rect.max.y)], stroke);
        x += grid_step;
    }

    let mut y = rect.min.y;
    while y <= rect.max.y {
        painter.line_segment([Pos2::new(rect.min.x, y), Pos2::new(rect.max.x, y)], stroke);
        y += grid_step;
    }
}

fn draw_empty_state(
    painter: &egui::Painter,
    rect: Rect,
    palette: &ThemePalette,
    is_downloading_model: bool,
) {
    let card_w = 440.0_f32.min(rect.width() - 32.0).max(240.0);
    let card_rect = Rect::from_center_size(rect.center(), Vec2::new(card_w, 136.0));

    painter.rect_filled(card_rect, 12.0, palette.card_bg);
    painter.rect_stroke(
        card_rect,
        12.0,
        Stroke::new(1.5_f32, palette.card_border),
    );

    let title = if is_downloading_model {
        "Подготовка нейросети RMBG-1.4..."
    } else {
        "Перетащите фото сюда или нажмите Ctrl+V"
    };

    let subtitle = if is_downloading_model {
        "Загрузка весов (~176 МБ) выполняется один раз при первом запуске"
    } else {
        "Поддерживаются PNG, JPG, JPEG, WEBP"
    };

    painter.text(
        rect.center() - Vec2::new(0.0, 14.0),
        egui::Align2::CENTER_CENTER,
        title,
        egui::FontId::proportional(16.0),
        palette.text_primary,
    );
    painter.text(
        rect.center() + Vec2::new(0.0, 16.0),
        egui::Align2::CENTER_CENTER,
        subtitle,
        egui::FontId::proportional(12.5),
        palette.text_secondary,
    );
}

fn draw_checkerboard(painter: &egui::Painter, rect: Rect, palette: &ThemePalette) {
    let tile = 16.0;
    painter.rect_filled(rect, 0.0, palette.checker_light);

    let cols = (rect.width() / tile).ceil() as i32;
    let rows = (rect.height() / tile).ceil() as i32;

    for r in 0..rows {
        for c in 0..cols {
            if (r + c) % 2 == 0 {
                let min = Pos2::new(rect.min.x + c as f32 * tile, rect.min.y + r as f32 * tile);
                let max = Pos2::new(
                    (min.x + tile).min(rect.max.x),
                    (min.y + tile).min(rect.max.y),
                );
                painter.rect_filled(Rect::from_min_max(min, max), 0.0, palette.checker_dark);
            }
        }
    }
}
