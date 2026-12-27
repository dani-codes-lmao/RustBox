use super::shared::SharedState;
use crate::core::Console;
use eframe::egui;
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

pub fn publish_snapshot(
    console: &dyn Console,
    shared: &SharedState,
    ctx: &egui::Context,
    force: bool,
    last_ui_notify: &mut Instant,
) {
    let resolution = console.resolution();
    let src = console.get_frame_buffer();
    let mut changed = force;

    if let Ok(mut snap) = shared.frame.lock() {
        if snap.core_name != console.name()
            || snap.resolution != resolution
            || snap.pixels.len() != src.len()
        {
            snap.core_name = console.name();
            snap.resolution = resolution;
            snap.pixels.resize(src.len(), 0);
            snap.pixels.copy_from_slice(src);
            changed = true;
        } else if snap.pixels.as_slice() != src {
            snap.pixels.copy_from_slice(src);
            changed = true;
        }
    }

    if changed {
        shared.generation.fetch_add(1, Ordering::Release);
        if force || last_ui_notify.elapsed() >= Duration::from_millis(16) {
            *last_ui_notify = Instant::now();
            ctx.request_repaint();
        }
    }
}
