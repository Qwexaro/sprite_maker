use super::protocol::{WorkerCommand, WorkerEvent};
use crate::{
    image_ops::compose_sprite,
    inference::{engine::OnnxSegmenter, BackgroundSegmenter},
};
use crossbeam_channel::{Receiver, Sender};
use egui::Context;

pub fn run_loop(cmd_rx: Receiver<WorkerCommand>, evt_tx: Sender<WorkerEvent>, ctx: Context) {
    let mut segmenter: Option<Box<dyn BackgroundSegmenter>> = None;

    while let Ok(mut cmd) = cmd_rx.recv() {
        while let Ok(newer_cmd) = cmd_rx.try_recv() {
            match (&cmd, &newer_cmd) {
                (
                    WorkerCommand::ApplyPostProcessing { .. },
                    WorkerCommand::ApplyPostProcessing { .. },
                ) => cmd = newer_cmd,
                _ => {
                    process_single_command(&mut segmenter, cmd, &evt_tx, &ctx);
                    cmd = newer_cmd;
                }
            }
        }

        process_single_command(&mut segmenter, cmd, &evt_tx, &ctx);
    }
}

fn process_single_command(
    segmenter: &mut Option<Box<dyn BackgroundSegmenter>>,
    cmd: WorkerCommand,
    evt_tx: &Sender<WorkerEvent>,
    ctx: &Context,
) {
    match cmd {
        WorkerCommand::LoadModel(path) => match OnnxSegmenter::from_file(&path) {
            Ok(model) => {
                *segmenter = Some(Box::new(model));
                let _ = evt_tx.send(WorkerEvent::ModelReady);
            }
            Err(e) => {
                let _ = evt_tx.send(WorkerEvent::ModelError(format!("{e:#}")));
            }
        },
        WorkerCommand::RunSegmentation { job_id, image } => {
            if let Some(model) = segmenter {
                match model.predict_mask(&image) {
                    Ok(raw_mask) => {
                        let _ = evt_tx.send(WorkerEvent::SegmentationDone { job_id, raw_mask });
                    }
                    Err(e) => {
                        let _ = evt_tx.send(WorkerEvent::ProcessingError(format!("{e:#}")));
                    }
                }
            } else {
                let _ = evt_tx.send(WorkerEvent::ProcessingError(
                    "Модель не загружена (поместите rmbg-1.4.onnx в папку models/)".into(),
                ));
            }
        }
        WorkerCommand::ApplyPostProcessing {
            job_id,
            image,
            mask,
            settings,
        } => {
            let sprite = compose_sprite(&image, &mask, &settings);
            let _ = evt_tx.send(WorkerEvent::SpriteReady { job_id, sprite });
        }
    }
    ctx.request_repaint();
}
