use eframe::egui;
use std::process::Command;

pub fn render_restart_button(ctx: &egui::Context, ui: &mut egui::Ui) {
    if ui
        .button("🔁 Restart")
        .on_hover_text("Close and relaunch RustBox")
        .clicked()
    {
        restart_application(ctx);
    }
}

pub fn restart_application(ctx: &egui::Context) {
    if let Ok(exe_path) = std::env::current_exe() {
        let args: Vec<_> = std::env::args_os().skip(1).collect();
        if Command::new(exe_path).args(args).spawn().is_ok() {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            std::process::exit(0);
        }
    }
}
