#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod consoles;
mod core;
mod graphics_api;
mod gui;
mod save_files;
mod settings_store;
mod state_codec;

use eframe::egui;
use eframe::egui_wgpu::{wgpu, SurfaceErrorAction, WgpuConfiguration};
use graphics_api::GraphicsApi;
use gui::vsync::VsyncSetting;
use gui::RustBoxApp;
use std::sync::Arc;

fn build_wgpu_config(api: GraphicsApi) -> WgpuConfiguration {
    WgpuConfiguration {
        supported_backends: api.wgpu_backends(),
        power_preference: wgpu::PowerPreference::LowPower,
        device_descriptor: Arc::new(|adapter| {
            let base_limits = if adapter.get_info().backend == wgpu::Backend::Gl {
                wgpu::Limits::downlevel_webgl2_defaults()
            } else {
                wgpu::Limits::downlevel_defaults()
            };
            let mut limits = base_limits.using_resolution(adapter.limits());
            limits.max_texture_dimension_2d = limits.max_texture_dimension_2d.min(4096);
            limits.max_buffer_size = limits.max_buffer_size.min(64 * 1024 * 1024);

            wgpu::DeviceDescriptor {
                label: Some("rustbox_device"),
                required_features: wgpu::Features::empty(),
                required_limits: limits,
                memory_hints: wgpu::MemoryHints::MemoryUsage,
            }
        }),
        on_surface_error: Arc::new(|err| match err {
            wgpu::SurfaceError::Outdated | wgpu::SurfaceError::Lost => {
                SurfaceErrorAction::RecreateSurface
            }
            _ => SurfaceErrorAction::SkipFrame,
        }),
        ..Default::default()
    }
}

fn create_native_options(api: GraphicsApi, vsync: bool) -> eframe::NativeOptions {
    eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 650.0])
            .with_title("RustBox Multi-Console Emulator"),
        vsync,
        depth_buffer: 0,
        stencil_buffer: 0,
        multisampling: 0,
        wgpu_options: build_wgpu_config(api),
        ..Default::default()
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        let _ = std::fs::write("rustbox_error.txt", format!("Crash:\n{}", info));
    }));

    let selected_api = GraphicsApi::load_from_disk();
    let vsync = VsyncSetting::load_from_disk().enabled;

    let run_result = eframe::run_native(
        "RustBox",
        create_native_options(selected_api, vsync),
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(RustBoxApp::new(&cc.egui_ctx)))
        }),
    );

    if let Err(err) = run_result {
        if selected_api != GraphicsApi::Auto {
            GraphicsApi::Auto.save_to_disk();
            if let Err(fallback_err) = eframe::run_native(
                "RustBox",
                create_native_options(GraphicsApi::Auto, vsync),
                Box::new(|cc| {
                    cc.egui_ctx.set_visuals(egui::Visuals::dark());
                    Ok(Box::new(RustBoxApp::new(&cc.egui_ctx)))
                }),
            ) {
                let _ = std::fs::write(
                    "rustbox_error.txt",
                    format!(
                        "Startup error:\n{:?}\nFallback error:\n{:?}",
                        err, fallback_err
                    ),
                );
            }
        } else {
            let _ = std::fs::write("rustbox_error.txt", format!("Startup error:\n{:?}", err));
        }
    }
}
