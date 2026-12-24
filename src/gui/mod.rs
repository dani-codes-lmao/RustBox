mod audiocontrols;
mod controls;
mod file_explorer;
mod fpscap;
mod fullscreen;
mod layout;
mod resource_monitor;
mod settings;

use crate::audio::AudioOut;
use crate::consoles::roms::load::LoadedRom;
use crate::consoles::{chip8::Chip8, gameboy::GameBoy, gameboycolor::GameBoyColor};
use crate::core::Console;
use controls::poll_keys;
use eframe::egui;
use fullscreen::Fullscreen;
use layout::{render_status_bar, render_top_bar, render_viewport};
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
    audio_scratch: Vec<f32>,
    texture: Option<egui::TextureHandle>,
    paused: bool,
    fullscreen: Fullscreen,
    rom_name: String,
    last_rom_data: Option<Vec<u8>>,
    settings: Settings,
    last_frame_time: Instant,
    emu_accumulator: f64,
    game_fps: f32,
    fps_timer: f64,
    ticks_this_second: u32,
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
            audio_scratch: Vec::with_capacity(4096),
            texture: None,
            paused: false,
            fullscreen: Fullscreen::new(),
            rom_name: "No ROM Loaded".to_string(),
            last_rom_data: None,
            settings,
            last_frame_time: Instant::now(),
            emu_accumulator: 0.0,
            game_fps: 60.0,
            fps_timer: 0.0,
            ticks_this_second: 0,
        }
    }

    fn apply_active_palette(&mut self) {
        let colors = match self.selected_console {
            ConsoleType::Chip8 => self.settings.chip8_palette.colors(),
            ConsoleType::GameBoy | ConsoleType::GameBoyColor => self.settings.gb_palette.colors(),
        };
        self.console.set_palette(colors);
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
        self.texture = None;
        self.rom_name = "No ROM Loaded".to_string();
        self.last_rom_data = None;
        self.emu_accumulator = 0.0;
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
        self.paused = false;
        self.emu_accumulator = 0.0;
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
        }
    }
}

impl eframe::App for RustBoxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.fullscreen.handle_hotkeys(ctx);

        let now = Instant::now();
        let dt = now.duration_since(self.last_frame_time).as_secs_f64();
        self.last_frame_time = now;

        if !self.fullscreen.active {
            let actions = render_top_bar(
                ctx,
                self.paused,
                self.selected_console,
                &mut self.fullscreen,
                &mut self.settings,
            );

            if let Some(rom) = actions.loaded_rom {
                self.apply_loaded_rom(rom);
            }
            if actions.toggle_pause {
                self.paused = !self.paused;
                self.emu_accumulator = 0.0;
                if self.paused {
                    self.audio.clear();
                }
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
            );
        }

        if !self.paused {
            let keys = poll_keys(ctx);
            self.console.set_keys(&keys);

            match self.settings.fps_cap.emu_step_duration() {
                Some(emu_step) => {
                    self.emu_accumulator += dt.min(0.25);
                    while self.emu_accumulator >= emu_step {
                        self.console.tick_frame();
                        self.emu_accumulator -= emu_step;
                        self.ticks_this_second += 1;
                    }
                }
                None => {
                    for _ in 0..8 {
                        self.console.tick_frame();
                        self.ticks_this_second += 1;
                    }
                }
            }

            self.audio.set_beep(self.console.is_audio_active());
            self.audio_scratch.clear();
            self.console
                .drain_audio_samples(self.audio.sample_rate(), &mut self.audio_scratch);
            if !self.audio_scratch.is_empty() {
                self.audio.push_samples(&self.audio_scratch);
            }
        } else {
            self.audio.set_beep(false);
        }

        self.fps_timer += dt;
        if self.fps_timer >= 0.25 {
            self.game_fps = self.ticks_this_second as f32 / self.fps_timer as f32;
            self.ticks_this_second = 0;
            self.fps_timer = 0.0;
        }

        let (width, height) = self.console.resolution();
        let pixels: Vec<egui::Color32> = self
            .console
            .get_frame_buffer()
            .iter()
            .map(|&px| {
                egui::Color32::from_rgb(
                    ((px >> 16) & 0xFF) as u8,
                    ((px >> 8) & 0xFF) as u8,
                    (px & 0xFF) as u8,
                )
            })
            .collect();

        let color_image = egui::ColorImage {
            size: [width, height],
            pixels,
        };

        let texture = self.texture.get_or_insert_with(|| {
            ctx.load_texture("emu_screen", color_image.clone(), egui::TextureOptions::NEAREST)
        });
        texture.set(color_image, egui::TextureOptions::NEAREST);

        render_viewport(ctx, &self.fullscreen, texture, (width, height));

        self.settings.render_overlays(ctx, self.game_fps);
        ctx.request_repaint();
    }
}
