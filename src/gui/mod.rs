mod controls;
mod file_explorer;
mod fpscap;
mod fullscreen;
mod settings;

use crate::audio::AudioOut;
use crate::consoles::roms::load::{load_builtin, open_external_rom, LoadedRom};
use crate::consoles::{chip8::Chip8, gameboy::GameBoy};
use crate::core::Console;
use controls::poll_keys;
use eframe::egui;
use file_explorer::render_builtin_explorer;
use fullscreen::Fullscreen;
use settings::Settings;
use std::time::Instant;

#[derive(PartialEq, Clone, Copy)]
enum ConsoleType {
    Chip8,
    GameBoy,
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
        audio.set_volume(settings.volume);
        audio.set_muted(settings.muted);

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
            ConsoleType::GameBoy => self.settings.gb_palette.colors(),
        };
        self.console.set_palette(colors);
    }

    fn switch_console(&mut self, target: ConsoleType) {
        self.audio.clear();
        self.selected_console = target;
        self.console = match target {
            ConsoleType::Chip8 => Box::new(Chip8::new()),
            ConsoleType::GameBoy => Box::new(GameBoy::new()),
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

        // Top & Bottom UI Bars
        if !self.fullscreen.active {
            egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("📦 RustBox");
                    ui.separator();

                    if ui.button("📂 Load ROM").clicked() {
                        if let Some(rom) = open_external_rom() {
                            self.apply_loaded_rom(rom);
                        }
                    }

                    if let Some(rom) = render_builtin_explorer(ui) {
                        self.apply_loaded_rom(load_builtin(rom));
                    }

                    let pause_label = if self.paused { "▶ Resume" } else { "⏸ Pause" };
                    if ui.button(pause_label).clicked() {
                        self.paused = !self.paused;
                        self.emu_accumulator = 0.0;
                        if self.paused {
                            self.audio.clear();
                        }
                    }

                    if ui.button("🔄 Reset").clicked() {
                        self.reset_console();
                    }

                    self.fullscreen.render_button(ctx, ui);

                    ui.separator();
                    ui.label("Console:");

                    if ui
                        .selectable_label(self.selected_console == ConsoleType::Chip8, "CHIP-8")
                        .clicked()
                    {
                        self.switch_console(ConsoleType::Chip8);
                    }

                    if ui
                        .selectable_label(self.selected_console == ConsoleType::GameBoy, "Game Boy")
                        .clicked()
                    {
                        self.switch_console(ConsoleType::GameBoy);
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let changes = self.settings.render_menu(ui);
                        if changes.palette_changed {
                            self.apply_active_palette();
                        }
                        if changes.audio_changed {
                            self.audio.set_volume(self.settings.volume);
                            self.audio.set_muted(self.settings.muted);
                        }
                    });
                });
            });

            egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(format!("Core: {}", self.console.name()));
                    ui.separator();
                    ui.label(format!("ROM: {}", self.rom_name));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        let (w, h) = self.console.resolution();
                        ui.label(format!("{}x{}", w, h));
                    });
                });
            });
        }

        // Delta-Locked Game Emulation Loop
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
        let fb = self.console.get_frame_buffer();

        let pixels: Vec<egui::Color32> = fb
            .iter()
            .map(|&px| {
                let r = ((px >> 16) & 0xFF) as u8;
                let g = ((px >> 8) & 0xFF) as u8;
                let b = (px & 0xFF) as u8;
                egui::Color32::from_rgb(r, g, b)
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

        // Center Viewport
        egui::CentralPanel::default()
            .frame(self.fullscreen.panel_frame(ctx))
            .show(ctx, |ui| {
                ui.centered_and_justified(|ui| {
                    let available = ui.available_size();
                    let aspect = width as f32 / height as f32;

                    let mut display_w = available.x;
                    let mut display_h = display_w / aspect;

                    if display_h > available.y {
                        display_h = available.y;
                        display_w = display_h * aspect;
                    }

                    ui.image((texture.id(), egui::vec2(display_w, display_h)));
                });
            });

        self.settings.render_overlays(ctx, self.game_fps);
        ctx.request_repaint();
    }
}
