mod commands;
mod console_factory;
mod shared;
mod snapshot;
mod worker;

use crate::audio::AudioOut;
use crate::gui::controls::{poll_keys, ControlConfig};
use crate::gui::fpscap::FpsCap;
use crate::gui::ConsoleType;
use eframe::egui;
use shared::{FrameSnapshot, SharedState, WorkerCommand};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{self, Sender};
use std::sync::Arc;
use std::thread::{self, JoinHandle};
use worker::{initial_snapshot, run_worker};

pub struct EmulationRunner {
    cmd_tx: Sender<WorkerCommand>,
    shared: Arc<SharedState>,
    worker_handle: Option<JoinHandle<()>>,
    cached_frame: FrameSnapshot,
    cached_generation: u64,
    pub game_fps: f32,
    pub loop_fps: f32,
}

impl EmulationRunner {
    pub fn new(ctx: &egui::Context, initial_palette: [u32; 4], audio: Arc<AudioOut>) -> Self {
        let initial = initial_snapshot(initial_palette);
        let shared = Arc::new(SharedState::new(initial.clone()));
        let (cmd_tx, cmd_rx) = mpsc::channel();

        let audio_producer = audio.producer();
        let worker_ctx = ctx.clone();
        let worker_shared = Arc::clone(&shared);
        let worker_handle = thread::Builder::new()
            .name("rustbox-emu-worker".to_string())
            .spawn(move || {
                run_worker(
                    worker_ctx,
                    initial_palette,
                    audio_producer,
                    worker_shared,
                    cmd_rx,
                );
            })
            .ok();

        Self {
            cmd_tx,
            shared,
            worker_handle,
            cached_frame: initial,
            cached_generation: 1,
            game_fps: 0.0,
            loop_fps: 0.0,
        }
    }

    pub fn set_palette(&mut self, palette: [u32; 4]) {
        let _ = self.cmd_tx.send(WorkerCommand::SetPalette(palette));
    }

    pub fn switch_console(&mut self, target: ConsoleType, palette: [u32; 4]) {
        self.shared.running.store(false, Ordering::Release);
        self.game_fps = 0.0;
        self.loop_fps = 0.0;
        let _ = self
            .cmd_tx
            .send(WorkerCommand::SwitchConsole { target, palette });
    }

    pub fn load_rom(
        &mut self,
        target: ConsoleType,
        palette: [u32; 4],
        rom_name: String,
        data: Vec<u8>,
    ) {
        self.game_fps = 0.0;
        self.loop_fps = 0.0;
        let _ = self.cmd_tx.send(WorkerCommand::LoadRom {
            target,
            palette,
            rom_name,
            data,
        });
    }

    pub fn save_state(&mut self, slot: u8) {
        let _ = self.cmd_tx.send(WorkerCommand::SaveState { slot });
    }

    pub fn load_state(&mut self, slot: u8) {
        self.game_fps = 0.0;
        self.loop_fps = 0.0;
        let _ = self.cmd_tx.send(WorkerCommand::LoadState { slot });
    }

    pub fn reset_timing(&mut self) {
        self.game_fps = 0.0;
        self.loop_fps = 0.0;
        let _ = self.cmd_tx.send(WorkerCommand::ResetTiming);
    }

    #[allow(clippy::too_many_arguments)]
    pub fn sync_and_pull_frame(
        &mut self,
        ctx: &egui::Context,
        actively_running: bool,
        step_single_frame: bool,
        speed_multiplier: u32,
        fps_cap: FpsCap,
        delta_lock: bool,
        selected_console: ConsoleType,
        controls: &ControlConfig,
    ) -> (&FrameSnapshot, u64) {
        let keys = poll_keys(ctx, selected_console, controls);
        if let Ok(mut shared_keys) = self.shared.keys.lock() {
            *shared_keys = keys;
        }

        self.shared
            .speed_multiplier
            .store(speed_multiplier.max(1), Ordering::Relaxed);
        self.shared.delta_lock.store(delta_lock, Ordering::Relaxed);
        self.shared
            .set_target_step_secs(fps_cap.emu_step_duration());
        self.shared
            .running
            .store(actively_running, Ordering::Release);

        if step_single_frame {
            let _ = self.cmd_tx.send(WorkerCommand::StepOnce);
        }

        let current_gen = self.shared.generation.load(Ordering::Acquire);
        if current_gen != self.cached_generation {
            if let Ok(snap) = self.shared.frame.lock() {
                self.cached_frame.core_name = snap.core_name;
                self.cached_frame.resolution = snap.resolution;
                if self.cached_frame.pixels.len() != snap.pixels.len() {
                    self.cached_frame.pixels.resize(snap.pixels.len(), 0);
                }
                self.cached_frame.pixels.copy_from_slice(&snap.pixels);
                self.cached_generation = current_gen;
            }
        }

        if actively_running {
            self.game_fps = self.shared.get_game_fps();
            self.loop_fps = self.shared.get_loop_fps();
        } else {
            self.game_fps = 0.0;
            self.loop_fps = 0.0;
        }

        (&self.cached_frame, self.cached_generation)
    }
}

impl Drop for EmulationRunner {
    fn drop(&mut self) {
        self.shared.running.store(false, Ordering::Release);
        let _ = self.cmd_tx.send(WorkerCommand::Shutdown);
        if let Some(handle) = self.worker_handle.take() {
            let _ = handle.join();
        }
    }
}
