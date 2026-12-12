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
            sprite_size: [0, 0]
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

    pub fn show(&mut self, ui: &mut Ui) {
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
        painter.rect_filled(rect, 0.0, Color32::from_gray(28));

        if let Some(tex) = &self.texture {
            let img_size = Vec2::new(self.sprite_size[0] as f32, self.sprite_size[1] as f32) * self.zoom;
            let center = rect.center() + self.pan;
            let img_rect = Rect::from_center_size(center, img_size);

            draw_checkerboard(&painter, img_rect);

            painter.image(
                tex.id(),
                img_rect,
                Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                Color32::WHITE,
            );
            painter.rect_stroke(img_rect, 0.0, Stroke::new(1.0_f32, Color32::from_gray(90)));
        } else {
            painter.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                "Перетащите фото сюда или нажмите «Открыть фото»",
                egui::FontId::proportional(18.0),
                Color32::from_gray(150),
            );
        }
    }
}

fn draw_checkerboard(painter: &egui::Painter, rect: Rect) {
    let tile = 16.0;
    let c1 = Color32::from_gray(200);
    let c2 = Color32::from_gray(240);

    painter.rect_filled(rect, 0.0, c1);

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
                painter.rect_filled(Rect::from_min_max(min, max), 0.0, c2);
            }
        }
    }
}
