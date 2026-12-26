use super::super::emulation::EmulationRunner;
use super::super::file_explorer::RomExplorer;
use super::super::recent_roms::RecentRoms;
use super::super::screen_dirty::ScreenRenderer;
use super::super::settings::Settings;
use super::BootStaging;
use crate::audio::AudioOut;
use crate::save_files::ensure_saves_dir;
use eframe::egui;
use std::sync::Arc;

pub const TOTAL_BOOT_STEPS: usize = 6;

pub const BOOT_STEP_LABELS: [&str; TOTAL_BOOT_STEPS] = [
    "Preparing saves/ directory",
    "Loading settings.json & palettes",
    "Initializing recent_games.json",
    "Starting stereo cpal audio engine",
    "Indexing 543 bundled ROMs & renderer",
    "Spawning emulation worker thread",
];

pub fn execute_boot_step(step: usize, ctx: &egui::Context, staging: &mut BootStaging) {
    match step {
        0 => {
            ensure_saves_dir();
        }
        1 => {
            staging.settings = Some(Settings::new());
        }
        2 => {
            staging.recent_roms = Some(RecentRoms::new());
        }
        3 => {
            let audio = Arc::new(AudioOut::new());
            if let Some(settings) = &staging.settings {
                settings.audio.apply(&audio);
            }
            staging.audio = Some(audio);
        }
        4 => {
            staging.rom_explorer = Some(RomExplorer::new());
            staging.screen = Some(ScreenRenderer::new());
        }
        5 => {
            if let (Some(settings), Some(audio)) = (&staging.settings, &staging.audio) {
                let palette = settings.chip8_palette.colors();
                staging.runner = Some(EmulationRunner::new(ctx, palette, Arc::clone(audio)));
            }
        }
        _ => {}
    }
}

pub fn current_step_status(step: usize) -> &'static str {
    if step < TOTAL_BOOT_STEPS {
        BOOT_STEP_LABELS[step]
    } else {
        "All systems ready — launching RustBox"
    }
}
