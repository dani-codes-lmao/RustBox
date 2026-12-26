use eframe::egui_wgpu::wgpu;
use std::fs;
use std::path::PathBuf;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum GraphicsApi {
    Auto,
    Vulkan,
    Dx12,
    OpenGl,
}

impl GraphicsApi {
    pub const ALL: [GraphicsApi; 4] = [
        GraphicsApi::Auto,
        GraphicsApi::Vulkan,
        GraphicsApi::Dx12,
        GraphicsApi::OpenGl,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            GraphicsApi::Auto => "Auto (Recommended)",
            GraphicsApi::Vulkan => "Vulkan",
            GraphicsApi::Dx12 => "DirectX 12",
            GraphicsApi::OpenGl => "OpenGL",
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            GraphicsApi::Auto => "Auto",
            GraphicsApi::Vulkan => "Vulkan",
            GraphicsApi::Dx12 => "DX12",
            GraphicsApi::OpenGl => "OpenGL",
        }
    }

    pub fn id(&self) -> &'static str {
        match self {
            GraphicsApi::Auto => "auto",
            GraphicsApi::Vulkan => "vulkan",
            GraphicsApi::Dx12 => "dx12",
            GraphicsApi::OpenGl => "opengl",
        }
    }

    pub fn from_id(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "vulkan" => GraphicsApi::Vulkan,
            "dx12" | "directx12" => GraphicsApi::Dx12,
            "opengl" | "gl" => GraphicsApi::OpenGl,
            _ => GraphicsApi::Auto,
        }
    }

    pub fn wgpu_backends(&self) -> wgpu::Backends {
        match self {
            GraphicsApi::Auto => wgpu::Backends::VULKAN | wgpu::Backends::PRIMARY,
            GraphicsApi::Vulkan => wgpu::Backends::VULKAN,
            GraphicsApi::Dx12 => wgpu::Backends::DX12,
            GraphicsApi::OpenGl => wgpu::Backends::GL,
        }
    }

    fn config_path() -> PathBuf {
        std::env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|dir| dir.join("rustbox_graphics.json")))
            .unwrap_or_else(|| PathBuf::from("rustbox_graphics.json"))
    }

    pub fn load() -> Self {
        let Ok(content) = fs::read_to_string(Self::config_path()) else {
            return GraphicsApi::Auto;
        };

        for line in content.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("\"backend\"") {
                if let Some((_, val_part)) = rest.split_once(':') {
                    let cleaned = val_part.trim().trim_end_matches(',').trim().trim_matches('"');
                    return Self::from_id(cleaned);
                }
            }
        }

        GraphicsApi::Auto
    }

    pub fn save(&self) {
        let json = format!("{{\n  \"backend\": \"{}\"\n}}\n", self.id());
        let _ = fs::write(Self::config_path(), json);
    }
}
