use image::{imageops, Rgba, RgbaImage};

pub fn trim_transparent(img: &RgbaImage, alpha_threshold: u8, padding: u32) -> RgbaImage {
    let (w, h) = img.dimensions();
    let (mut min_x, mut min_y, mut max_x, mut max_y) = (w, h, 0, 0);

    for (x, y, pixel) in img.enumerate_pixels() {
        if pixel[3] > alpha_threshold {
            min_x = min_x.min(x);
            min_y = min_y.min(y);
            max_x = max_x.max(x);
            max_y = max_y.max(y);
        }
    }

    if min_x > max_x || min_y > max_y {
        return img.clone();
    }

    let crop_w = max_x - min_x + 1;
    let crop_h = max_y - min_y + 1;
    let cropped = imageops::crop_imm(img, min_x, min_y, crop_w, crop_h).to_image();

    if padding == 0 {
        return cropped;
    }

    let mut padded = RgbaImage::from_pixel(
        crop_w + padding * 2,
        crop_h + padding * 2,
        Rgba([0, 0, 0, 0]),
    );
    imageops::overlay(&mut padded, &cropped, padding as i64, padding as i64);
    padded
}
