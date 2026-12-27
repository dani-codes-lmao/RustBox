use eframe::egui;

pub struct DeltaLockSetting {
    pub enabled: bool,
    confirm_open: bool,
}

impl DeltaLockSetting {
    pub fn new(enabled: bool) -> Self {
        Self {
            enabled,
            confirm_open: false,
        }
    }

    pub fn render_checkbox(&mut self, ui: &mut egui::Ui) -> bool {
        let mut checked = self.enabled;
        let resp = ui
            .checkbox(&mut checked, "Delta-Lock (60 Hz)")
            .on_hover_text("Locks console speed to 60 Hz even when Game FPS is higher");

        if resp.changed() {
            if checked {
                self.enabled = true;
                self.confirm_open = false;
                return true;
            } else {
                self.confirm_open = true;
            }
        }
        false
    }

    pub fn render_warning_modal(&mut self, ctx: &egui::Context) -> bool {
        if !self.confirm_open {
            return false;
        }

        let mut confirmed_disable = false;
        let mut close_dialog = false;

        let dim_layer = egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new("delta_lock_warning_backdrop"),
        );
        ctx.layer_painter(dim_layer).rect_filled(
            ctx.screen_rect(),
            0.0_f32,
            egui::Color32::from_rgba_unmultiplied(0, 0, 0, 170),
        );

        let frame = egui::Frame::none()
            .fill(egui::Color32::from_rgb(24, 27, 36))
            .rounding(egui::Rounding::same(12.0_f32))
            .stroke(egui::Stroke::new(
                1.5_f32,
                egui::Color32::from_rgb(235, 175, 65),
            ))
            .inner_margin(egui::Margin::symmetric(22.0_f32, 18.0_f32));

        egui::Area::new(egui::Id::new("delta_lock_warning_modal"))
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .order(egui::Order::Tooltip)
            .show(ctx, |ui| {
                frame.show(ui, |ui| {
                    ui.set_width(380.0_f32);

                    ui.horizontal(|ui| {
                        ui.label(
                            egui::RichText::new("⚠ Warning")
                                .size(17.0_f32)
                                .strong()
                                .color(egui::Color32::from_rgb(245, 190, 75)),
                        );
                        ui.with_layout(
                            egui::Layout::right_to_left(egui::Align::Center),

                            |ui| {
                                if ui.button("X").clicked() {
                                    close_dialog = true;
                                }
                            },
                        );
                    });

                    ui.add_space(10.0_f32);
                    ui.label(
                        egui::RichText::new(
                            "Warning: this option speeds up your game if your fps lock is set to higher than 60fps. Are you sure?",
                        )
                        .size(14.0_f32)
                        .color(egui::Color32::from_rgb(225, 230, 240)),
                    );

                    ui.add_space(18.0_f32);
                    ui.horizontal(|ui| {
                        if ui
                            .add_sized([90.0_f32, 30.0_f32], egui::Button::new("Yes"))
                            .clicked()
                        {
                            self.enabled = false;
                            confirmed_disable = true;
                            close_dialog = true;
                        }
                        ui.add_space(10.0_f32);
                        if ui
                            .add_sized([90.0_f32, 30.0_f32], egui::Button::new("No"))
                            .clicked()
                        {
                            close_dialog = true;
                        }
                    });
                });
            });

        if close_dialog {
            self.confirm_open = false;
        }

        confirmed_disable
    }
}
