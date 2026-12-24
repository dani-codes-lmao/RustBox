use crate::core::Console;
use eframe::egui;
use std::time::Duration;

pub struct ScreenRenderer {
    texture: Option<egui::TextureHandle>,
    dirty: bool,
}

impl ScreenRenderer {
    pub fn new() -> Self {
        Self {
            texture: None,
            dirty: true,
        }
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn reset(&mut self) {
        self.texture = None;
        self.dirty = true;
    }

    pub fn texture(&mut self, ctx: &egui::Context, console: &dyn Console) -> &egui::TextureHandle {
        if self.texture.is_none() {
            let img = Self::build_image(console);
            self.texture = Some(ctx.load_texture("emu_screen", img, egui::TextureOptions::NEAREST));
            self.dirty = false;
        } else if self.dirty {
            let img = Self::build_image(console);
            if let Some(ref mut tex) = self.texture {
                tex.set(img, egui::TextureOptions::NEAREST);
            }
            self.dirty = false;
        }
        self.texture.as_ref().unwrap()
    }

    pub fn schedule_repaint(ctx: &egui::Context, actively_running: bool, monitor_enabled: bool) {
        if actively_running {
            ctx.request_repaint();
        } else if monitor_enabled {
            ctx.request_repaint_after(Duration::from_millis(500));
        } else {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn build_image(console: &dyn Console) -> egui::ColorImage {
        let (width, height) = console.resolution();
        let pixels: Vec<egui::Color32> = console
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

        egui::ColorImage {
            size: [width, height],
            pixels,
        }
    }
}
