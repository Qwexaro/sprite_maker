pub mod protocol;
pub mod runner;

use crossbeam_channel::{unbounded, Receiver, Sender};
use egui::Context;
use protocol::{WorkerCommand, WorkerEvent};
use std::thread;

pub fn spawn_worker(egui_ctx: Context) -> (Sender<WorkerCommand>, Receiver<WorkerEvent>) {
    let (cmd_tx, cmd_rx) = unbounded();
    let (evt_tx, evt_rx) = unbounded();

    thread::spawn(move || {
        runner::run_loop(cmd_rx, evt_tx, egui_ctx);
    });

    (cmd_tx, evt_rx)
}
