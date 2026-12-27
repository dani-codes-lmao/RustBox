use super::delta_lock::DeltaLockSetting;
use super::palettes::{Chip8Palette, GbPalette};
use super::Settings;
use crate::graphics_api::GraphicsApi;
use crate::gui::audiocontrols::AudioControls;
use crate::gui::controls::storage::key_to_str;
use crate::gui::controls::ControlConfig;
use crate::gui::display_filter::{DisplayOptions, ScaleFactor, ScreenFilter};
use crate::gui::fpscap::FpsCap;
use crate::gui::resource_monitor::{MonitorMode, ResourceMonitor};
use crate::gui::vsync::VsyncSetting;
use crate::settings_store::{settings_file_path, StoredSettings};

pub fn load_settings() -> Settings {
    let should_create = !settings_file_path().exists();
    let stored = StoredSettings::load();

    let mut resource_monitor = ResourceMonitor::new();
    resource_monitor.enabled = stored.monitor_enabled;
    resource_monitor.mode = MonitorMode::from_id(&stored.monitor_mode);

    let mut audio = AudioControls::new();
    audio.muted = stored.audio_muted;
    audio.volume = stored.audio_volume;

    let settings = Settings {
        show_fps: stored.show_fps,
        show_controls: false,
        controls: ControlConfig::load(),
        resource_monitor,
        audio,
        fps_cap: FpsCap::from_id(&stored.fps_cap),
        vsync: VsyncSetting {
            enabled: stored.vsync,
        },
        delta_lock: DeltaLockSetting::new(stored.delta_lock),
        display: DisplayOptions {
            integer_scaling: stored.integer_scaling,
            scale_factor: ScaleFactor::from_id(&stored.scale_factor),
            filter: ScreenFilter::from_id(&stored.screen_filter),
        },
        graphics_api: GraphicsApi::from_id(&stored.graphics_api),
        gb_palette: GbPalette::from_id(&stored.gb_palette),
        chip8_palette: Chip8Palette::from_id(&stored.chip8_palette),
    };

    if should_create {
        save_settings(&settings);
    }

    settings
}

pub fn save_settings(settings: &Settings) {
    let mut stored = StoredSettings {
        graphics_api: settings.graphics_api.id().to_string(),
        vsync: settings.vsync.enabled,
        delta_lock: settings.delta_lock.enabled,
        integer_scaling: settings.display.integer_scaling,
        scale_factor: settings.display.scale_factor.id().to_string(),
        screen_filter: settings.display.filter.id().to_string(),
        show_fps: settings.show_fps,
        monitor_enabled: settings.resource_monitor.enabled,
        monitor_mode: settings.resource_monitor.mode.id().to_string(),
        audio_muted: settings.audio.muted,
        audio_volume: settings.audio.volume,
        fps_cap: settings.fps_cap.id().to_string(),
        chip8_palette: settings.chip8_palette.id().to_string(),
        gb_palette: settings.gb_palette.id().to_string(),
        ..Default::default()
    };

    for i in 0..8 {
        stored.gb_keys[i] = key_to_str(settings.controls.gb[i]).to_string();
    }
    for i in 0..16 {
        stored.chip8_keys[i] = key_to_str(settings.controls.chip8[i]).to_string();
    }

    stored.save();
}
