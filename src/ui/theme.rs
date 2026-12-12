use egui::{Color32, Rounding, Stroke, Style, Visuals};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppTheme {
    Dark,
    Light,
}

impl AppTheme {
    pub fn toggle(self) -> Self {
        match self {
            Self::Dark => Self::Light,
            Self::Light => Self::Dark,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Dark => "Светлая тема",
            Self::Light => "Тёмная тема",
        }
    }

    pub fn palette(self) -> ThemePalette {
        match self {
            Self::Dark => ThemePalette {
                canvas_bg: Color32::from_rgb(20, 22, 27),
                grid_line: Color32::from_rgba_unmultiplied(255, 255, 255, 9),
                card_bg: Color32::from_rgb(28, 31, 38),
                card_border: Color32::from_rgb(58, 64, 78),
                text_primary: Color32::from_rgb(236, 240, 248),
                text_secondary: Color32::from_rgb(148, 157, 174),
                accent: Color32::from_rgb(56, 189, 248),
                accent_text: Color32::from_rgb(12, 18, 28),
                checker_light: Color32::from_gray(205),
                checker_dark: Color32::from_gray(165),
                image_border: Color32::from_gray(90),
            },
            Self::Light => ThemePalette {
                canvas_bg: Color32::from_rgb(241, 244, 249),
                grid_line: Color32::from_rgba_unmultiplied(15, 23, 42, 12),
                card_bg: Color32::from_rgb(255, 255, 255),
                card_border: Color32::from_rgb(203, 213, 225),
                text_primary: Color32::from_rgb(15, 23, 42),
                text_secondary: Color32::from_rgb(100, 116, 139),
                accent: Color32::from_rgb(2, 132, 199),
                accent_text: Color32::WHITE,
                checker_light: Color32::from_gray(248),
                checker_dark: Color32::from_gray(216),
                image_border: Color32::from_rgb(148, 163, 184),
            },
        }
    }

    pub fn apply(self, ctx: &egui::Context) {
        let p = self.palette();
        let mut visuals = match self {
            Self::Dark => Visuals::dark(),
            Self::Light => Visuals::light(),
        };

        visuals.window_fill = p.card_bg;
        visuals.panel_fill = p.card_bg;
        visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.card_border);
        visuals.widgets.inactive.rounding = Rounding::same(6.0);
        visuals.widgets.hovered.rounding = Rounding::same(6.0);
        visuals.widgets.active.rounding = Rounding::same(6.0);
        visuals.selection.bg_fill = p.accent;

        let mut style = Style {
            visuals,
            ..Default::default()
        };
        style.spacing.item_spacing = egui::vec2(8.0, 8.0);
        style.spacing.button_padding = egui::vec2(10.0, 6.0);

        ctx.set_style(style);
    }
}

pub struct ThemePalette {
    pub canvas_bg: Color32,
    pub grid_line: Color32,
    pub card_bg: Color32,
    pub card_border: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub checker_light: Color32,
    pub checker_dark: Color32,
    pub image_border: Color32,
}
