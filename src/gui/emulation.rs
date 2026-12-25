use super::controls::{poll_keys, ControlConfig};
use super::fpscap::FpsCap;
use super::ConsoleType;
use crate::audio::AudioOut;
use crate::core::Console;
use eframe::egui;

pub struct EmulationRunner {
    accumulator: f64,
    fps_timer: f64,
    ticks_this_second: u32,
    pub game_fps: f32,
    audio_scratch: Vec<f32>,
}

impl EmulationRunner {
    pub fn new() -> Self {
        Self {
            accumulator: 0.0,
            fps_timer: 0.0,
            ticks_this_second: 0,
            game_fps: 60.0,
            audio_scratch: Vec::with_capacity(4096),
        }
    }

    pub fn reset_timing(&mut self) {
        self.accumulator = 0.0;
    }

    /// Steps the active console core, drains audio, updates FPS, and returns `true` if a frame ticked.
    pub fn step(
        &mut self,
        ctx: &egui::Context,
        dt: f64,
        actively_running: bool,
        step_single_frame: bool,
        speed_multiplier: u32,
        fps_cap: FpsCap,
        selected_console: ConsoleType,
        controls: &ControlConfig,
        console: &mut dyn Console,
        audio: &AudioOut,
    ) -> bool {
        let mut did_tick = false;
        let mult = speed_multiplier.max(1);

        if step_single_frame {
            let keys = poll_keys(ctx, selected_console, controls);
            console.set_keys(&keys);
            console.tick_frame();
            self.ticks_this_second += 1;
            did_tick = true;
            audio.set_beep(false);
        } else if actively_running {
            let keys = poll_keys(ctx, selected_console, controls);
            console.set_keys(&keys);

            match fps_cap.emu_step_duration() {
                Some(emu_step) => {
                    self.accumulator += dt.min(0.25) * (mult as f64);
                    let max_catchup_ticks = 8 * mult;
                    let mut ticks = 0;
                    while self.accumulator >= emu_step && ticks < max_catchup_ticks {
                        console.tick_frame();
                        self.accumulator -= emu_step;
                        self.ticks_this_second += 1;
                        ticks += 1;
                        did_tick = true;
                    }
                }
                None => {
                    for _ in 0..(8 * mult) {
                        console.tick_frame();
                        self.ticks_this_second += 1;
                    }
                    did_tick = true;
                }
            }

            audio.set_beep(console.is_audio_active());
            self.audio_scratch.clear();
            console.drain_audio_samples(audio.sample_rate(), &mut self.audio_scratch);
            if !self.audio_scratch.is_empty() {
                audio.push_samples(&self.audio_scratch);
            }
        } else {
            audio.set_beep(false);
        }

        self.fps_timer += dt;
        if self.fps_timer >= 0.25 {
            self.game_fps = if actively_running {
                self.ticks_this_second as f32 / self.fps_timer as f32
            } else {
                0.0
            };
            self.ticks_this_second = 0;
            self.fps_timer = 0.0;
        }

        did_tick
    }
}
