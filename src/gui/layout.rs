use super::file_explorer::RomExplorer;
use super::fullscreen::Fullscreen;
use super::playback::PlaybackControl;
use super::restart::render_restart_button;
use super::settings::{Settings, SettingsChanges};
use super::ConsoleType;
use crate::consoles::roms::load::{load_builtin, open_external_rom, LoadedRom};
use eframe::egui;

pub struct TopBarActions {
    pub loaded_rom: Option<LoadedRom>,
    pub toggle_pause: bool,
    pub reset: bool,
    pub switch_console: Option<ConsoleType>,
    pub settings_changes: SettingsChanges,
}

pub fn render_top_bar(
    ctx: &egui::Context,
    rom_loaded: bool,
    playback: &mut PlaybackControl,
    selected_console: ConsoleType,
    rom_explorer: &mut RomExplorer,
    fullscreen: &mut Fullscreen,
    settings: &mut Settings,
) -> TopBarActions {
    let mut actions = TopBarActions {
        loaded_rom: None,
        toggle_pause: false,
        reset: false,
        switch_console: None,
        settings_changes: SettingsChanges {
            palette_changed: false,
            audio_changed: false,
        },
    };

    egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.heading("📦 RustBox");
            ui.separator();

            if ui.button("📂 Load ROM").clicked() {
                actions.loaded_rom = open_external_rom();
            }

            if let Some(rom) = rom_explorer.render(ui) {
                actions.loaded_rom = Some(load_builtin(rom));
            }

            if playback.render_controls(ui, rom_loaded) {
                actions.toggle_pause = true;
            }

            if ui.button("🔄 Reset").clicked() {
                actions.reset = true;
            }

            render_restart_button(ctx, ui);

            fullscreen.render_button(ctx, ui);

            ui.separator();
            ui.label("Console:");

            if ui
                .selectable_label(selected_console == ConsoleType::Chip8, "CHIP-8")
                .clicked()
            {
                actions.switch_console = Some(ConsoleType::Chip8);
            }

            if ui
                .selectable_label(selected_console == ConsoleType::GameBoy, "Game Boy")
                .clicked()
            {
                actions.switch_console = Some(ConsoleType::GameBoy);
            }

            if ui
                .selectable_label(
                    selected_console == ConsoleType::GameBoyColor,
                    "Game Boy Color",
                )
                .clicked()
            {
                actions.switch_console = Some(ConsoleType::GameBoyColor);
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                actions.settings_changes = settings.render_menu(ui);
            });
        });
    });

    actions
}

pub fn render_status_bar(
    ctx: &egui::Context,
    core_name: &str,
    rom_name: &str,
    resolution: (usize, usize),
    rom_loaded: bool,
    playback: &PlaybackControl,
) {
    egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.label(format!("Core: {}", core_name));
            ui.separator();
            ui.label(format!("ROM: {}", rom_name));
            playback.render_status_badge(ui, rom_loaded);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (w, h) = resolution;
                ui.label(format!("{}x{}", w, h));
            });
        });
    });
}

pub fn render_viewport(
    ctx: &egui::Context,
    fullscreen: &Fullscreen,
    texture: &egui::TextureHandle,
    resolution: (usize, usize),
) {
    let (width, height) = resolution;
    egui::CentralPanel::default()
        .frame(fullscreen.panel_frame(ctx))
        .show(ctx, |ui| {
            ui.centered_and_justified(|ui| {
                let available = ui.available_size();
                let aspect = width as f32 / height as f32;

                let mut display_w = available.x;
                let mut display_h = display_w / aspect;

                if display_h > available.y {
                    display_h = available.y;
                    display_w = display_h * aspect;
                }

                ui.image((texture.id(), egui::vec2(display_w, display_h)));
            });
        });
}
