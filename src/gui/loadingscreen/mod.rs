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
use steps::{execute_boot_step, BootProgress, TOTAL_BOOT_STEPS};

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
    progress: BootProgress,
    rendered_frames: u32,
    visible_since: Option<Instant>,
    last_step_at: Option<Instant>,
    staging: BootStaging,
}

impl LoadingScreen {
    pub fn new() -> Self {
        Self {
            step: 0,
            progress: BootProgress::new_random(),
            rendered_frames: 0,
            visible_since: None,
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
        self.rendered_frames = self.rendered_frames.saturating_add(1);
        let now = Instant::now();

        if self.rendered_frames >= 8 {
            let visible_start = *self.visible_since.get_or_insert(now);
            let last_step = *self.last_step_at.get_or_insert(now);

            let ready_for_next = now.duration_since(visible_start) >= Duration::from_millis(250)
                && now.duration_since(last_step) >= Duration::from_millis(220);

            if ready_for_next && self.step < TOTAL_BOOT_STEPS {
                execute_boot_step(self.step, ctx, &mut self.staging);
                self.step += 1;
                self.last_step_at = Some(Instant::now());
            }

            let hold_done = self.step >= TOTAL_BOOT_STEPS
                && now.duration_since(last_step) >= Duration::from_millis(450);

            if hold_done {
                return Some(BootAssets {
                    settings: self.staging.settings.take()?,
                    audio: self.staging.audio.take()?,
                    runner: self.staging.runner.take()?,
                    screen: self.staging.screen.take()?,
                    rom_explorer: self.staging.rom_explorer.take()?,
                    recent_roms: self.staging.recent_roms.take()?,
                });
            }
        }

        let elapsed_secs = self
            .visible_since
            .map(|t| now.duration_since(t).as_secs_f32())
            .unwrap_or(0.0_f32);

        let percent = self.progress.percent_at(self.step);
        render_loading_screen(ctx, self.step, percent, elapsed_secs, false);
        ctx.request_repaint();
        None
    }
}

pub struct SlowMoReplay {
    active: bool,
    step: usize,
    progress: BootProgress,
    started_at: Instant,
    last_step_at: Instant,
}

impl SlowMoReplay {
    pub fn new() -> Self {
        let now = Instant::now();
        Self {
            active: false,
            step: 0,
            progress: BootProgress::new_random(),
            started_at: now,
            last_step_at: now,
        }
    }

    pub fn start(&mut self) {
        let now = Instant::now();
        self.active = true;
        self.step = 0;
        self.progress = BootProgress::new_random();
        self.started_at = now;
        self.last_step_at = now;
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn update(&mut self, ctx: &egui::Context) {
        if !self.active {
            return;
        }

        let now = Instant::now();
        let step_interval = Duration::from_millis(750);

        if self.step < TOTAL_BOOT_STEPS && now.duration_since(self.last_step_at) >= step_interval {
            self.step += 1;
            self.last_step_at = now;
        }

        if self.step >= TOTAL_BOOT_STEPS
            && now.duration_since(self.last_step_at) >= Duration::from_millis(1100)
        {
            self.active = false;
            return;
        }

        let elapsed_secs = now.duration_since(self.started_at).as_secs_f32();
        let percent = self.progress.percent_at(self.step);
        render_loading_screen(ctx, self.step, percent, elapsed_secs, true);
        ctx.request_repaint();
    }
}
