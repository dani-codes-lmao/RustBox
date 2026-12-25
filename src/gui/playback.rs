use eframe::egui;

const FAST_FORWARD_MULTIPLIER: u32 = 4;

pub struct PlaybackControl {
    pub paused: bool,
    pub step_requested: bool,
    pub fast_forward: bool,
}

impl PlaybackControl {
    pub fn new() -> Self {
        Self {
            paused: false,
            step_requested: false,
            fast_forward: false,
        }
    }

    pub fn reset(&mut self) {
        self.paused = false;
        self.step_requested = false;
        self.fast_forward = false;
    }

    /// Polls playback hotkeys (`P` pause, `.` step frame, `` ` `` or `Shift` hold fast-forward).
    /// Returns `true` if pause state just toggled so the caller can reset timing & clear audio.
    pub fn handle_hotkeys(&mut self, ctx: &egui::Context, rom_loaded: bool) -> bool {
        self.step_requested = false;

        if !rom_loaded || ctx.wants_keyboard_input() {
            self.fast_forward = false;
            return false;
        }

        let mut toggled_pause = false;

        ctx.input(|i| {
            if i.key_pressed(egui::Key::P) {
                self.paused = !self.paused;
                toggled_pause = true;
            }

            if i.key_pressed(egui::Key::Period) {
                if !self.paused {
                    self.paused = true;
                    toggled_pause = true;
                }
                self.step_requested = true;
            }

            let ff_held = i.key_down(egui::Key::Backtick) || i.modifiers.shift;
            self.fast_forward = !self.paused && ff_held;
        });

        toggled_pause
    }

    pub fn speed_multiplier(&self) -> u32 {
        if self.fast_forward {
            FAST_FORWARD_MULTIPLIER
        } else {
            1
        }
    }

    /// Renders Pause/Resume, Step Frame, and Fast-Forward buttons in the top bar.
    /// Returns `true` if pause was toggled via button click.
    pub fn render_controls(&mut self, ui: &mut egui::Ui, rom_loaded: bool) -> bool {
        let mut toggled_pause = false;

        let pause_label = if self.paused { "▶ Resume" } else { "⏸ Pause" };
        if ui
            .add_enabled(rom_loaded, egui::Button::new(pause_label))
            .on_hover_text("Pause or resume emulation (P)")
            .clicked()
        {
            self.paused = !self.paused;
            toggled_pause = true;
        }

        if ui
            .add_enabled(rom_loaded, egui::Button::new("⏭ Step"))
            .on_hover_text("Advance one frame (.) — auto-pauses if running")
            .clicked()
        {
            if !self.paused {
                self.paused = true;
                toggled_pause = true;
            }
            self.step_requested = true;
        }

        let ff_button = egui::Button::new(format!("⏩ {}x", FAST_FORWARD_MULTIPLIER))
            .selected(self.fast_forward);
        let ff_resp = ui
            .add_enabled(rom_loaded && !self.paused, ff_button)
            .on_hover_text("Hold ` (Backtick) or Shift (or hold button) for 4x speed");
        if ff_resp.is_pointer_button_down_on() {
            self.fast_forward = true;
        }

        toggled_pause
    }

    /// Renders a compact playback status badge in the bottom status bar.
    pub fn render_status_badge(&self, ui: &mut egui::Ui, rom_loaded: bool) {
        if !rom_loaded {
            return;
        }

        if self.paused {
            ui.separator();
            ui.colored_label(egui::Color32::from_rgb(240, 185, 70), "⏸ PAUSED");
        } else if self.fast_forward {
            ui.separator();
            ui.colored_label(
                egui::Color32::from_rgb(90, 210, 255),
                format!("⏩ {}x SPEED", FAST_FORWARD_MULTIPLIER),
            );
        }
    }
}
