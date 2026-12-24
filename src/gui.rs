use crate::consoles::{chip8::Chip8, gameboy::GameBoy};
use crate::core::Console;
use crate::fullscreen::Fullscreen;
use crate::settings::Settings;
use eframe::egui;
use rfd::FileDialog;
use std::fs;
use std::time::{Duration, Instant};

#[derive(PartialEq, Clone, Copy)]
enum ConsoleType {
    Chip8,
    GameBoy,
}

pub struct RustBoxApp {
    selected_console: ConsoleType,
    console: Box<dyn Console>,
    texture: Option<egui::TextureHandle>,
    paused: bool,
    fullscreen: Fullscreen,
    rom_name: String,
    last_rom_data: Option<Vec<u8>>,
    settings: Settings,
    last_frame_time: Instant,
    next_frame_deadline: Instant,
    emu_accumulator: f64,
    fps: f32,
}

impl RustBoxApp {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            selected_console: ConsoleType::Chip8,
            console: Box::new(Chip8::new()),
            texture: None,
            paused: false,
            fullscreen: Fullscreen::new(),
            rom_name: "No ROM Loaded".to_string(),
            last_rom_data: None,
            settings: Settings::new(),
            last_frame_time: now,
            next_frame_deadline: now,
            emu_accumulator: 0.0,
            fps: 60.0,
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
        self.emu_accumulator = 0.0;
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
                self.emu_accumulator = 0.0;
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
        self.fullscreen.handle_hotkeys(ctx);

        // 1. Exact FPS Pacer
        if let Some(target_dt) = self.settings.fps_cap.frame_duration() {
            let now = Instant::now();
            if now < self.next_frame_deadline {
                let remaining = self.next_frame_deadline - now;
                if remaining > Duration::from_millis(2) {
                    std::thread::sleep(remaining - Duration::from_millis(2));
                }
                while Instant::now() < self.next_frame_deadline {
                    std::hint::spin_loop();
                }
            }
            let frame_start = Instant::now();
            self.next_frame_deadline = if frame_start - self.next_frame_deadline > target_dt {
                frame_start + target_dt
            } else {
                self.next_frame_deadline + target_dt
            };
        } else {
            self.next_frame_deadline = Instant::now();
        }

        // 2. Measure true elapsed frame time & smooth FPS readout
        let now = Instant::now();
        let dt = now.duration_since(self.last_frame_time).as_secs_f64();
        self.last_frame_time = now;

        if dt > 0.0 {
            let instant_fps = (1.0 / dt) as f32;
            self.fps = self.fps * 0.9 + instant_fps * 0.1;
        }

        // Only show Top & Bottom UI bars when NOT in Fullscreen Game mode
        if !self.fullscreen.active {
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
                        self.emu_accumulator = 0.0;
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
                        self.settings.render_menu(ui);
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

        // 3. Delta-locked emulation step
        if !self.paused {
            let keys = Self::poll_keys(ctx);
            self.console.set_keys(&keys);

            self.emu_accumulator += dt.min(0.25);
            const EMU_STEP: f64 = 1.0 / 60.0;

            while self.emu_accumulator >= EMU_STEP {
                self.console.tick_frame();
                self.emu_accumulator -= EMU_STEP;
            }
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

        // 4. Center Viewport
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

        // 5. Floating FPS HUD Pill & Controls Guide
        self.settings.render_fps_hud(ctx, self.fps);

        ctx.request_repaint();
    }
}
