mod gpu_stats;
mod sampler;
mod views;

use eframe::egui;
use sampler::ResourceSampler;
use views::{render_builtin_hud, render_window};

#[derive(PartialEq, Clone, Copy)]
pub enum MonitorMode {
    Window,
    BuiltIn,
}

impl MonitorMode {
    pub fn id(&self) -> &'static str {
        match self {
            MonitorMode::Window => "window",
            MonitorMode::BuiltIn => "builtin",
        }
    }

    pub fn from_id(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "window" => MonitorMode::Window,
            _ => MonitorMode::BuiltIn,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            MonitorMode::Window => "Window",
            MonitorMode::BuiltIn => "Built-in",
        }
    }
}

pub struct ResourceMonitor {
    pub enabled: bool,
    pub mode: MonitorMode,
    sampler: ResourceSampler,
}

impl ResourceMonitor {
    pub fn new() -> Self {
        Self {
            enabled: false,
            mode: MonitorMode::BuiltIn,
            sampler: ResourceSampler::new(),
        }
    }

    pub fn render_menu_controls(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        if ui.checkbox(&mut self.enabled, "Resource Monitor").changed() {
            changed = true;
        }
        ui.add_enabled_ui(self.enabled, |ui| {
            ui.horizontal(|ui| {
                ui.add_space(16.0);
                ui.label(egui::RichText::new("Style:").weak().size(12.0));
                if ui
                    .selectable_label(
                        self.mode == MonitorMode::BuiltIn,
                        MonitorMode::BuiltIn.label(),
                    )
                    .clicked()
                    && self.mode != MonitorMode::BuiltIn
                {
                    self.mode = MonitorMode::BuiltIn;
                    changed = true;
                }
                if ui
                    .selectable_label(
                        self.mode == MonitorMode::Window,
                        MonitorMode::Window.label(),
                    )
                    .clicked()
                    && self.mode != MonitorMode::Window
                {
                    self.mode = MonitorMode::Window;
                    changed = true;
                }
            });
        });
        changed
    }

    pub fn render(&mut self, ctx: &egui::Context, fps_hud_visible: bool) {
        if !self.enabled {
            return;
        }

        self.sampler.update_if_due();

        match self.mode {
            MonitorMode::Window => {
                render_window(ctx, &mut self.enabled, &self.sampler.snapshot);
            }
            MonitorMode::BuiltIn => {
                render_builtin_hud(ctx, fps_hud_visible, &self.sampler.snapshot);
            }
        }
    }
}
