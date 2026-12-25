#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod consoles;
mod core;
mod gui;

use eframe::egui;
use eframe::egui_wgpu::{wgpu, WgpuConfiguration, WgpuSetup, WgpuSetupCreateNew};
use gui::RustBoxApp;
use std::sync::Arc;

fn build_wgpu_config() -> WgpuConfiguration {
    WgpuConfiguration {
        present_mode: wgpu::PresentMode::AutoVsync,
        desired_maximum_frame_latency: Some(1),
        wgpu_setup: WgpuSetup::CreateNew(WgpuSetupCreateNew {
            instance_descriptor: wgpu::InstanceDescriptor {
                backends: wgpu::Backends::VULKAN | wgpu::Backends::PRIMARY,
                flags: wgpu::InstanceFlags::empty(),
                ..Default::default()
            },
            power_preference: wgpu::PowerPreference::LowPower,
            device_descriptor: Arc::new(|adapter| {
                let base_limits = if adapter.get_info().backend == wgpu::Backend::Gl {
                    wgpu::Limits::downlevel_webgl2_defaults()
                } else {
                    wgpu::Limits::downlevel_defaults()
                };
                wgpu::DeviceDescriptor {
                    label: Some("rustbox_vulkan_device"),
                    required_features: wgpu::Features::empty(),
                    required_limits: base_limits,
                    memory_hints: wgpu::MemoryHints::MemoryUsage,
                }
            }),
            ..Default::default()
        }),
        ..Default::default()
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| {
        let _ = std::fs::write("rustbox_error.txt", format!("Crash:\n{}", info));
    }));

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([900.0, 650.0])
            .with_title("RustBox Multi-Console Emulator"),
        vsync: true,
        depth_buffer: 0,
        stencil_buffer: 0,
        multisampling: 0,
        wgpu_options: build_wgpu_config(),
        ..Default::default()
    };

    if let Err(e) = eframe::run_native(
        "RustBox",
        options,
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(RustBoxApp::new(&cc.egui_ctx)))
        }),
    ) {
        let _ = std::fs::write("rustbox_error.txt", format!("Startup error:\n{:?}", e));
    }
}
