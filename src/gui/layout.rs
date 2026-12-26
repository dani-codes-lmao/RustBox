use super::display_filter::DisplayOptions;
use super::file_explorer::RomExplorer;
use super::fullscreen::Fullscreen;
use super::playback::PlaybackControl;
use super::restart::render_restart_button;
use super::save_states::SaveStateControl;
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

#[allow(clippy::too_many_arguments)]
pub fn render_top_bar(
    ctx: &egui::Context,
    rom_loaded: bool,
    rom_name: &str,
    playback: &mut PlaybackControl,
    save_states: &mut SaveStateControl,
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

            save_states.render_controls(ui, rom_loaded, rom_name);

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

#[allow(clippy::too_many_arguments)]
pub fn render_status_bar(
    ctx: &egui::Context,
    core_name: &str,
    rom_name: &str,
    resolution: (usize, usize),
    viewport_available: egui::Vec2,
    display_options: DisplayOptions,
    rom_loaded: bool,
    playback: &PlaybackControl,
    save_states: &mut SaveStateControl,
) {
    egui::TopBottomPanel::bottom("status_bar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.label(format!("Core: {}", core_name));
            ui.separator();
            ui.label(format!("ROM: {}", rom_name));
            playback.render_status_badge(ui, rom_loaded);
            save_states.render_status_badge(ui);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let res_label =
                    display_options.format_scaled_resolution(viewport_available, resolution);
                ui.label(res_label);
            });
        });
    });
}

pub fn render_viewport(
    ctx: &egui::Context,
    fullscreen: &Fullscreen,
    display_options: DisplayOptions,
    texture: &egui::TextureHandle,
    resolution: (usize, usize),
) -> egui::Vec2 {
    let mut viewport_available = egui::vec2(640.0, 576.0);

    egui::CentralPanel::default()
        .frame(fullscreen.panel_frame(ctx))
        .show(ctx, |ui| {
            let available_rect = ui.available_rect_before_wrap();
            viewport_available = available_rect.size();

            let display_size =
                display_options.compute_display_size(viewport_available, resolution);
            let game_rect = egui::Rect::from_center_size(available_rect.center(), display_size);
            let clipped_rect = game_rect.intersect(available_rect);

            ui.allocate_new_ui(egui::UiBuilder::new().max_rect(game_rect), |ui| {
                ui.image((texture.id(), display_size));
            });

            let filter_painter = ui.painter().with_clip_rect(clipped_rect);
            display_options.render_overlay(&filter_painter, game_rect, resolution);
        });

    viewport_available
}
