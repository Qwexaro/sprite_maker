use image::{imageops, DynamicImage, GrayImage, Luma, Rgba, RgbaImage};

pub fn refine_mask(mask: &GrayImage, threshold: u8, feather_radius: f32) -> GrayImage {
    let mut result = mask.clone();

    if feather_radius > 0.1 {
        result = imageops::blur(&result, feather_radius);
    }

    for pixel in result.pixels_mut() {
        let a = pixel[0];
        if a <= threshold {
            *pixel = Luma([0]);
        } else if threshold < 255 {
            let normalized = ((a - threshold) as f32 / (255 - threshold) as f32 * 255.0) as u8;
            *pixel = Luma([normalized]);
        }
    }
    result
}

pub fn apply_alpha_mask(orig: &DynamicImage, mask: &GrayImage) -> RgbaImage {
    let mut rgba = orig.to_rgba8();
    for (x, y, pixel) in rgba.enumerate_pixels_mut() {
        let alpha = mask.get_pixel(x, y)[0];
        *pixel = Rgba([pixel[0], pixel[1], pixel[2], alpha]);
    }
    rgba
}
