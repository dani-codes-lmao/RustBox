use super::shared::{FrameSnapshot, SharedState, WorkerCommand};
use crate::audio::AudioProducer;
use crate::consoles::chip8::Chip8;
use crate::consoles::gameboy::GameBoy;
use crate::consoles::gameboycolor::GameBoyColor;
use crate::consoles::nes::Nes;
use crate::core::Console;
use crate::gui::ConsoleType;
use crate::save_files::{
    read_save_file, read_state_file, write_save_file, write_state_file,
};
use eframe::egui;
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

pub fn create_console(target: ConsoleType, palette: [u32; 4]) -> Box<dyn Console> {
    let mut console: Box<dyn Console> = match target {
        ConsoleType::Chip8 => Box::new(Chip8::new()),
        ConsoleType::GameBoy => Box::new(GameBoy::new()),
        ConsoleType::GameBoyColor => Box::new(GameBoyColor::new()),
        ConsoleType::Nes => Box::new(Nes::new()),
    };
    console.set_palette(palette);
    console
}

fn flush_battery_save(
    console: &mut Box<dyn Console>,
    active_rom_name: &Option<String>,
    force: bool,
) {
    let Some(ref name) = active_rom_name else {
        return;
    };
    if !console.has_battery_save() {
        return;
    }
    if !force && !console.is_save_dirty() {
        return;
    }
    if let Some(save_bytes) = console.export_save_data() {
        write_save_file(name, &save_bytes);
        console.clear_save_dirty();
    }
}

pub fn publish_snapshot(
    console: &dyn Console,
    shared: &SharedState,
    ctx: &egui::Context,
    force: bool,
    last_ui_notify: &mut Instant,
) {
    let resolution = console.resolution();
    let src = console.get_frame_buffer();
    let mut changed = force;

    if let Ok(mut snap) = shared.frame.lock() {
        if snap.core_name != console.name()
            || snap.resolution != resolution
            || snap.pixels.len() != src.len()
        {
            snap.core_name = console.name();
            snap.resolution = resolution;
            snap.pixels.resize(src.len(), 0);
            snap.pixels.copy_from_slice(src);
            changed = true;
        } else if snap.pixels.as_slice() != src {
            snap.pixels.copy_from_slice(src);
            changed = true;
        }
    }

    if changed {
        shared.generation.fetch_add(1, Ordering::Release);
        if force || last_ui_notify.elapsed() >= Duration::from_millis(16) {
            *last_ui_notify = Instant::now();
            ctx.request_repaint();
        }
    }
}

