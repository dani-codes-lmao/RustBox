use super::console_factory::create_console;
use super::shared::{SharedState, WorkerCommand};
use super::snapshot::publish_snapshot;
use crate::audio::AudioProducer;
use crate::core::Console;
use crate::save_files::{read_save_file, read_state_file, write_save_file, write_state_file};
use eframe::egui;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Instant;

pub struct WorkerLoopState {
    pub console: Box<dyn Console>,
    pub active_rom_name: Option<String>,
    pub next_deadline: Instant,
    pub fps_window_start: Instant,
    pub fps_frames: u32,
    pub last_ui_notify: Instant,
    pub last_save_flush: Instant,
}

pub enum CommandTickOutcome {
    Continue { step_once: bool },
    Shutdown,
}

pub fn flush_battery_save(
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

pub fn drain_commands(
    cmd_rx: &Receiver<WorkerCommand>,
    state: &mut WorkerLoopState,
    audio: &AudioProducer,
    shared: &SharedState,
    ctx: &egui::Context,
) -> CommandTickOutcome {
    let mut step_once = false;

    loop {
        match cmd_rx.try_recv() {
            Ok(WorkerCommand::Shutdown) | Err(TryRecvError::Disconnected) => {
                flush_battery_save(&mut state.console, &state.active_rom_name, false);
                return CommandTickOutcome::Shutdown;
            }
            Ok(WorkerCommand::SwitchConsole { target, palette }) => {
                flush_battery_save(&mut state.console, &state.active_rom_name, false);
                state.active_rom_name = None;
                state.console = create_console(target, palette);
                audio.set_beep(false);
                shared.set_game_fps(0.0);
                state.fps_window_start = Instant::now();
                state.fps_frames = 0;
                state.next_deadline = Instant::now();
                publish_snapshot(
                    state.console.as_ref(),
                    shared,
                    ctx,
                    true,
                    &mut state.last_ui_notify,
                );
            }
            Ok(WorkerCommand::LoadRom {
                target,
                palette,
                rom_name,
                data,
            }) => {
                flush_battery_save(&mut state.console, &state.active_rom_name, false);
                state.console = create_console(target, palette);
                state.console.load_rom(&data);
                if state.console.has_battery_save() {
                    if let Some(saved) = read_save_file(&rom_name) {
                        state.console.import_save_data(&saved);
                    }
                }
                state.active_rom_name = Some(rom_name);
                state.last_save_flush = Instant::now();
                audio.set_beep(false);
                shared.set_game_fps(0.0);
                state.fps_window_start = Instant::now();
                state.fps_frames = 0;
                state.next_deadline = Instant::now();
                publish_snapshot(
                    state.console.as_ref(),
                    shared,
                    ctx,
                    true,
                    &mut state.last_ui_notify,
                );
            }
            Ok(WorkerCommand::SetPalette(palette)) => {
                state.console.set_palette(palette);
                publish_snapshot(
                    state.console.as_ref(),
                    shared,
                    ctx,
                    true,
                    &mut state.last_ui_notify,
                );
            }
            Ok(WorkerCommand::SaveState { slot }) => {
                if let Some(ref name) = state.active_rom_name {
                    if let Some(state_bytes) = state.console.save_state() {
                        write_state_file(name, slot, &state_bytes);
                    }
                }
            }
            Ok(WorkerCommand::LoadState { slot }) => {
                if let Some(ref name) = state.active_rom_name {
                    if let Some(state_bytes) = read_state_file(name, slot) {
                        if state.console.load_state(&state_bytes) {
                            flush_battery_save(&mut state.console, &state.active_rom_name, false);
                            state.next_deadline = Instant::now();
                            publish_snapshot(
                                state.console.as_ref(),
                                shared,
                                ctx,
                                true,
                                &mut state.last_ui_notify,
                            );
                        }
                    }
                }
            }
            Ok(WorkerCommand::StepOnce) => {
                step_once = true;
            }
            Ok(WorkerCommand::ResetTiming) => {
                flush_battery_save(&mut state.console, &state.active_rom_name, false);
                state.next_deadline = Instant::now();
                state.fps_window_start = Instant::now();
                state.fps_frames = 0;
            }
            Err(TryRecvError::Empty) => break,
        }
    }

    CommandTickOutcome::Continue { step_once }
}
