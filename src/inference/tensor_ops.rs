use anyhow::Result;
use image::{imageops::FilterType, DynamicImage, GenericImageView, GrayImage, ImageBuffer, Luma};
use ndarray::{Array4, ArrayViewD, Axis};

pub const MODEL_INPUT_SIZE: u32 = 1024;

pub fn image_to_tensor(img: &DynamicImage) -> Array4<f32> {
    let resized = img.resize_exact(MODEL_INPUT_SIZE, MODEL_INPUT_SIZE, FilterType::Triangle);
    let rgb = resized.to_rgb8();
    let size = MODEL_INPUT_SIZE as usize;

    let mut tensor = Array4::<f32>::zeros((1, 3, size, size));
    for (x, y, pixel) in rgb.enumerate_pixels() {
        let xi = x as usize;
        let yi = y as usize;
        tensor[[0, 0, yi, xi]] = (pixel[0] as f32 / 255.0) - 0.5;
        tensor[[0, 1, yi, xi]] = (pixel[1] as f32 / 255.0) - 0.5;
        tensor[[0, 2, yi, xi]] = (pixel[2] as f32 / 255.0) - 0.5;
    }
    tensor
}

pub fn tensor_to_mask(output: ArrayViewD<f32>, orig_img: &DynamicImage) -> Result<GrayImage> {
    let (orig_w, orig_h) = orig_img.dimensions();
    let batch_view = output.index_axis(Axis(0), 0);
    let mask_view = batch_view.index_axis(Axis(0), 0);

    let mut mask_img = ImageBuffer::<Luma<u8>, Vec<u8>>::new(MODEL_INPUT_SIZE, MODEL_INPUT_SIZE);
    for (x, y, pixel) in mask_img.enumerate_pixels_mut() {
        let val = (mask_view[[y as usize, x as usize]].clamp(0.0, 1.0) * 255.0) as u8;
        *pixel = Luma([val]);
    }

    Ok(image::imageops::resize(
        &mask_img,
        orig_w,
        orig_h,
        FilterType::CatmullRom,
    ))
}
