use super::audiocontrols::AudioControls;
use super::controls::{render_controls_window, ControlConfig};
use super::fpscap::{render_fps_hud, FpsCap};
use super::resource_monitor::ResourceMonitor;
use super::restart::restart_application;
use crate::graphics_api::GraphicsApi;
use eframe::egui;

#[derive(PartialEq, Clone, Copy)]
pub enum GbPalette {
    ClassicGreen,
    PocketGray,
    CrispBW,
    AmberCrt,
}

impl GbPalette {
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
        Self {
            show_fps: false,
            show_controls: false,
            controls: ControlConfig::load(),
            resource_monitor: ResourceMonitor::new(),
            audio: AudioControls::new(),
            fps_cap: FpsCap::Fps60,
            graphics_api: GraphicsApi::load(),
            gb_palette: GbPalette::ClassicGreen,
            chip8_palette: Chip8Palette::ClassicBW,
        }
    }

    pub fn render_menu(&mut self, ui: &mut egui::Ui) -> SettingsChanges {
        let mut changes = SettingsChanges {
            palette_changed: false,
            audio_changed: false,
        };

        ui.menu_button("⚙ Settings", |ui| {
            ui.set_min_width(225.0);
            ui.checkbox(&mut self.show_fps, "Show Game FPS");
            self.resource_monitor.render_menu_controls(ui);
            ui.checkbox(&mut self.show_controls, "Controls & Keybindings");
            ui.separator();

            if self.audio.render_menu_items(ui) {
                changes.audio_changed = true;
            }

            ui.separator();

            self.fps_cap.render_submenu(ui);

            ui.menu_button(
                format!("Graphics API: {}", self.graphics_api.short_label()),

                |ui| {
                    for api in GraphicsApi::ALL {
                        let selected = self.graphics_api == api;
                        if ui.selectable_label(selected, api.label()).clicked() && !selected {
                            self.graphics_api = api;
                            api.save();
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
                            self.chip8_palette = pal;
                            changes.palette_changed = true;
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
                        self.gb_palette = pal;
                        changes.palette_changed = true;
                        ui.close_menu();
                    }
                }
            });
        });

        changes
    }

    pub fn render_overlays(&mut self, ctx: &egui::Context, rom_loaded: bool, game_fps: f32) {
        render_fps_hud(ctx, self.show_fps, rom_loaded, game_fps);
        self.resource_monitor.render(ctx, self.show_fps);
        render_controls_window(ctx, &mut self.show_controls, &mut self.controls);
    }
}
