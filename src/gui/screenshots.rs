use crate::save_files::sanitize_rom_stem;
use eframe::egui;
use std::fs::{self, File};
use std::io::BufWriter;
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
    ) -> bool {
        if !self.capture_requested {
            return false;
        }
        self.capture_requested = false;

        if !rom_loaded {
            return false;
        }

        let (width, height) = resolution;
        if width == 0 || height == 0 || pixels.len() < width * height {
            return false;
        }

        Self::ensure_dir();
        let stem = sanitize_rom_stem(rom_name);
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let filename = format!("{}_{}.png", stem, stamp);
        let full_path = Self::screenshots_dir().join(&filename);

        if write_png_rgb(&full_path, width, height, &pixels[..width * height]).is_ok() {
            self.status_toast = Some((format!("Saved {}", filename), Instant::now()));
            return true;
        }
        false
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

fn write_png_rgb(
    path: &std::path::Path,
    width: usize,
    height: usize,
    pixels: &[u32],
) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::create(path)?;
    let writer = BufWriter::new(file);

    let mut encoder = png::Encoder::new(writer, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);

    let mut png_writer = encoder.write_header()?;
    let mut rgb_bytes = Vec::with_capacity(width * height * 3);
    for &argb in pixels {
        rgb_bytes.push(((argb >> 16) & 0xFF) as u8);
        rgb_bytes.push(((argb >> 8) & 0xFF) as u8);
        rgb_bytes.push((argb & 0xFF) as u8);
    }

    png_writer.write_image_data(&rgb_bytes)?;
    Ok(())
}
