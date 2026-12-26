use super::audiocontrols::AudioControls;
use super::controls::storage::key_to_str;
use super::controls::{render_controls_window, ControlConfig};
use super::fpscap::{render_fps_hud, FpsCap};
use super::resource_monitor::{MonitorMode, ResourceMonitor};
use super::restart::restart_application;
use crate::graphics_api::GraphicsApi;
use crate::settings_store::{settings_file_path, StoredSettings};
use eframe::egui;

#[derive(PartialEq, Clone, Copy)]
pub enum GbPalette {
    ClassicGreen,
    PocketGray,
    CrispBW,
    AmberCrt,
}

impl GbPalette {
    pub fn id(&self) -> &'static str {
        match self {
            GbPalette::ClassicGreen => "classic_green",
            GbPalette::PocketGray => "pocket_gray",
            GbPalette::CrispBW => "crisp_bw",
            GbPalette::AmberCrt => "amber_crt",
        }
    }

    pub fn from_id(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "pocket_gray" => GbPalette::PocketGray,
            "crisp_bw" => GbPalette::CrispBW,
            "amber_crt" => GbPalette::AmberCrt,
            _ => GbPalette::ClassicGreen,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            GbPalette::ClassicGreen => "Classic Green (DMG)",
            GbPalette::PocketGray => "Pocket Gray",
            GbPalette::CrispBW => "Crisp White & Black",
            GbPalette::AmberCrt => "Amber CRT",
        }
    }

    pub fn colors(&self) -> [u32; 4] {
        match self {
            GbPalette::ClassicGreen => [0x9BBC0F, 0x8BAC0F, 0x306230, 0x0F380F],
            GbPalette::PocketGray => [0xE8E8E8, 0xA0A0A0, 0x585858, 0x181818],
            GbPalette::CrispBW => [0xFFFFFF, 0xAAAAAA, 0x555555, 0x000000],
            GbPalette::AmberCrt => [0xFFB000, 0xCC8400, 0x7A4900, 0x261400],
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
pub enum Chip8Palette {
    ClassicBW,
    PhosphorGreen,
    AmberTerminal,
    CyberBlue,
}

impl Chip8Palette {
    pub fn id(&self) -> &'static str {
        match self {
            Chip8Palette::ClassicBW => "classic_bw",
            Chip8Palette::PhosphorGreen => "phosphor_green",
            Chip8Palette::AmberTerminal => "amber_terminal",
            Chip8Palette::CyberBlue => "cyber_blue",
        }
    }

    pub fn from_id(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "phosphor_green" => Chip8Palette::PhosphorGreen,
            "amber_terminal" => Chip8Palette::AmberTerminal,
            "cyber_blue" => Chip8Palette::CyberBlue,
            _ => Chip8Palette::ClassicBW,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Chip8Palette::ClassicBW => "Classic White & Black",
            Chip8Palette::PhosphorGreen => "Phosphor Green",
            Chip8Palette::AmberTerminal => "Amber Terminal",
            Chip8Palette::CyberBlue => "Cyber Blue",
        }
    }

    pub fn colors(&self) -> [u32; 4] {
        match self {
            Chip8Palette::ClassicBW => [0x000000, 0xFFFFFF, 0, 0],
            Chip8Palette::PhosphorGreen => [0x071A07, 0x33FF33, 0, 0],
            Chip8Palette::AmberTerminal => [0x1A0D00, 0xFFB000, 0, 0],
            Chip8Palette::CyberBlue => [0x061024, 0x38BDF8, 0, 0],
        }
    }
}

pub struct Settings {
    pub show_fps: bool,
    pub show_controls: bool,
    pub controls: ControlConfig,
    pub resource_monitor: ResourceMonitor,
    pub audio: AudioControls,
    pub fps_cap: FpsCap,
    pub graphics_api: GraphicsApi,
    pub gb_palette: GbPalette,
    pub chip8_palette: Chip8Palette,
}

pub struct SettingsChanges {
    pub palette_changed: bool,
    pub audio_changed: bool,
}

