#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")] // Hides console popup on Windows

mod consoles;
mod core;

use consoles::{chip8::Chip8, gameboy::GameBoy};
use core::Console;
use eframe::egui;
use rfd::FileDialog;
use std::fs;

#[derive(PartialEq, Clone, Copy)]
enum ConsoleType {
    Chip8,
    GameBoy,
}

struct RustBoxApp {
    selected_console: ConsoleType,
    console: Box<dyn Console>,
    texture: Option<egui::TextureHandle>,
    paused: bool,
    rom_name: String,
    last_rom_data: Option<Vec<u8>>,
}

impl RustBoxApp {
    fn new() -> Self {
        Self {
            selected_console: ConsoleType::Chip8,
            console: Box::new(Chip8::new()),
            texture: None,
            paused: false,
            rom_name: "No ROM Loaded".to_string(),
            last_rom_data: None,
        }
    }

    fn switch_console(&mut self, target: ConsoleType) {
        self.selected_console = target;
        self.console = match target {
            ConsoleType::Chip8 => Box::new(Chip8::new()),
            ConsoleType::GameBoy => Box::new(GameBoy::new()),
        };
        self.texture = None;
        self.rom_name = "No ROM Loaded".to_string();
        self.last_rom_data = None;
    }

    fn open_rom_dialog(&mut self) {
        let file = FileDialog::new()
            .add_filter("All Supported ROMs", &["ch8", "gb"])
            .add_filter("CHIP-8 ROMs", &["ch8"])
            .add_filter("Game Boy ROMs", &["gb"])
            .set_title("Load ROM into RustBox")
            .pick_file();

        if let Some(path) = file {
            if let Ok(data) = fs::read(&path) {
                let ext = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_lowercase();

                match ext.as_str() {
                    "ch8" => self.switch_console(ConsoleType::Chip8),
                    "gb" => self.switch_console(ConsoleType::GameBoy),
                    _ => return,
                }

                self.console.load_rom(&data);
                self.last_rom_data = Some(data);
                self.rom_name = path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();
                self.paused = false;
            }
        }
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

    fn poll_keys(ctx: &egui::Context) -> [bool; 16] {
        ctx.input(|i| {
            [
                i.key_down(egui::Key::X),
                i.key_down(egui::Key::Num1),
                i.key_down(egui::Key::Num2),
                i.key_down(egui::Key::Num3),
                i.key_down(egui::Key::Q),
                i.key_down(egui::Key::W),
                i.key_down(egui::Key::E),
                i.key_down(egui::Key::A),
                i.key_down(egui::Key::S),
                i.key_down(egui::Key::D),
                i.key_down(egui::Key::Z),
                i.key_down(egui::Key::C),
                i.key_down(egui::Key::Num4),
                i.key_down(egui::Key::R),
                i.key_down(egui::Key::F),
                i.key_down(egui::Key::V),
            ]
        })
    }
}

impl eframe::App for RustBoxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Keep running smoothly at 60 FPS
        ctx.request_repaint();

        // 1. Top Navigation & Console Switcher Bar
        egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.heading("📦 RustBox");
                ui.separator();

                if ui.button("📂 Load ROM").clicked() {
                    self.open_rom_dialog();
                }

                let pause_label = if self.paused { "▶ Resume" } else { "⏸ Pause" };
                if ui.button(pause_label).clicked() {
                    self.paused = !self.paused;
                }

                if ui.button("🔄 Reset").clicked() {
                    self.reset_console();
                }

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
            });
        });

        // 2. Bottom Status Bar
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

        // 3. Emulation Step & Framebuffer Upload
        if !self.paused {
            let keys = Self::poll_keys(ctx);
            self.console.set_keys(&keys);
            self.console.tick_frame();
        }

        let (width, height) = self.console.resolution();
        let fb = self.console.get_frame_buffer();

        // Convert 0x00RRGGBB u32 pixels to egui ColorImage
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

        // TextureOptions::NEAREST ensures razor-sharp retro pixels without blur
        let texture = self.texture.get_or_insert_with(|| {
            ctx.load_texture("emu_screen", color_image.clone(), egui::TextureOptions::NEAREST)
        });
        texture.set(color_image, egui::TextureOptions::NEAREST);

        // 4. Center Viewport (Auto-scales to fit window while preserving aspect ratio)
        egui::CentralPanel::default().show(ctx, |ui| {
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
    }
}

fn main() {
    // Write any panic to a log file since windows_subsystem hides console output
    std::panic::set_hook(Box::new(|info| {
        let _ = std::fs::write("rustbox_error.txt", format!("Crash:\n{}", info));
    }));

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 650.0])
            .with_title("RustBox Multi-Console Emulator"),
        ..Default::default()
    };

    if let Err(e) = eframe::run_native(
        "RustBox",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(RustBoxApp::new()))
        }),
    ) {
        let _ = std::fs::write("rustbox_error.txt", format!("Startup error:\n{:?}", e));
    }
}
