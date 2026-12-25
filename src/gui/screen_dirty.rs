use eframe::egui;
use std::time::Duration;

pub struct ScreenRenderer {
    texture: Option<egui::TextureHandle>,
    image_scratch: egui::ColorImage,
    dirty: bool,
    last_generation: u64,
}

impl ScreenRenderer {
    pub fn new() -> Self {
        Self {
            texture: None,
            image_scratch: egui::ColorImage::new([64, 32], egui::Color32::BLACK),
            dirty: true,
            last_generation: 0,
        }
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn reset(&mut self) {
        self.texture = None;
        self.dirty = true;
        self.last_generation = 0;
    }

    pub fn texture(
        &mut self,
        ctx: &egui::Context,
        resolution: (usize, usize),
        pixels: &[u32],
        generation: u64,
    ) -> &egui::TextureHandle {
        if generation != self.last_generation {
            self.last_generation = generation;
            self.dirty = true;
        }

        if self.texture.is_none() {
            self.update_scratch(resolution, pixels);
            self.texture = Some(ctx.load_texture(
                "emu_screen",
                self.image_scratch.clone(),
                egui::TextureOptions::NEAREST,
            ));
            self.dirty = false;
        } else if self.dirty {
            self.update_scratch(resolution, pixels);
            if let Some(ref mut tex) = self.texture {
                tex.set(self.image_scratch.clone(), egui::TextureOptions::NEAREST);
            }
            self.dirty = false;
        }

        self.texture.as_ref().unwrap()
    }

    /// Schedules the next UI wakeup at a sane cadence instead of spinning the GPU infinitely.
    pub fn schedule_repaint(
        ctx: &egui::Context,
        actively_running: bool,
        target_step_secs: Option<f64>,
        monitor_enabled: bool,
    ) {
        if actively_running {
            // Display never needs UI repaints faster than ~120 Hz even when core runs uncapped
            let interval = target_step_secs
                .unwrap_or(1.0 / 120.0)
                .clamp(1.0 / 120.0, 1.0 / 10.0);
            ctx.request_repaint_after(Duration::from_secs_f64(interval));
        } else if monitor_enabled {
            ctx.request_repaint_after(Duration::from_millis(500));
        } else {
            ctx.request_repaint_after(Duration::from_millis(250));
        }
    }

    fn update_scratch(&mut self, resolution: (usize, usize), src: &[u32]) {
        let (width, height) = resolution;
        let expected_len = width * height;
        self.image_scratch.size = [width, height];

        if self.image_scratch.pixels.len() != expected_len {
            self.image_scratch
                .pixels
                .resize(expected_len, egui::Color32::BLACK);
        }

        let copy_len = expected_len.min(src.len());
        for (dst, &px) in self.image_scratch.pixels[..copy_len]
            .iter_mut()
            .zip(&src[..copy_len])
        {
            *dst = egui::Color32::from_rgb(
                ((px >> 16) & 0xFF) as u8,
                ((px >> 8) & 0xFF) as u8,
                (px & 0xFF) as u8,
            );
        }
    }
}
