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
    first_frame_at: Option<Instant>,
    last_step_at: Option<Instant>,
    staging: BootStaging,
}

impl LoadingScreen {
    pub fn new() -> Self {
        Self {
            step: 0,
            first_frame_at: None,
            last_step_at: None,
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
        let first_frame = *self.first_frame_at.get_or_insert(now);
        let last_step = *self.last_step_at.get_or_insert(now);

        let elapsed_since_first = now.duration_since(first_frame);
        let step_ready = elapsed_since_first >= Duration::from_millis(120)
            && now.duration_since(last_step) >= Duration::from_millis(160);

        if step_ready && self.step < TOTAL_BOOT_STEPS {
            execute_boot_step(self.step, ctx, &mut self.staging);
            self.step += 1;
            self.last_step_at = Some(Instant::now());
        }

        let hold_finished =
            self.step >= TOTAL_BOOT_STEPS && now.duration_since(last_step) >= Duration::from_millis(320);

        if hold_finished {
            return Some(BootAssets {
                settings: self.staging.settings.take()?,
                audio: self.staging.audio.take()?,
                runner: self.staging.runner.take()?,
                screen: self.staging.screen.take()?,
                rom_explorer: self.staging.rom_explorer.take()?,
                recent_roms: self.staging.recent_roms.take()?,
            });
        }

        let elapsed_secs = elapsed_since_first.as_secs_f32();
        render_loading_screen(ctx, self.step, elapsed_secs);
        ctx.request_repaint_after(Duration::from_millis(16));
        None
    }
}

