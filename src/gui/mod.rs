mod audiocontrols;
mod controls;
pub mod display_filter;
mod drag_drop;
mod emulation;
mod file_explorer;
mod fpscap;
mod fullscreen;
mod layout;
mod loadingscreen;
mod playback;
mod recent_roms;
mod resource_monitor;
mod restart;
mod save_states;
mod screen_dirty;
mod settings;
pub mod vsync;

use crate::audio::AudioOut;
use crate::consoles::roms::load::LoadedRom;
use crate::save_files::state_slot_exists;
use drag_drop::handle_drag_and_drop;
use eframe::egui;
use emulation::EmulationRunner;
use file_explorer::RomExplorer;
use fullscreen::Fullscreen;
use layout::{render_status_bar, render_top_bar, render_viewport};
use loadingscreen::{BootAssets, LoadingScreen, SlowMoReplay};
use playback::PlaybackControl;
use recent_roms::RecentRoms;
use save_states::SaveStateControl;
use screen_dirty::ScreenRenderer;
use settings::Settings;
use std::sync::Arc;

#[derive(PartialEq, Clone, Copy)]
pub enum ConsoleType {
    Chip8,
    GameBoy,
    GameBoyColor,
    Nes,
}

enum AppBootState {
    Loading(LoadingScreen),
    Ready(Box<ActiveRustBox>),
}

pub struct RustBoxApp {
    state: AppBootState,
}

impl RustBoxApp {
    pub fn new(_ctx: &egui::Context) -> Self {
        Self {
            state: AppBootState::Loading(LoadingScreen::new()),
        }
    }
}

impl eframe::App for RustBoxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        match &mut self.state {
            AppBootState::Loading(loader) => {
                if let Some(assets) = loader.update(ctx) {
                    self.state = AppBootState::Ready(Box::new(ActiveRustBox::from_assets(assets)));
                    ctx.request_repaint();
                }
            }
            AppBootState::Ready(app) => {
                app.update_ui(ctx);
            }
        }
    }
}

struct ActiveRustBox {
    selected_console: ConsoleType,
    audio: Arc<AudioOut>,
    runner: EmulationRunner,
    screen: ScreenRenderer,
    rom_explorer: RomExplorer,
    recent_roms: RecentRoms,
    rom_loaded: bool,
    playback: PlaybackControl,
    save_states: SaveStateControl,
    fullscreen: Fullscreen,
    rom_name: String,
    last_rom_data: Option<Vec<u8>>,
    settings: Settings,
    last_viewport_size: egui::Vec2,
    slowmo_replay: SlowMoReplay,
}

impl ActiveRustBox {
    fn from_assets(assets: BootAssets) -> Self {
        Self {
            selected_console: ConsoleType::Chip8,
            audio: assets.audio,
            runner: assets.runner,
            screen: assets.screen,
            rom_explorer: assets.rom_explorer,
            recent_roms: assets.recent_roms,
            rom_loaded: false,
            playback: PlaybackControl::new(),
            save_states: SaveStateControl::new(),
            fullscreen: Fullscreen::new(),
            rom_name: "No ROM Loaded".to_string(),
            last_rom_data: None,
            settings: assets.settings,
            last_viewport_size: egui::vec2(640.0_f32, 576.0_f32),
            slowmo_replay: SlowMoReplay::new(),
        }
    }

    fn active_palette_for(&self, target: ConsoleType) -> [u32; 4] {
        match target {
            ConsoleType::Chip8 => self.settings.chip8_palette.colors(),
            ConsoleType::GameBoy | ConsoleType::GameBoyColor | ConsoleType::Nes => {
                self.settings.gb_palette.colors()
            }
        }
    }

    fn apply_active_palette(&mut self) {
        let colors = self.active_palette_for(self.selected_console);
        self.runner.set_palette(colors);
        self.screen.mark_dirty();
    }

    fn switch_console(&mut self, target: ConsoleType) {
        self.audio.clear();
        self.selected_console = target;
        let palette = self.active_palette_for(target);
        self.runner.switch_console(target, palette);
        self.screen.reset();
        self.rom_loaded = false;
        self.playback.reset();
        self.rom_name = "No ROM Loaded".to_string();
        self.last_rom_data = None;
    }

