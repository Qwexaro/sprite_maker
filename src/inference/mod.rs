pub mod engine;
pub mod tensor_ops;

use anyhow::Result;
use image::{DynamicImage, GrayImage};

pub trait BackgroundSegmenter: Send + Sync {
    fn predict_mask(&mut self, img: &DynamicImage) -> Result<GrayImage>;
}
