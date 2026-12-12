use super::protocol::{WorkerCommand, WorkerEvent};
use crate::{
    image_ops::compose_sprite,
    inference::{engine::OnnxSegmenter, BackgroundSegmenter},
};
use anyhow::{anyhow, Context, Result};
use crossbeam_channel::{Receiver, Sender};
use egui::Context as EguiContext;
use std::{
    fs::{self, File},
    io::{Read, Write},
    path::Path,
};

pub fn run_loop(cmd_rx: Receiver<WorkerCommand>, evt_tx: Sender<WorkerEvent>, ctx: EguiContext) {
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
    ctx: &EguiContext,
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
        WorkerCommand::DownloadAndLoadModel { url, dest_path } => {
            match download_file_with_progress(&url, &dest_path, evt_tx, ctx) {
                Ok(()) => match OnnxSegmenter::from_file(&dest_path) {
                    Ok(model) => {
                        *segmenter = Some(Box::new(model));
                        let _ = evt_tx.send(WorkerEvent::ModelReady);
                    }
                    Err(e) => {
                        let _ = fs::remove_file(&dest_path);
                        let _ = evt_tx.send(WorkerEvent::ModelError(format!("{e:#}")));
                    }
                },
                Err(e) => {
                    let _ = evt_tx.send(WorkerEvent::ModelError(format!(
                        "Ошибка скачивания модели: {e:#}"
                    )));
                }
            }
        }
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
                    "Модель не загружена. Дождитесь окончания скачивания или укажите файл.".into(),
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

fn download_file_with_progress(
    url: &str,
    dest_path: &Path,
    evt_tx: &Sender<WorkerEvent>,
    ctx: &EguiContext,
) -> Result<()> {
    if let Some(parent) = dest_path.parent() {
        fs::create_dir_all(parent).context("Не удалось создать директорию models")?;
    }

    let response = ureq::get(url)
        .call()
        .map_err(|e| anyhow!("Сетевой запрос не удался: {e}"))?;

    let total_size: Option<u64> = response
        .headers()
        .get("content-length")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse().ok());

    let tmp_path = dest_path.with_extension("onnx.part");
    let mut file = File::create(&tmp_path).context("Не удалось создать временный файл модели")?;
    let mut reader = response.into_body().into_reader();

    let mut buffer = [0u8; 64 * 1024];
    let mut downloaded: u64 = 0;
    let mut last_reported_percent: u32 = 0;

    let download_res: Result<()> = (|| {
        loop {
            let bytes_read = reader.read(&mut buffer).context("Ошибка чтения потока")?;
            if bytes_read == 0 {
                break;
            }
            file.write_all(&buffer[..bytes_read])
                .context("Ошибка записи файла на диск")?;

            downloaded += bytes_read as u64;
            if let Some(total) = total_size {
                if total > 0 {
                    let progress = downloaded as f32 / total as f32;
                    let percent = (progress * 100.0) as u32;
                    if percent > last_reported_percent {
                        last_reported_percent = percent;
                        let _ = evt_tx.send(WorkerEvent::ModelDownloadProgress(progress));
                        ctx.request_repaint();
                    }
                }
            }
        }
        file.flush()?;
        Ok(())
    })();

    drop(file);

    if let Err(e) = download_res {
        let _ = fs::remove_file(&tmp_path);
        return Err(e);
    }

    if downloaded < 1_000_000 {
        let _ = fs::remove_file(&tmp_path);
        anyhow::bail!(
            "Скачанный файл слишком мал ({downloaded} байт) - сервер вернул HTML вместо бинарной модели"
        );
    }

    fs::rename(&tmp_path, dest_path).context("Не удалось сохранить итоговый файл модели")?;
    Ok(())
}
