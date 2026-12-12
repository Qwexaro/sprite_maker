use crate::domain::ProcessingSettings;
use image::{DynamicImage, GrayImage, RgbaImage};
use std::path::PathBuf;

pub enum WorkerCommand {
    LoadModel(PathBuf),
    DownloadAndLoadModel {
        url: String,
        dest_path: PathBuf,
    },
    RunSegmentation {
        job_id: u64,
        image: DynamicImage,
    },
    ApplyPostProcessing {
        job_id: u64,
        image: DynamicImage,
        mask: GrayImage,
        settings: ProcessingSettings,
    },
}

pub enum WorkerEvent {
    ModelDownloadProgress(f32),
    ModelReady,
    ModelError(String),
    SegmentationDone { job_id: u64, raw_mask: GrayImage },
    SpriteReady { job_id: u64, sprite: RgbaImage },
    ProcessingError(String),
}
