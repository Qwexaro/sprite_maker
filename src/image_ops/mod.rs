pub mod crop;
pub mod decontaminate;
pub mod mask;

use crate::domain::ProcessingSettings;
use image::{DynamicImage, GrayImage, RgbaImage};

pub fn compose_sprite(
    orig: &DynamicImage,
    raw_mask: &GrayImage,
    settings: &ProcessingSettings,
) -> RgbaImage {
    let processed_mask =
        mask::refine_mask(raw_mask, settings.alpha_threshold, settings.feather_radius);
    let mut rgba = mask::apply_alpha_mask(orig, &processed_mask);

    if settings.decontaminate_strength > 0.01 {
        decontaminate::remove_color_fringe(&mut rgba, settings.decontaminate_strength);
    }

    if settings.auto_crop {
        crop::trim_transparent(&rgba, settings.alpha_threshold, settings.padding)
    } else {
        rgba
    }
}
