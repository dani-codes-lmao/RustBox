mod renderer;
mod steps;
mod widgets;

use crate::audio::AudioOut;
use eframe::egui;
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::emulation::EmulationRunner;
use super::file_explorer::RomExplorer;
use super::recent_roms::RecentRoms;
use super::screen_dirty::ScreenRenderer;
use super::settings::Settings;
use renderer::render_loading_screen;
use steps::{execute_boot_step, TOTAL_BOOT_STEPS};

pub struct BootAssets {
    pub settings: Settings,
    pub audio: Arc<AudioOut>,
    pub runner: EmulationRunner,
    pub screen: ScreenRenderer,
    pub rom_explorer: RomExplorer,
    pub recent_roms: RecentRoms,
}

pub struct BootStaging {
    pub settings: Option<Settings>,
    pub audio: Option<Arc<AudioOut>>,
    pub runner: Option<EmulationRunner>,
    pub screen: Option<ScreenRenderer>,
    pub rom_explorer: Option<RomExplorer>,
    pub recent_roms: Option<RecentRoms>,
}

pub struct LoadingScreen {
    step: usize,
    started_at: Instant,
    last_step_at: Instant,
    staging: BootStaging,
}

impl LoadingScreen {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            step: 0,
            started_at: now,
            last_step_at: now,
            staging: BootStaging {
                settings: None,
                audio: None,
                runner: None,
                screen: None,
                rom_explorer: None,
                recent_roms: None,
            },
        }
    }

    pub fn update(&mut self, ctx: &egui::Context) -> Option<BootAssets> {
        let now = Instant::now();
        let step_ready = now.duration_since(self.last_step_at) >= Duration::from_millis(100);

        if step_ready && self.step < TOTAL_BOOT_STEPS {
            execute_boot_step(self.step, ctx, &mut self.staging);
            self.step += 1;
            self.last_step_at = Instant::now();
        }

        let min_elapsed = now.duration_since(self.started_at) >= Duration::from_millis(750);
        if self.step >= TOTAL_BOOT_STEPS && min_elapsed {
            return Some(BootAssets {
                settings: self.staging.settings.take()?,
                audio: self.staging.audio.take()?,
                runner: self.staging.runner.take()?,
                screen: self.staging.screen.take()?,
                rom_explorer: self.staging.rom_explorer.take()?,
                recent_roms: self.staging.recent_roms.take()?,
            });
        }

        let elapsed_secs = now.duration_since(self.started_at).as_secs_f32();
        render_loading_screen(ctx, self.step, elapsed_secs);
        ctx.request_repaint_after(Duration::from_millis(16));
        None
    }
}
