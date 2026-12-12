use super::{
    BackgroundSegmenter,
    tensor_ops::{image_to_tensor, tensor_to_mask},
};
use anyhow::{Context, Result, anyhow};
use image::{DynamicImage, GrayImage};
use ort::{
    session::{Session, builder::GraphOptimizationLevel},
    value::Tensor,
};
use std::path::Path;

pub struct OnnxSegmenter {
    session: Session,
}

impl OnnxSegmenter {
    pub fn from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let env = ort::init()
            .build()
            .map_err(|e| anyhow!("Не удалось инициализировать ONNX Environment: {e}"))?;

        let session = Session::builder(&env)
            .map_err(|e| anyhow!("{e}"))?
            .with_optimization_level(GraphOptimizationLevel::Level3)
            .map_err(|e| anyhow!("{e}"))?
            .with_intra_threads(4)
            .map_err(|e| anyhow!("{e}"))?
            .with_memory_pattern(false)
            .map_err(|e| anyhow!("{e}"))?
            .commit_from_file(path)
            .map_err(|e| anyhow!("{e}"))
            .context("Не удалось загрузить ONNX-модель")?;

        Ok(Self { session })
    }
}

impl BackgroundSegmenter for OnnxSegmenter {
    fn predict_mask(&mut self, img: &DynamicImage) -> Result<GrayImage> {
        let input_tensor = image_to_tensor(img);
        let tensor = Tensor::from_array(input_tensor).map_err(|e| anyhow!("{e}"))?;

        let outputs = self
            .session
            .run(ort::inputs![tensor])
            .map_err(|e| anyhow!("{e}"))?;

        let mask = {
            let (shape, data) = outputs[0]
                .try_extract_tensor::<f32>()
                .map_err(|e| anyhow!("{e}"))?;

            let dims: Vec<usize> = shape.iter().map(|&d| d as usize).collect();
            let array_view = ndarray::ArrayViewD::from_shape(dims, data)?;
            tensor_to_mask(array_view, img)?
        };

        drop(outputs);
        Ok(mask)
    }
}
