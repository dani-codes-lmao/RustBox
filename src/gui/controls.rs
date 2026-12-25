use eframe::egui;

pub fn poll_keys(ctx: &egui::Context) -> [bool; 16] {
    ctx.input(|i| {
        [
            i.key_down(egui::Key::X),
            i.key_down(egui::Key::Num1),
            i.key_down(egui::Key::Num2),
            i.key_down(egui::Key::Num3),
            i.key_down(egui::Key::Q),
            i.key_down(egui::Key::W),
            i.key_down(egui::Key::E),
            i.key_down(egui::Key::A),
            i.key_down(egui::Key::S),
            i.key_down(egui::Key::D),
            i.key_down(egui::Key::Z),
            i.key_down(egui::Key::C),
            i.key_down(egui::Key::Num4),
            i.key_down(egui::Key::R),
            i.key_down(egui::Key::F),
            i.key_down(egui::Key::V),
        ]
    })
}

pub fn render_controls_window(ctx: &egui::Context, show: &mut bool) {
    if !*show {
        return;
    }

    egui::Window::new("🎮 Controls Guide")
        .open(show)
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.label("Game Boy / Game Boy Color  ->  PC Keyboard");
            ui.monospace("D-Pad       ->  W A S D");
            ui.monospace("A / B       ->  X / Z");
            ui.monospace("Start / Sel ->  R / F");
            ui.separator();
            ui.label("CHIP-8 Keypad  ->  PC Keyboard");
            ui.monospace("1 2 3 C     ->  1 2 3 4");
            ui.monospace("4 5 6 D     ->  Q W E R");
            ui.monospace("7 8 9 E     ->  A S D F");
            ui.monospace("A 0 B F     ->  Z X C V");
            ui.separator();
            ui.label("Emulator Shortcuts");
            ui.monospace("Pause/Play  ->  P");
            ui.monospace("Step Frame  ->  . (Period)");
            ui.monospace("4x Speed    ->  Hold ` or Shift");
            ui.monospace("Fullscreen  ->  F11 / Alt+Enter");
        });
}
