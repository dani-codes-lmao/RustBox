use super::commands::{drain_commands, flush_battery_save, CommandTickOutcome, WorkerLoopState};
use super::console_factory::create_console;
use super::shared::{FrameSnapshot, SharedState, WorkerCommand};
use super::snapshot::publish_snapshot;
use crate::audio::AudioProducer;
use crate::gui::ConsoleType;
use eframe::egui;
use std::sync::atomic::Ordering;
use std::sync::mpsc::Receiver;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

pub fn run_worker(
    ctx: egui::Context,
    initial_palette: [u32; 4],
    audio: AudioProducer,
    shared: Arc<SharedState>,
    cmd_rx: Receiver<WorkerCommand>,
) {
    let now = Instant::now();
    let mut state = WorkerLoopState {
        console: create_console(ConsoleType::Chip8, initial_palette),
        active_rom_name: None,
        next_deadline: now,
        fps_window_start: now,
        fps_frames: 0,
        last_ui_notify: now - Duration::from_secs(1),
        last_save_flush: now,
    };

    let mut audio_scratch: Vec<f32> = Vec::with_capacity(2048);
    let mut was_running = false;

    loop {
        let step_once = match drain_commands(&cmd_rx, &mut state, &audio, &shared, &ctx) {
            CommandTickOutcome::Shutdown => return,
            CommandTickOutcome::Continue { step_once } => step_once,
        };

        let is_running = shared.running.load(Ordering::Acquire);
        if !is_running && !step_once {
            was_running = false;
            flush_battery_save(&mut state.console, &state.active_rom_name, false);
            audio.set_beep(false);
            shared.set_game_fps(0.0);
            state.next_deadline = Instant::now();
            state.fps_window_start = Instant::now();
            state.fps_frames = 0;
            thread::sleep(Duration::from_millis(12));
            continue;
        }

        if !was_running && is_running {
            was_running = true;
            state.next_deadline = Instant::now();
            state.fps_window_start = Instant::now();
            state.fps_frames = 0;
        }

        if let Ok(keys) = shared.keys.lock() {
            state.console.set_keys(&keys);
        }

        let speed = if step_once {
            1
        } else {
            shared.speed_multiplier.load(Ordering::Relaxed).max(1) as usize
        };

        let sample_rate = audio.sample_rate();
        for _ in 0..speed {
            state.console.tick_frame();
            audio_scratch.clear();
            state.console.drain_audio_samples(sample_rate, &mut audio_scratch);
            if !audio_scratch.is_empty() {
                audio.push_samples(&audio_scratch);
            }
        }

        if state.last_save_flush.elapsed() >= Duration::from_secs(2) {
            flush_battery_save(&mut state.console, &state.active_rom_name, false);
            state.last_save_flush = Instant::now();
        }

        audio.set_beep(state.console.is_audio_active() && (is_running || step_once));
        publish_snapshot(
            state.console.as_ref(),
            &shared,
            &ctx,
            step_once,
            &mut state.last_ui_notify,
        );

        if step_once {
            flush_battery_save(&mut state.console, &state.active_rom_name, false);
            state.next_deadline = Instant::now();
            continue;
        }

        state.fps_frames += speed as u32;
        let elapsed_fps = state.fps_window_start.elapsed().as_secs_f64();
        if elapsed_fps >= 0.35 {
            shared.set_game_fps((state.fps_frames as f64 / elapsed_fps) as f32);
            state.fps_window_start = Instant::now();
            state.fps_frames = 0;
        }

        let step_ns = shared.get_target_step_ns();
        if step_ns > 0 {
            let step_dur = Duration::from_nanos(step_ns);
            let now = Instant::now();
            if now.saturating_duration_since(state.next_deadline) > step_dur {
                state.next_deadline = now + step_dur;
            } else {
                state.next_deadline += step_dur;
            }
            if state.next_deadline > now {
                let remaining = state.next_deadline - now;
                if remaining > Duration::from_micros(600) {
                    thread::sleep(remaining - Duration::from_micros(400));
                }
                while Instant::now() < state.next_deadline {
                    std::hint::spin_loop();
                }
            }
        } else {
            thread::yield_now();
        }
    }
}

pub fn initial_snapshot(palette: [u32; 4]) -> FrameSnapshot {
    let console = create_console(ConsoleType::Chip8, palette);
    FrameSnapshot {
        core_name: console.name(),
        resolution: console.resolution(),
        pixels: console.get_frame_buffer().to_vec(),
    }
}
