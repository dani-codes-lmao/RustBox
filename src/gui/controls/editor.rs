use super::{
    BindingTarget, ControlConfig, CHIP8_KEYPAD_ORDER, CHIP8_KEY_NAMES, GB_ACTION_LABELS,
};
use eframe::egui;

pub fn render_controls_window(
    ctx: &egui::Context,
    show: &mut bool,
    config: &mut ControlConfig,
) {
    if !*show {
        config.listening_for = None;
        return;
    }

    capture_rebind_key(ctx, config);

    let mut open = *show;
    egui::Window::new("🎮 Controls & Keybindings")
        .open(&mut open)
        .resizable(false)
        .collapsible(false)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label("Click any key button to rebind. Saves to rustbox_controls.json.");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Reset Defaults").clicked() {
                        config.reset_defaults();
                    }
                });
            });

            if config.listening_for.is_some() {
                ui.colored_label(
                    egui::Color32::from_rgb(90, 210, 255),
                    "Listening for key press... (Press Esc to cancel)",
                );
            }

            ui.separator();

            ui.columns(2, |cols| {
                // Left column: GB / GBC / NES / Atari 2600
                cols[0].strong("GB / GBC / NES / Atari 2600");
                cols[0].add_space(4.0_f32);
                egui::Grid::new("gb_controls_grid")
                    .num_columns(2)
                    .spacing([12.0_f32, 6.0_f32])
                    .show(&mut cols[0], |ui| {
                        for (idx, label) in GB_ACTION_LABELS.iter().enumerate() {
                            ui.label(*label);
                            render_bind_button(
                                ui,
                                config,
                                BindingTarget::Gb(idx),
                                config.gb[idx].name(),
                                92.0_f32,
                            );
                            ui.end_row();
                        }
                    });

                cols[0].add_space(4.0_f32);
                cols[0].label(
                    egui::RichText::new(
                        "Atari 2600: D-Pad = Stick/Paddle | A = Fire | Select = Game Select | Start = Reset",
                    )
                    .weak()
                    .size(11.0_f32),
                );

                // Right column: CHIP-8 4x4 Keypad
                cols[1].strong("CHIP-8 Keypad");
                cols[1].add_space(4.0_f32);
                egui::Grid::new("chip8_controls_grid")
                    .num_columns(4)
                    .spacing([6.0_f32, 6.0_f32])
                    .show(&mut cols[1], |ui| {
                        for (cell_idx, &chip8_idx) in CHIP8_KEYPAD_ORDER.iter().enumerate() {
                            let label = format!(
                                "{}: {}",
                                CHIP8_KEY_NAMES[chip8_idx],
                                config.chip8[chip8_idx].name()
                            );
                            render_bind_button(
                                ui,
                                config,
                                BindingTarget::Chip8(chip8_idx),
                                &label,
                                68.0_f32,
                            );
                            if (cell_idx + 1) % 4 == 0 {
                                ui.end_row();
                            }
                        }
                    });
            });

            ui.separator();
            ui.strong("Emulator Shortcuts");
            ui.monospace("Pause / Resume -> P    |    Step Frame -> . (Period)");
            ui.monospace("4x Fast-Forward -> Hold ` or Shift    |    Fullscreen -> F11 / Alt+Enter");
        });

    if !open {
        config.listening_for = None;
    }
    *show = open;
}

fn render_bind_button(
    ui: &mut egui::Ui,
    config: &mut ControlConfig,
    target: BindingTarget,
    current_label: &str,
    min_width: f32,
) {
    let is_listening = config.listening_for == Some(target);
    let text = if is_listening {
        "Press the key..."
    } else {
        current_label
    };

    let btn = egui::Button::new(text)
        .min_size(egui::vec2(min_width, 22.0_f32))
        .selected(is_listening);

    if ui.add(btn).clicked() {
        config.listening_for = if is_listening { None } else { Some(target) };
    }
}

fn capture_rebind_key(ctx: &egui::Context, config: &mut ControlConfig) {
    let Some(target) = config.listening_for else {
        return;
    };

    let pressed_key = ctx.input(|i| {
        for event in &i.events {
            if let egui::Event::Key {
                key, pressed: true, ..
            } = event
            {
                return Some(*key);
            }
        }
        None
    });

    if let Some(key) = pressed_key {
        if key == egui::Key::Escape {
            config.listening_for = None;
            return;
        }

        match target {
            BindingTarget::Gb(idx) => config.gb[idx] = key,
            BindingTarget::Chip8(idx) => config.chip8[idx] = key,
        }
        config.listening_for = None;
        config.save();
    }
}