pub fn run_worker(
    ctx: egui::Context,
    initial_palette: [u32; 4],
    audio: AudioProducer,
    shared: Arc<SharedState>,
    cmd_rx: Receiver<WorkerCommand>,
) {
    let mut console = create_console(ConsoleType::Chip8, initial_palette);
    let mut active_rom_name: Option<String> = None;
    let mut audio_scratch: Vec<f32> = Vec::with_capacity(2048);
    let mut next_deadline = Instant::now();
    let mut fps_window_start = Instant::now();
    let mut fps_frames: u32 = 0;
    let mut last_ui_notify = Instant::now() - Duration::from_secs(1);
    let mut last_save_flush = Instant::now();

    loop {
        let mut step_once = false;

        loop {
            match cmd_rx.try_recv() {
                Ok(WorkerCommand::Shutdown) | Err(TryRecvError::Disconnected) => {
                    flush_battery_save(&mut console, &active_rom_name, false);
                    return;
                }
                Ok(WorkerCommand::SwitchConsole { target, palette }) => {
                    flush_battery_save(&mut console, &active_rom_name, false);
                    active_rom_name = None;
                    console = create_console(target, palette);
                    audio.set_beep(false);
                    shared.set_game_fps(0.0);
                    fps_window_start = Instant::now();
                    fps_frames = 0;
                    next_deadline = Instant::now();
                    publish_snapshot(console.as_ref(), &shared, &ctx, true, &mut last_ui_notify);
                }
                Ok(WorkerCommand::LoadRom {
                    target,
                    palette,
                    rom_name,
                    data,
                }) => {
                    flush_battery_save(&mut console, &active_rom_name, false);
                    console = create_console(target, palette);
                    console.load_rom(&data);
                    if console.has_battery_save() {
                        if let Some(saved) = read_save_file(&rom_name) {
                            console.import_save_data(&saved);
                        }
                    }
                    active_rom_name = Some(rom_name);
                    last_save_flush = Instant::now();
                    audio.set_beep(false);
                    shared.set_game_fps(0.0);
                    fps_window_start = Instant::now();
                    fps_frames = 0;
                    next_deadline = Instant::now();
                    publish_snapshot(console.as_ref(), &shared, &ctx, true, &mut last_ui_notify);
                }
                Ok(WorkerCommand::SetPalette(palette)) => {
                    console.set_palette(palette);
                    publish_snapshot(console.as_ref(), &shared, &ctx, true, &mut last_ui_notify);
                }
                Ok(WorkerCommand::SaveState { slot }) => {
                    if let Some(ref name) = active_rom_name {
                        if let Some(state_bytes) = console.save_state() {
                            write_state_file(name, slot, &state_bytes);
                        }
                    }
                }
                Ok(WorkerCommand::LoadState { slot }) => {
                    if let Some(ref name) = active_rom_name {
                        if let Some(state_bytes) = read_state_file(name, slot) {
                            if console.load_state(&state_bytes) {
                                flush_battery_save(&mut console, &active_rom_name, false);
                                next_deadline = Instant::now();
                                publish_snapshot(
                                    console.as_ref(),
                                    &shared,
                                    &ctx,
                                    true,
                                    &mut last_ui_notify,
                                );
                            }
                        }
                    }
                }
                Ok(WorkerCommand::StepOnce) => {
                    step_once = true;
                }
                Ok(WorkerCommand::ResetTiming) => {
                    flush_battery_save(&mut console, &active_rom_name, false);
                    next_deadline = Instant::now();
                    fps_window_start = Instant::now();
                    fps_frames = 0;
                }
                Err(TryRecvError::Empty) => break,
            }
        }

        let is_running = shared.running.load(Ordering::Acquire);
        if !is_running && !step_once {
            flush_battery_save(&mut console, &active_rom_name, false);
            audio.set_beep(false);
            shared.set_game_fps(0.0);
            next_deadline = Instant::now();
            fps_window_start = Instant::now();
            fps_frames = 0;
            thread::sleep(Duration::from_millis(12));
            continue;
        }

        if let Ok(keys) = shared.keys.lock() {
            console.set_keys(&keys);
        }

        let speed = if step_once {
            1
        } else {
            shared.speed_multiplier.load(Ordering::Relaxed).max(1) as usize
        };

        let sample_rate = audio.sample_rate();
        for _ in 0..speed {
            console.tick_frame();
            audio_scratch.clear();
            console.drain_audio_samples(sample_rate, &mut audio_scratch);
            if !audio_scratch.is_empty() {
                audio.push_samples(&audio_scratch);
            }
        }

        if last_save_flush.elapsed() >= Duration::from_secs(2) {
            flush_battery_save(&mut console, &active_rom_name, false);
            last_save_flush = Instant::now();
        }

        audio.set_beep(console.is_audio_active() && (is_running || step_once));
        publish_snapshot(
            console.as_ref(),
            &shared,
            &ctx,
            step_once,
            &mut last_ui_notify,
        );

        if step_once {
            flush_battery_save(&mut console, &active_rom_name, false);
            next_deadline = Instant::now();
            continue;
        }

        fps_frames += speed as u32;
        let elapsed_fps = fps_window_start.elapsed().as_secs_f64();
        if elapsed_fps >= 0.35 {
            shared.set_game_fps((fps_frames as f64 / elapsed_fps) as f32);
            fps_window_start = Instant::now();
            fps_frames = 0;
        }

        let step_ns = shared.get_target_step_ns();
        if step_ns > 0 {
            let step_dur = Duration::from_nanos(step_ns);
            next_deadline += step_dur;
            let now = Instant::now();
            if next_deadline > now {
                let remaining = next_deadline - now;
                if remaining > Duration::from_micros(600) {
                    thread::sleep(remaining - Duration::from_micros(400));
                }
                while Instant::now() < next_deadline {
                    std::hint::spin_loop();
                }
            } else {
                next_deadline = now;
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
