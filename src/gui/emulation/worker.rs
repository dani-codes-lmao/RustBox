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

const NATIVE_CONSOLE_HZ: f64 = 60.0;
const NATIVE_FRAME_SECS: f64 = 1.0 / NATIVE_CONSOLE_HZ;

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
    let mut last_tick_instant = Instant::now();
    let mut emu_accumulator_secs: f64 = 0.0;
    let mut loop_iterations: u32 = 0;

    loop {
        let loop_start = Instant::now();

        let step_once = match drain_commands(&cmd_rx, &mut state, &audio, &shared, &ctx) {
            CommandTickOutcome::Shutdown => return,
            CommandTickOutcome::Continue { step_once } => step_once,
        };

        let is_running = shared.running.load(Ordering::Acquire);
        if !is_running && !step_once {
            was_running = false;
            emu_accumulator_secs = 0.0;
            last_tick_instant = Instant::now();
            flush_battery_save(&mut state.console, &state.active_rom_name, false);
            audio.set_beep(false);
            shared.set_game_fps(0.0);
            shared.set_loop_fps(0.0);
            state.fps_window_start = Instant::now();
            state.fps_frames = 0;
            loop_iterations = 0;
            thread::sleep(Duration::from_millis(12));
            continue;
        }

        if !was_running && is_running {
            was_running = true;
            emu_accumulator_secs = NATIVE_FRAME_SECS;
            last_tick_instant = Instant::now();
            state.fps_window_start = Instant::now();
            state.fps_frames = 0;
            loop_iterations = 0;
        }

        if let Ok(keys) = shared.keys.lock() {
            state.console.set_keys(&keys);
        }

        let speed = if step_once {
            1
        } else {
            shared.speed_multiplier.load(Ordering::Relaxed).max(1)
        };
        let delta_locked = shared.delta_lock.load(Ordering::Relaxed);

        let frames_to_step: u32 = if step_once {
            emu_accumulator_secs = 0.0;
            last_tick_instant = Instant::now();
            1
        } else if !delta_locked {
            emu_accumulator_secs = 0.0;
            last_tick_instant = Instant::now();
            speed
        } else {
            let now = Instant::now();
            let raw_dt = now
                .saturating_duration_since(last_tick_instant)
                .as_secs_f64()
                .min(0.1);
            last_tick_instant = now;

            let step_ns = shared.get_target_step_ns();
            let effective_hz = if step_ns > 0 {
                (1_000_000_000.0 / (step_ns as f64)).min(NATIVE_CONSOLE_HZ)
            } else {
                NATIVE_CONSOLE_HZ
            };
            let target_period = 1.0 / effective_hz;

            emu_accumulator_secs += raw_dt * (speed as f64);
            let max_accum = target_period * (speed as f64) * 2.0;
            if emu_accumulator_secs > max_accum {
                emu_accumulator_secs = max_accum;
            }

            let mut count = 0u32;
            while emu_accumulator_secs >= target_period {
                emu_accumulator_secs -= target_period;
                count += 1;
            }
            count
        };

        if frames_to_step > 0 {
            let sample_rate = audio.sample_rate();
            for _ in 0..frames_to_step {
                state.console.tick_frame();
                audio_scratch.clear();
                state.console.drain_audio_samples(sample_rate, &mut audio_scratch);
                if !audio_scratch.is_empty() {
                    audio.push_samples(&audio_scratch);
                }
            }

            publish_snapshot(
                state.console.as_ref(),
                &shared,
                &ctx,
                step_once,
                &mut state.last_ui_notify,
            );
        }

        if state.last_save_flush.elapsed() >= Duration::from_secs(2) {
            flush_battery_save(&mut state.console, &state.active_rom_name, false);
            state.last_save_flush = Instant::now();
        }

        audio.set_beep(state.console.is_audio_active() && (is_running || step_once));

        if step_once {
            flush_battery_save(&mut state.console, &state.active_rom_name, false);
            continue;
        }

        state.fps_frames += frames_to_step;
        loop_iterations += 1;
        let elapsed_fps = state.fps_window_start.elapsed().as_secs_f64();
        if elapsed_fps >= 0.35 {
            shared.set_game_fps((state.fps_frames as f64 / elapsed_fps) as f32);
            shared.set_loop_fps((loop_iterations as f64 / elapsed_fps) as f32);
            state.fps_window_start = Instant::now();
            state.fps_frames = 0;
            loop_iterations = 0;
        }

        let step_ns = shared.get_target_step_ns();
        let pace_ns = if step_ns > 0 {
            step_ns
        } else {
            2_000_000
        };
        let deadline = loop_start + Duration::from_nanos(pace_ns);
        let now = Instant::now();
        if deadline > now {
            let remaining = deadline - now;
            if remaining > Duration::from_millis(2) {
                thread::sleep(remaining - Duration::from_millis(2));
            }
            while Instant::now() < deadline {
                std::hint::spin_loop();
            }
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
