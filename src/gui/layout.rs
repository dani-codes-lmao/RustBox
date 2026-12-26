use super::display_filter::DisplayOptions;
use super::file_explorer::RomExplorer;
use super::fullscreen::Fullscreen;
use super::playback::PlaybackControl;
use super::recent_roms::RecentRoms;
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
    recent_roms: &mut RecentRoms,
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
            replay_loading_slowmo: false,
        },
    };

    egui::TopBottomPanel::top("top_bar").show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.heading("📦 RustBox");
            ui.separator();

            if ui.button("📂 Load ROM").clicked() {
                actions.loaded_rom = open_external_rom();
            }

            if let Some(rom) = recent_roms.render_menu(ui) {
                actions.loaded_rom = Some(rom);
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

            if ui
                .selectable_label(selected_console == ConsoleType::Nes, "NES")
                .clicked()
            {
                actions.switch_console = Some(ConsoleType::Nes);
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
    canvas_size: egui::Vec2,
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
                let res_label = display_options.format_scaled_resolution(canvas_size, resolution);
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
    let mut canvas_size = egui::vec2(640.0_f32, 576.0_f32);

    egui::CentralPanel::default()
        .frame(fullscreen.panel_frame(ctx))
        .show(ctx, |ui| {
            ui.centered_and_justified(|ui| {
                let available = ui.available_size();
                canvas_size = display_options.compute_canvas_size(available, resolution);

                let resp = ui.image((texture.id(), canvas_size));
                let game_rect = egui::Rect::from_center_size(resp.rect.center(), canvas_size);
                let filter_painter = ui.painter().with_clip_rect(game_rect);
                display_options.render_overlay(&filter_painter, game_rect, resolution);
            });
        });

    canvas_size
}


