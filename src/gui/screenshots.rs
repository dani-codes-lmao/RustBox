use crate::save_files::sanitize_rom_stem;
use eframe::egui;
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub struct ScreenshotControl {
    pub capture_requested: bool,
    status_toast: Option<(String, Instant)>,
}

impl ScreenshotControl {
    pub fn new() -> Self {
        Self::ensure_dir();
        Self {
            capture_requested: false,
            status_toast: None,
        }
    }

    pub fn ensure_dir() {
        let _ = fs::create_dir_all(Self::screenshots_dir());
    }

    fn screenshots_dir() -> PathBuf {
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(dir) = exe_path.parent() {
                return dir.join("screenshots");
            }
        }
        PathBuf::from("screenshots")
    }

    pub fn handle_hotkeys(&mut self, ctx: &egui::Context, rom_loaded: bool) {
        self.capture_requested = false;

        if !rom_loaded || ctx.wants_keyboard_input() {
            return;
        }

        ctx.input(|i| {
            if i.focused && i.key_pressed(egui::Key::F12) {
                self.capture_requested = true;
            }
        });
    }

    pub fn render_button(&mut self, ui: &mut egui::Ui, rom_loaded: bool) {
        if ui
            .add_enabled(rom_loaded, egui::Button::new("📷"))
            .on_hover_text("Take Screenshot (F12)")
            .clicked()
        {
            self.capture_requested = true;
        }
    }

    pub fn capture_if_requested(
        &mut self,
        rom_loaded: bool,
        rom_name: &str,
        resolution: (usize, usize),
        pixels: &[u32],
    ) {
        if !self.capture_requested {
            return;
        }
        self.capture_requested = false;

        if !rom_loaded {
            return;
        }

        let (width, height) = resolution;
        if width == 0 || height == 0 || pixels.len() < width * height {
            return;
        }

        Self::ensure_dir();
        let stem = sanitize_rom_stem(rom_name);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let filename = format!("{}_{}.bmp", stem, stamp);
        let full_path = Self::screenshots_dir().join(&filename);

        let bmp = encode_bmp_24(width, height, &pixels[..width * height]);
        if fs::write(&full_path, bmp).is_ok() {
            self.status_toast = Some((format!("Saved {}", filename), Instant::now()));
        }
    }

    pub fn render_status_badge(&mut self, ui: &mut egui::Ui) {
        if let Some((ref msg, at)) = self.status_toast {
            if at.elapsed() < Duration::from_secs(3) {
                ui.separator();
                ui.colored_label(egui::Color32::from_rgb(120, 235, 160), msg);
            } else {
                self.status_toast = None;
            }
        }
    }
}

fn encode_bmp_24(width: usize, height: usize, pixels: &[u32]) -> Vec<u8> {
    let row_bytes = width * 3;
    let row_stride = (row_bytes + 3) & !3;
    let pixel_array_size = row_stride * height;
    let file_size = 54 + pixel_array_size;

    let mut out = Vec::with_capacity(file_size);

    out.extend_from_slice(b"BM");
    out.extend_from_slice(&(file_size as u32).to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&54u32.to_le_bytes());

    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(width as i32).to_le_bytes());
    out.extend_from_slice(&(height as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&(pixel_array_size as u32).to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&2835i32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());
    out.extend_from_slice(&0u32.to_le_bytes());

    let padding = row_stride - row_bytes;
    for y in (0..height).rev() {
        let row_start = y * width;
        for x in 0..width {
            let rgb = pixels[row_start + x];
            let r = ((rgb >> 16) & 0xFF) as u8;
            let g = ((rgb >> 8) & 0xFF) as u8;
            let b = (rgb & 0xFF) as u8;
            out.push(b);
            out.push(g);
            out.push(r);
        }
        for _ in 0..padding {
            out.push(0);
        }
    }

    out
}
