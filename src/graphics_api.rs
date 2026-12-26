use crate::settings_store::StoredSettings;
use eframe::egui_wgpu::wgpu;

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

    pub fn load_from_disk() -> Self {
        let stored = StoredSettings::load();
        Self::from_id(&stored.graphics_api)
    }

    pub fn save_to_disk(&self) {
        let mut stored = StoredSettings::load();
        stored.graphics_api = self.id().to_string();
        stored.save();
    }
}
