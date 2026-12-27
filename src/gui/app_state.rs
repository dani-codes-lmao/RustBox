use super::emulation::EmulationRunner;
use super::file_explorer::RomExplorer;
use super::fullscreen::Fullscreen;
use super::gallery::ScreenshotGallery;
use super::loadingscreen::{BootAssets, SlowMoReplay};
use super::playback::PlaybackControl;
use super::recent_roms::RecentRoms;
use super::save_states::SaveStateControl;
use super::screen_dirty::ScreenRenderer;
use super::screenshots::ScreenshotControl;
use super::settings::Settings;
use super::ConsoleType;
use crate::audio::AudioOut;
use eframe::egui;
use std::sync::Arc;

pub(super) struct ActiveRustBox {
    pub(super) selected_console: ConsoleType,
    pub(super) audio: Arc<AudioOut>,
    pub(super) runner: EmulationRunner,
    pub(super) screen: ScreenRenderer,
    pub(super) rom_explorer: RomExplorer,
    pub(super) recent_roms: RecentRoms,
    pub(super) rom_loaded: bool,
    pub(super) playback: PlaybackControl,
    pub(super) save_states: SaveStateControl,
    pub(super) screenshots: ScreenshotControl,
    pub(super) gallery: ScreenshotGallery,
    pub(super) fullscreen: Fullscreen,
    pub(super) rom_name: String,
    pub(super) last_rom_data: Option<Vec<u8>>,
    pub(super) settings: Settings,
    pub(super) last_viewport_size: egui::Vec2,
    pub(super) slowmo_replay: SlowMoReplay,
}

impl ActiveRustBox {
    pub(super) fn from_assets(assets: BootAssets) -> Self {
        Self {
            selected_console: ConsoleType::Chip8,
            audio: assets.audio,
            runner: assets.runner,
            screen: assets.screen,
            rom_explorer: assets.rom_explorer,
            recent_roms: assets.recent_roms,
            rom_loaded: false,
            playback: PlaybackControl::new(),
            save_states: SaveStateControl::new(),
            screenshots: ScreenshotControl::new(),
            gallery: ScreenshotGallery::new(),
            fullscreen: Fullscreen::new(),
            rom_name: "No ROM Loaded".to_string(),
            last_rom_data: None,
            settings: assets.settings,
            last_viewport_size: egui::vec2(640.0_f32, 576.0_f32),
            slowmo_replay: SlowMoReplay::new(),
        }
    }
}
