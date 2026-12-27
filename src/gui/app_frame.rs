use super::app_state::ActiveRustBox;
use super::drag_drop::handle_drag_and_drop;
use super::layout::{render_status_bar, render_top_bar, render_viewport};
use super::screen_dirty::ScreenRenderer;
use eframe::egui;

impl ActiveRustBox {
    pub(super) fn update_ui(&mut self, ctx: &egui::Context) {
        if !self.settings.controls.is_capturing() && !self.slowmo_replay.is_active() {
            self.fullscreen.handle_hotkeys(ctx);
            if self.playback.handle_hotkeys(ctx, self.rom_loaded) {
                self.on_pause_toggled();
            }
            self.save_states.handle_hotkeys(ctx, self.rom_loaded);
            self.screenshots.handle_hotkeys(ctx, self.rom_loaded);
        }

        if !self.fullscreen.active {
            let actions = render_top_bar(
                ctx,
                self.rom_loaded,
                &self.rom_name,
                &mut self.playback,
                &mut self.save_states,
                &mut self.screenshots,
                &mut self.gallery,
                self.selected_console,
                &mut self.rom_explorer,
                &mut self.recent_roms,
                &mut self.fullscreen,
                &mut self.settings,
            );

            if let Some(rom) = actions.loaded_rom {
                self.apply_loaded_rom(rom);
            }
            if actions.toggle_pause {
                self.on_pause_toggled();
            }
            if actions.reset {
                self.reset_console();
            }
            if let Some(target) = actions.switch_console {
                self.switch_console(target);
            }
            if actions.settings_changes.palette_changed {
                self.apply_active_palette();
            }
            if actions.settings_changes.audio_changed {
                self.settings.audio.apply(&self.audio);
            }
            if actions.settings_changes.replay_loading_slowmo {
                self.slowmo_replay.start();
            }
        }

        self.handle_save_state_requests();

        let actively_running =
            self.rom_loaded && !self.playback.paused && !self.slowmo_replay.is_active();
        let step_single_frame =
            self.rom_loaded && self.playback.paused && self.playback.step_requested;

        let (frame, generation) = self.runner.sync_and_pull_frame(
            ctx,
            actively_running,
            step_single_frame,
            self.playback.speed_multiplier(),
            self.settings.fps_cap,
            self.settings.delta_lock.enabled,
            self.selected_console,
            &self.settings.controls,
        );

        let core_name = frame.core_name;
        let resolution = frame.resolution;

        if self.screenshots.capture_if_requested(
            self.rom_loaded,
            &self.rom_name,
            resolution,
            &frame.pixels,
        ) {
            self.gallery.refresh();
        }

        let texture = self
            .screen
            .texture(ctx, resolution, &frame.pixels, generation);

        if !self.fullscreen.active {
            render_status_bar(
                ctx,
                core_name,
                &self.rom_name,
                resolution,
                self.last_viewport_size,
                self.settings.display,
                self.rom_loaded,
                &self.playback,
                &mut self.save_states,
                &mut self.screenshots,
            );
        }

        self.last_viewport_size = render_viewport(
            ctx,
            &self.fullscreen,
            self.settings.display,
            texture,
            resolution,
        );

        self.gallery.render_window(ctx);

        self.settings.render_overlays(
            ctx,
            self.rom_loaded,
            self.runner.loop_fps,
            self.runner.game_fps,
        );

        if let Some(dropped_rom) = handle_drag_and_drop(ctx) {
            self.apply_loaded_rom(dropped_rom);
        }

        self.slowmo_replay.update(ctx);

        let target_step = self
            .settings
            .fps_cap
            .emu_step_duration()
            .map(|d| d / (self.playback.speed_multiplier().max(1) as f64));

        ScreenRenderer::schedule_repaint(
            ctx,
            actively_running,
            target_step,
            self.settings.resource_monitor.enabled,
        );
    }
}
