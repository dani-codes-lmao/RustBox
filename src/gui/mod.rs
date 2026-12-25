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

use crate::audio::AudioOut;
use crate::consoles::roms::load::LoadedRom;
use crate::consoles::{chip8::Chip8, gameboy::GameBoy, gameboycolor::GameBoyColor};
use crate::core::Console;
use eframe::egui;
use emulation::EmulationRunner;
use file_explorer::RomExplorer;
use fullscreen::Fullscreen;
use layout::{render_status_bar, render_top_bar, render_viewport};
use playback::PlaybackControl;
use screen_dirty::ScreenRenderer;
use settings::Settings;
use std::time::Instant;

#[derive(PartialEq, Clone, Copy)]
pub enum ConsoleType {
    Chip8,
    GameBoy,
    GameBoyColor,
}

pub struct RustBoxApp {
    selected_console: ConsoleType,
    console: Box<dyn Console>,
    audio: AudioOut,
    runner: EmulationRunner,
    screen: ScreenRenderer,
    rom_explorer: RomExplorer,
    rom_loaded: bool,
    playback: PlaybackControl,
    fullscreen: Fullscreen,
    rom_name: String,
    last_rom_data: Option<Vec<u8>>,
    settings: Settings,
    last_frame_time: Instant,
}

impl RustBoxApp {
    pub fn new() -> Self {
        let settings = Settings::new();
        let mut console: Box<dyn Console> = Box::new(Chip8::new());
        console.set_palette(settings.chip8_palette.colors());

        let audio = AudioOut::new();
        settings.audio.apply(&audio);

        Self {
            selected_console: ConsoleType::Chip8,
            console,
            audio,
            runner: EmulationRunner::new(),
            screen: ScreenRenderer::new(),
            rom_explorer: RomExplorer::new(),
            rom_loaded: false,
            playback: PlaybackControl::new(),
            fullscreen: Fullscreen::new(),
            rom_name: "No ROM Loaded".to_string(),
            last_rom_data: None,
            settings,
            last_frame_time: Instant::now(),
        }
    }

    fn apply_active_palette(&mut self) {
        let colors = match self.selected_console {
            ConsoleType::Chip8 => self.settings.chip8_palette.colors(),
            ConsoleType::GameBoy | ConsoleType::GameBoyColor => self.settings.gb_palette.colors(),
        };
        self.console.set_palette(colors);
        self.screen.mark_dirty();
    }

    fn switch_console(&mut self, target: ConsoleType) {
        self.audio.clear();
        self.selected_console = target;
        self.console = match target {
            ConsoleType::Chip8 => Box::new(Chip8::new()),
            ConsoleType::GameBoy => Box::new(GameBoy::new()),
            ConsoleType::GameBoyColor => Box::new(GameBoyColor::new()),
        };
        self.apply_active_palette();
        self.screen.reset();
        self.rom_loaded = false;
        self.playback.reset();
        self.rom_name = "No ROM Loaded".to_string();
        self.last_rom_data = None;
        self.runner.reset_timing();
    }

    fn apply_loaded_rom(&mut self, loaded: LoadedRom) {
        match loaded.ext.as_str() {
            "ch8" => self.switch_console(ConsoleType::Chip8),
            "gb" => self.switch_console(ConsoleType::GameBoy),
            "gbc" => self.switch_console(ConsoleType::GameBoyColor),
            _ => return,
        }

        self.console.load_rom(&loaded.data);
        self.last_rom_data = Some(loaded.data);
        self.rom_name = loaded.display_name;
        self.rom_loaded = true;
        self.playback.reset();
        self.screen.mark_dirty();
        self.runner.reset_timing();
    }

    fn reset_console(&mut self) {
        let target = self.selected_console;
        let saved_rom = self.last_rom_data.clone();
        let saved_name = self.rom_name.clone();

        self.switch_console(target);
        if let Some(data) = saved_rom {
            self.console.load_rom(&data);
            self.last_rom_data = Some(data);
            self.rom_name = saved_name;
            self.rom_loaded = true;
            self.screen.mark_dirty();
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

        let now = Instant::now();
        let dt = now.duration_since(self.last_frame_time).as_secs_f64();
        self.last_frame_time = now;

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

            render_status_bar(
                ctx,
                self.console.name(),
                &self.rom_name,
                self.console.resolution(),
                self.rom_loaded,
                &self.playback,
            );
        }

        let actively_running = self.rom_loaded && !self.playback.paused;
        let step_single_frame =
            self.rom_loaded && self.playback.paused && self.playback.step_requested;

        if self.runner.step(
            ctx,
            dt,
            actively_running,
            step_single_frame,
            self.playback.speed_multiplier(),
            self.settings.fps_cap,
            self.selected_console,
            &self.settings.controls,
            self.console.as_mut(),
            &self.audio,
        ) {
            self.screen.mark_dirty();
        }

        let resolution = self.console.resolution();
        let texture = self.screen.texture(ctx, self.console.as_ref());
        render_viewport(ctx, &self.fullscreen, texture, resolution);

        self.settings
            .render_overlays(ctx, self.rom_loaded, self.runner.game_fps);
        ScreenRenderer::schedule_repaint(
            ctx,
            actively_running,
            self.settings.resource_monitor.enabled,
        );
    }
}