    fn apply_loaded_rom(&mut self, loaded: LoadedRom) {
        let target = match loaded.ext.as_str() {
            "ch8" => ConsoleType::Chip8,
            "gb" => ConsoleType::GameBoy,
            "gbc" => ConsoleType::GameBoyColor,
            "nes" => ConsoleType::Nes,
            _ => return,
        };

        if let Some(path) = &loaded.source_path {
            self.recent_roms.record(path);
        }

        self.audio.clear();
        self.selected_console = target;
        let palette = self.active_palette_for(target);
        self.runner.load_rom(
            target,
            palette,
            loaded.display_name.clone(),
            loaded.data.clone(),
        );
        self.last_rom_data = Some(loaded.data);
        self.rom_name = loaded.display_name;
        self.rom_loaded = true;
        self.playback.reset();
        self.screen.reset();
    }

    fn reset_console(&mut self) {
        let target = self.selected_console;
        let saved_rom = self.last_rom_data.clone();
        let saved_name = self.rom_name.clone();

        self.switch_console(target);
        if let Some(data) = saved_rom {
            let palette = self.active_palette_for(target);
            self.runner
                .load_rom(target, palette, saved_name.clone(), data.clone());
            self.last_rom_data = Some(data);
            self.rom_name = saved_name;
            self.rom_loaded = true;
            self.screen.reset();
        }
    }

    fn on_pause_toggled(&mut self) {
        self.runner.reset_timing();
        if self.playback.paused {
            self.audio.clear();
        }
    }

    fn handle_save_state_requests(&mut self) {
        if !self.rom_loaded {
            return;
        }
        let slot = self.save_states.active_slot;
        if self.save_states.save_requested {
            self.runner.save_state(slot);
            self.save_states.notify_saved(slot);
        }
        if self.save_states.load_requested && state_slot_exists(&self.rom_name, slot) {
            self.audio.clear();
            self.runner.load_state(slot);
            self.screen.mark_dirty();
            self.save_states.notify_loaded(slot);
        }
    }

    fn update_ui(&mut self, ctx: &egui::Context) {
        if !self.settings.controls.is_capturing() && !self.slowmo_replay.is_active() {
            self.fullscreen.handle_hotkeys(ctx);
            if self.playback.handle_hotkeys(ctx, self.rom_loaded) {
                self.on_pause_toggled();
            }
            self.save_states.handle_hotkeys(ctx, self.rom_loaded);
        }

        if !self.fullscreen.active {
            let actions = render_top_bar(
                ctx,
                self.rom_loaded,
                &self.rom_name,
                &mut self.playback,
                &mut self.save_states,
                self.selected_console,
                &mut self.rom_explorer,
                &mut self.recent_roms,
                &mut self.fullscreen,
                &mut self.settings,
            );

            if let Some(rom) = actions.loaded_rom {
                self.apply_loaded_rom(rom);
            }
            if actions.toggle_pause {
                self.on_pause_toggled();
            }
            if actions.reset {
                self.reset_console();
            }
            if let Some(target) = actions.switch_console {
                self.switch_console(target);
            }
            if actions.settings_changes.palette_changed {
                self.apply_active_palette();
            }
            if actions.settings_changes.audio_changed {
                self.settings.audio.apply(&self.audio);
            }
            if actions.settings_changes.replay_loading_slowmo {
                self.slowmo_replay.start();
            }
        }

        self.handle_save_state_requests();

        let actively_running =
            self.rom_loaded && !self.playback.paused && !self.slowmo_replay.is_active();
        let step_single_frame =
            self.rom_loaded && self.playback.paused && self.playback.step_requested;

        let (frame, generation) = self.runner.sync_and_pull_frame(
            ctx,
            actively_running,
            step_single_frame,
            self.playback.speed_multiplier(),
            self.settings.fps_cap,
            self.selected_console,
            &self.settings.controls,
        );

        let core_name = frame.core_name;
        let resolution = frame.resolution;
        let texture = self
            .screen
            .texture(ctx, resolution, &frame.pixels, generation);

        if !self.fullscreen.active {
            render_status_bar(
                ctx,
                core_name,
                &self.rom_name,
                resolution,
                self.last_viewport_size,
                self.settings.display,
                self.rom_loaded,
                &self.playback,
                &mut self.save_states,
            );
        }

        self.last_viewport_size = render_viewport(
            ctx,
            &self.fullscreen,
            self.settings.display,
            texture,
            resolution,
        );

        self.settings
            .render_overlays(ctx, self.rom_loaded, self.runner.game_fps);

        if let Some(dropped_rom) = handle_drag_and_drop(ctx) {
            self.apply_loaded_rom(dropped_rom);
        }

        self.slowmo_replay.update(ctx);

        let target_step = self
            .settings
            .fps_cap
            .emu_step_duration()
            .map(|d| d / (self.playback.speed_multiplier().max(1) as f64));

        ScreenRenderer::schedule_repaint(
            ctx,
            actively_running,
            target_step,
            self.settings.resource_monitor.enabled,
        );
    }
}


