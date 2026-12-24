#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod consoles;
mod core;
mod fullscreen;
mod gui;
mod settings;

use eframe::egui;
use gui::RustBoxApp;

fn main() {
    std::panic::set_hook(Box::new(|info| {
        let _ = std::fs::write("rustbox_error.txt", format!("Crash:\n{}", info));
    }));

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 650.0])
            .with_title("RustBox Multi-Console Emulator"),
        vsync: false,
        ..Default::default()
    };

    if let Err(e) = eframe::run_native(
        "RustBox",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(RustBoxApp::new()))
        }),
    ) {
        let _ = std::fs::write("rustbox_error.txt", format!("Startup error:\n{:?}", e));
    }
}
