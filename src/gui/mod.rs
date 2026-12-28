mod app_actions;
mod app_frame;
mod app_state;
mod audiocontrols;
mod controls;
pub mod display_filter;
mod drag_drop;
mod emulation;
mod file_explorer;
mod fpscap;
mod fullscreen;
mod gallery;
mod layout;
mod loadingscreen;
mod playback;
mod recent_roms;
mod resource_monitor;
mod restart;
mod save_states;
mod screen_dirty;
mod screenshots;
mod settings;
pub mod vsync;
mod windowed_fullscreen;

use app_state::ActiveRustBox;
use eframe::egui;
use loadingscreen::LoadingScreen;
use windowed_fullscreen::WindowedFullscreen;

#[derive(PartialEq, Clone, Copy)]
pub enum ConsoleType {
    Chip8,
    GameBoy,
    GameBoyColor,
    Nes,
    Atari2600,
    MagnavoxOdyssey,
}

enum AppBootState {
    Loading(LoadingScreen),
    Ready(Box<ActiveRustBox>),
}

pub struct RustBoxApp {
    state: AppBootState,
    windowed_fullscreen: WindowedFullscreen,
}

impl RustBoxApp {
    pub fn new(ctx: &egui::Context) -> Self {
        let mut windowed_fullscreen = WindowedFullscreen::new();
        windowed_fullscreen.ensure_applied(ctx);
        Self {
            state: AppBootState::Loading(LoadingScreen::new()),
            windowed_fullscreen,
        }
    }
}

impl eframe::App for RustBoxApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if !self.windowed_fullscreen.ensure_applied(ctx) {
            return;
        }

        match &mut self.state {
            AppBootState::Loading(loader) => {
                if let Some(assets) = loader.update(ctx) {
                    self.state = AppBootState::Ready(Box::new(ActiveRustBox::from_assets(assets)));
                    ctx.request_repaint();
                }
            }
            AppBootState::Ready(app) => {
                app.update_ui(ctx);
            }
        }
    }
}
