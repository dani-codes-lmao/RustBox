use eframe::egui;

pub struct Fullscreen {
    pub active: bool,
}

impl Fullscreen {
    pub fn new() -> Self {
        Self { active: false }
    }

    pub fn set(&mut self, ctx: &egui::Context, enabled: bool) {
        self.active = enabled;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(enabled));
    }

    /// Handles F11 toggle and Esc to exit fullscreen
    pub fn handle_hotkeys(&mut self, ctx: &egui::Context) {
        let (f11, esc) = ctx.input(|i| {
            (
                i.key_pressed(egui::Key::F11),
                i.key_pressed(egui::Key::Escape),
            )
        });

        if f11 {
            let next = !self.active;
            self.set(ctx, next);
        } else if self.active && esc {
            self.set(ctx, false);
        }
    }

    /// Renders the Fullscreen Game button in the top bar
    pub fn render_button(&mut self, ctx: &egui::Context, ui: &mut egui::Ui) {
        if ui
            .button("⛶ Fullscreen Game")
            .on_hover_text("Toggle Fullscreen (F11 / Esc to exit)")
            .clicked()
        {
            self.set(ctx, true);
        }
    }

    /// Returns a pure-black borderless frame when fullscreen, or the default theme frame otherwise
    pub fn panel_frame(&self, ctx: &egui::Context) -> egui::Frame {
        if self.active {
            egui::Frame::none().fill(egui::Color32::BLACK)
        } else {
            egui::Frame::central_panel(&ctx.style())
        }
    }
}
