use eframe::egui;

pub struct WindowedFullscreen {
    applied: bool,
}

impl WindowedFullscreen {
    pub fn new() -> Self {
        Self { applied: false }
    }

    pub fn ensure_applied(&mut self, ctx: &egui::Context) -> bool {
        if !self.applied {
            ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
            self.applied = true;
            ctx.request_repaint();
            return false;
        }
        true
    }
}