impl Settings {
    pub fn new() -> Self {
        let should_create = !settings_file_path().exists();
        let stored = StoredSettings::load();
        let mut resource_monitor = ResourceMonitor::new();
        resource_monitor.enabled = stored.monitor_enabled;
        resource_monitor.mode = MonitorMode::from_id(&stored.monitor_mode);

        let mut audio = AudioControls::new();
        audio.muted = stored.audio_muted;
        audio.volume = stored.audio_volume;

        let settings = Self {
            show_fps: stored.show_fps,
            show_controls: false,
            controls: ControlConfig::load(),
            resource_monitor,
            audio,
            fps_cap: FpsCap::from_id(&stored.fps_cap),
            graphics_api: GraphicsApi::from_id(&stored.graphics_api),
            gb_palette: GbPalette::from_id(&stored.gb_palette),
            chip8_palette: Chip8Palette::from_id(&stored.chip8_palette),
        };

        if should_create {
            settings.save_to_disk();
        }

        settings
    }

    pub fn save_to_disk(&self) {
        let mut stored = StoredSettings {
            graphics_api: self.graphics_api.id().to_string(),
            show_fps: self.show_fps,
            monitor_enabled: self.resource_monitor.enabled,
            monitor_mode: self.resource_monitor.mode.id().to_string(),
            audio_muted: self.audio.muted,
            audio_volume: self.audio.volume,
            fps_cap: self.fps_cap.id().to_string(),
            chip8_palette: self.chip8_palette.id().to_string(),
            gb_palette: self.gb_palette.id().to_string(),
            ..Default::default()
        };

        for i in 0..8 {
            stored.gb_keys[i] = key_to_str(self.controls.gb[i]).to_string();
        }
        for i in 0..16 {
            stored.chip8_keys[i] = key_to_str(self.controls.chip8[i]).to_string();
        }

        stored.save();
    }

    pub fn render_menu(&mut self, ui: &mut egui::Ui) -> SettingsChanges {
        let mut changes = SettingsChanges {
            palette_changed: false,
            audio_changed: false,
        };
        let mut persist_needed = false;

        ui.menu_button("⚙ Settings", |ui| {
            ui.set_min_width(225.0);
            if ui.checkbox(&mut self.show_fps, "Show Game FPS").changed() {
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

            ui.menu_button(
                format!("CHIP-8 Theme: {}", self.chip8_palette.label()),

                |ui| {
                    let palettes = [
                        Chip8Palette::ClassicBW,
                        Chip8Palette::PhosphorGreen,
                        Chip8Palette::AmberTerminal,
                        Chip8Palette::CyberBlue,
                    ];
                    for pal in palettes {
                        if ui
                            .selectable_label(self.chip8_palette == pal, pal.label())
                            .clicked()
                        {
                            if self.chip8_palette != pal {
                                self.chip8_palette = pal;
                                changes.palette_changed = true;
                                persist_needed = true;
                            }
                            ui.close_menu();
                        }
                    }
                },
            );

            ui.menu_button(format!("GB Palette: {}", self.gb_palette.label()), |ui| {
                let palettes = [
                    GbPalette::ClassicGreen,
                    GbPalette::PocketGray,
                    GbPalette::CrispBW,
                    GbPalette::AmberCrt,
                ];
                for pal in palettes {
                    if ui
                        .selectable_label(self.gb_palette == pal, pal.label())
                        .clicked()
                    {
                        if self.gb_palette != pal {
                            self.gb_palette = pal;
                            changes.palette_changed = true;
                            persist_needed = true;
                        }
                        ui.close_menu();
                    }
                }
            });
        });

        if persist_needed {
            self.save_to_disk();
        }

        changes
    }

    pub fn render_overlays(&mut self, ctx: &egui::Context, rom_loaded: bool, game_fps: f32) {
        render_fps_hud(ctx, self.show_fps, rom_loaded, game_fps);
        let was_enabled = self.resource_monitor.enabled;
        self.resource_monitor.render(ctx, self.show_fps);
        if was_enabled != self.resource_monitor.enabled {
            self.save_to_disk();
        }
        render_controls_window(ctx, &mut self.show_controls, &mut self.controls);
    }
}
