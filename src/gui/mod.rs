mod audiocontrols;
mod controls;
mod emulation;
mod file_explorer;
mod fpscap;
mod fullscreen;
mod layout;
mod playback;
mod resource_monitor;
mod restart;
mod screen_dirty;
mod settings;
pub mod vsync;

use crate::audio::AudioOut;
use crate::consoles::roms::load::LoadedRom;
use eframe::egui;
use emulation::EmulationRunner;
use file_explorer::RomExplorer;
use fullscreen::Fullscreen;
use layout::{render_status_bar, render_top_bar, render_viewport};
use playback::PlaybackControl;
use screen_dirty::ScreenRenderer;
use settings::Settings;
use std::sync::Arc;
use std::time::{Duration, Instant};

#[derive(PartialEq, Clone, Copy)]
pub enum ConsoleType {
    Chip8,
    GameBoy,
    GameBoyColor,
}

pub struct RustBoxApp {
    selected_console: ConsoleType,
    audio: Arc<AudioOut>,
    runner: EmulationRunner,
    screen: ScreenRenderer,
    rom_explorer: RomExplorer,
    rom_loaded: bool,
    playback: PlaybackControl,
    fullscreen: Fullscreen,
    rom_name: String,
    last_rom_data: Option<Vec<u8>>,
    settings: Settings,
    last_passive_repaint: Instant,
}

impl RustBoxApp {
    pub fn new(ctx: &egui::Context) -> Self {
        let settings = Settings::new();
        let initial_palette = settings.chip8_palette.colors();
        let audio = Arc::new(AudioOut::new());
        settings.audio.apply(&audio);
        let runner = EmulationRunner::new(ctx, initial_palette, Arc::clone(&audio));

        Self {
            selected_console: ConsoleType::Chip8,
            audio,
            runner,
            screen: ScreenRenderer::new(),
            rom_explorer: RomExplorer::new(),
            rom_loaded: false,
            playback: PlaybackControl::new(),
            fullscreen: Fullscreen::new(),
            rom_name: "No ROM Loaded".to_string(),
            last_rom_data: None,
            settings,
            last_passive_repaint: Instant::now() - Duration::from_secs(1),
        }
    }

    fn active_palette_for(&self, target: ConsoleType) -> [u32; 4] {
        match target {
            ConsoleType::Chip8 => self.settings.chip8_palette.colors(),
            ConsoleType::GameBoy | ConsoleType::GameBoyColor => self.settings.gb_palette.colors(),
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
            _ => return,
        };

        self.audio.clear();
        self.selected_console = target;
        let palette = self.active_palette_for(target);
        self.runner.load_rom(target, palette, loaded.data.clone());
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
            self.runner.load_rom(target, palette, data.clone());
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
}

impl eframe::App for RustBoxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.settings.controls.is_capturing() {
            self.fullscreen.handle_hotkeys(ctx);
            if self.playback.handle_hotkeys(ctx, self.rom_loaded) {
                self.on_pause_toggled();
            }
        }

        if !self.fullscreen.active {
            let actions = render_top_bar(
                ctx,
                self.rom_loaded,
                &mut self.playback,
                self.selected_console,
                &mut self.rom_explorer,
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
        }

        let actively_running = self.rom_loaded && !self.playback.paused;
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
                self.rom_loaded,
                &self.playback,
            );
        }

        render_viewport(ctx, &self.fullscreen, texture, resolution);

        self.settings
            .render_overlays(ctx, self.rom_loaded, self.runner.game_fps);

        let target_step = self
            .settings
            .fps_cap
            .emu_step_duration()
            .map(|d| d / (self.playback.speed_multiplier().max(1) as f64));

        if !actively_running {
            let now = Instant::now();
            if now.duration_since(self.last_passive_repaint) < Duration::from_millis(16) {
                return;
            }
            self.last_passive_repaint = now;
        }

        ScreenRenderer::schedule_repaint(
            ctx,
            actively_running,
            target_step,
            self.settings.resource_monitor.enabled,
        );
    }
}
