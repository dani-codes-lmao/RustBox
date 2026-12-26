use crate::audio::AudioOut;
use eframe::egui::{self, Color32, Pos2, Rect, Sense, Stroke, Vec2};

pub struct AudioControls {
    pub muted: bool,
    pub volume: f32,
}

impl AudioControls {
    pub fn new() -> Self {
        Self {
            muted: false,
            volume: 0.75,
        }
    }

    pub fn apply(&self, audio: &AudioOut) {
        audio.set_volume(self.volume);
        audio.set_muted(self.muted);
    }

    pub fn render_menu_items(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;

            // Clickable speaker mute toggle button (like Windows 11 flyout)
            let icon = if self.muted || self.volume <= 0.001 {
                "🔇"
            } else if self.volume < 0.5 {
                "🔉"
            } else {
                "🔊"
            };

            let icon_btn = egui::Button::new(egui::RichText::new(icon).size(15.0))
                .frame(false)
                .min_size(Vec2::new(22.0, 22.0));

            if ui
                .add(icon_btn)
                .on_hover_text(if self.muted { "Unmute" } else { "Mute" })
                .clicked()
            {
                self.muted = !self.muted;
                changed = true;
            }

            // Custom Windows-style pill track & circular thumb dragger
            let slider_w = 135.0;
            let slider_h = 22.0;
            let (rect, response) =
                ui.allocate_exact_size(Vec2::new(slider_w, slider_h), Sense::click_and_drag());

            let pad = 8.0;
            let track_left = rect.left() + pad;
            let track_right = rect.right() - pad;
            let track_w = (track_right - track_left).max(1.0);
            let center_y = rect.center().y;

            // Drag or click anywhere on the track to set volume
            if response.clicked() || response.dragged() {
                if let Some(pos) = response.interact_pointer_pos() {
                    let t = ((pos.x - track_left) / track_w).clamp(0.0, 1.0);
                    self.volume = (t * 100.0).round() / 100.0;
                    if self.volume > 0.0 && self.muted {
                        self.muted = false;
                    }
                    changed = true;
                }
            }

            // Optional scroll-wheel fine adjustment when hovering the slider
            if response.hovered() {
                let scroll = ui.input(|i| i.smooth_scroll_delta.y);
                if scroll.abs() > 0.1 {
                    let step = if scroll > 0.0 { 0.02 } else { -0.02 };
                    self.volume = (self.volume + step).clamp(0.0, 1.0);
                    if self.volume > 0.0 && self.muted {
                        self.muted = false;
                    }
                    changed = true;
                }
            }

            if ui.is_rect_visible(rect) {
                let painter = ui.painter();
                let active_t = if self.muted { 0.0 } else { self.volume };
                let thumb_x = track_left + track_w * active_t;

                let accent = if self.muted {
                    Color32::from_rgb(130, 130, 130)
                } else {
                    Color32::from_rgb(76, 194, 255) // Windows 11 cyan accent (#4CC2FF)
                };
                let track_bg = Color32::from_rgb(135, 135, 135);
                let thumb_ring = Color32::from_rgb(48, 48, 48);

                // Unfilled right track
                let full_track = Rect::from_min_max(
                    Pos2::new(track_left, center_y - 2.0),
                    Pos2::new(track_right, center_y + 2.0),
                );
                painter.rect_filled(full_track, 2.0, track_bg);

                // Filled left track
                if thumb_x > track_left {
                    let active_track = Rect::from_min_max(
                        Pos2::new(track_left, center_y - 2.0),
                        Pos2::new(thumb_x, center_y + 2.0),
                    );
                    painter.rect_filled(active_track, 2.0, accent);
                }

                // Outer dark ring + inner cyan circle (expands slightly on hover/drag)
                let outer_r = if response.dragged() {
                    8.5
                } else if response.hovered() {
                    9.5
                } else {
                    8.5
                };
                let inner_r = if response.dragged() {
                    4.0
                } else if response.hovered() {
                    5.5
                } else {
                    4.5
                };

                let thumb_center = Pos2::new(thumb_x, center_y);
                painter.circle_filled(thumb_center, outer_r, thumb_ring);
                painter.circle_stroke(
                    thumb_center,
                    outer_r,
                    Stroke::new(1.0_f32, Color32::from_rgb(72, 72, 72)),
                );
                painter.circle_filled(thumb_center, inner_r, accent);
            }

            // Percentage readout on the right
            let pct_text = if self.muted {
                "0%".to_string()
            } else {
                format!("{}%", (self.volume * 100.0).round() as i32)
            };
            ui.add_sized(
                Vec2::new(34.0, slider_h),
                egui::Label::new(egui::RichText::new(pct_text).monospace().size(12.0)),
            );
        });

        changed
    }
}
