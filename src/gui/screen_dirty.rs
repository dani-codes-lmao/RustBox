use eframe::egui;
use std::time::Duration;

pub struct ScreenRenderer {
    texture: Option<egui::TextureHandle>,
    cached_size: [usize; 2],
    dirty: bool,
    last_generation: u64,
}

impl ScreenRenderer {
    pub fn new() -> Self {
        Self {
            texture: None,
            cached_size:,
            dirty: true,
            last_generation: 0,
        }
    }

    pub fn mark_dirty(&mut self) {
        self.dirty = true;
    }

    pub fn reset(&mut self) {
        self.texture = None;
        self.cached_size =;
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
        let size = [resolution.0, resolution.1];
        if generation != self.last_generation || size != self.cached_size {
            self.last_generation = generation;
            self.cached_size = size;
            self.dirty = true;
        }

        if self.texture.is_none() {
            let image = Self::build_color_image(size, pixels);
            self.texture = Some(ctx.load_texture(
                "emu_screen",
                image,
                egui::TextureOptions::NEAREST,
            ));
            self.dirty = false;
        } else if self.dirty {
            let image = Self::build_color_image(size, pixels);
            if let Some(ref mut tex) = self.texture {
                tex.set(image, egui::TextureOptions::NEAREST);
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

    #[inline]
    fn build_color_image(size: [usize; 2], src: &[u32]) -> egui::ColorImage {
        let expected_len = size[0].saturating_mul(size[1]);
        let copy_len = expected_len.min(src.len());

        let mut pixels = Vec::with_capacity(expected_len);
        pixels.extend(src[..copy_len].iter().map(|&px| {
            egui::Color32::from_rgba_premultiplied(
                ((px >> 16) & 0xFF) as u8,
                ((px >> 8) & 0xFF) as u8,
                (px & 0xFF) as u8,
                0xFF,
            )
        }));

        if copy_len < expected_len {
            pixels.resize(expected_len, egui::Color32::BLACK);
        }

        egui::ColorImage { size, pixels }
    }
}
