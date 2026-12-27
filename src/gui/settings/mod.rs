mod delta_lock;
pub mod palettes;
mod persistence;

use crate::graphics_api::GraphicsApi;
use crate::gui::audiocontrols::AudioControls;
use crate::gui::controls::{render_controls_window, ControlConfig};
use crate::gui::display_filter::DisplayOptions;
use crate::gui::fpscap::{render_fps_hud, FpsCap};
use crate::gui::resource_monitor::ResourceMonitor;
use crate::gui::restart::restart_application;
use crate::gui::vsync::VsyncSetting;
use delta_lock::DeltaLockSetting;
use eframe::egui;
use palettes::{Chip8Palette, GbPalette};
use persistence::{load_settings, save_settings};

pub struct Settings {
    pub show_fps: bool,
    pub show_controls: bool,
    pub controls: ControlConfig,
    pub resource_monitor: ResourceMonitor,
    pub audio: AudioControls,
    pub fps_cap: FpsCap,
    pub vsync: VsyncSetting,
    pub delta_lock: DeltaLockSetting,
    pub display: DisplayOptions,
    pub graphics_api: GraphicsApi,
    pub gb_palette: GbPalette,
    pub chip8_palette: Chip8Palette,
}

pub struct SettingsChanges {
    pub palette_changed: bool,
    pub audio_changed: bool,
    pub replay_loading_slowmo: bool,
}

impl Settings {
    pub fn new() -> Self {
        load_settings()
    }

    pub fn save_to_disk(&self) {
        save_settings(self);
    }

    pub fn render_menu(&mut self, ui: &mut egui::Ui) -> SettingsChanges {
        let mut changes = SettingsChanges {
            palette_changed: false,
            audio_changed: false,
            replay_loading_slowmo: false,
        };
        let mut persist_needed = false;

        ui.menu_button("⚙ Settings", |ui| {
            ui.set_min_width(225.0_f32);
            if ui.checkbox(&mut self.show_fps, "Show Game FPS").changed() {
                persist_needed = true;
            }
            self.vsync.render_checkbox(ui);
            if self.delta_lock.render_checkbox(ui) {
                persist_needed = true;
            }
            if self.display.render_menu_items(ui) {
                persist_needed = true;
            }
            if self.resource_monitor.render_menu_controls(ui) {
                persist_needed = true;
            }
            ui.checkbox(&mut self.show_controls, "Controls & Keybindings");
            ui.separator();

            if self.audio.render_menu_items(ui) {
                changes.audio_changed = true;
                persist_needed = true;
            }

            ui.separator();

            if self.fps_cap.render_submenu(ui) {
                persist_needed = true;
            }

            ui.menu_button(
                format!("Graphics API: {}", self.graphics_api.short_label()),

                |ui| {
                    for api in GraphicsApi::ALL {
                        let selected = self.graphics_api == api;
                        if ui.selectable_label(selected, api.label()).clicked() && !selected {
                            self.graphics_api = api;
                            self.save_to_disk();
                            ui.close_menu();
                            restart_application(ui.ctx());
                        }
                    }
                    ui.separator();
                    ui.label(
                        egui::RichText::new("Switching restarts RustBox automatically.")
                            .small()
                            .weak(),
                    );
                },
            );

            if self.chip8_palette.render_submenu(ui) {
                changes.palette_changed = true;
                persist_needed = true;
            }

            if self.gb_palette.render_submenu(ui) {
                changes.palette_changed = true;
                persist_needed = true;
            }

            ui.separator();
            if ui
                .button("🎬 Replay Loading Screen (Slow-Mo)")
                .clicked()
            {
                changes.replay_loading_slowmo = true;
                ui.close_menu();
            }
        });

        if persist_needed {
            self.save_to_disk();
        }

        changes
    }

    pub fn render_overlays(
        &mut self,
        ctx: &egui::Context,
        rom_loaded: bool,
        loop_fps: f32,
        game_fps: f32,
    ) {
        render_fps_hud(ctx, self.show_fps, rom_loaded, loop_fps, game_fps);
        let was_enabled = self.resource_monitor.enabled;
        self.resource_monitor.render(ctx, self.show_fps);
        if was_enabled != self.resource_monitor.enabled {
            self.save_to_disk();
        }
        render_controls_window(ctx, &mut self.show_controls, &mut self.controls);
        if self.delta_lock.render_warning_modal(ctx) {
            self.save_to_disk();
        }
    }
}
