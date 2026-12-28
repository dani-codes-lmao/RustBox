use crate::consoles::roms::load::{
    is_supported_extension, load_from_bytes, load_from_path, LoadedRom,
};
use eframe::egui;
use std::path::Path;

pub fn handle_drag_and_drop(ctx: &egui::Context) -> Option<LoadedRom> {
    let (hovered, dropped) = ctx.input(|i| (i.raw.hovered_files.clone(), i.raw.dropped_files.clone()));

    if !hovered.is_empty() {
        render_drop_overlay(ctx, &hovered);
    }

    for file in dropped {
        if let Some(path) = &file.path {
            if let Some(rom) = load_from_path(path) {
                return Some(rom);
            }
        }
        if let Some(bytes) = file.bytes {
            if let Some(rom) = load_from_bytes(&file.name, bytes.to_vec()) {
                return Some(rom);
            }
        }
    }

    None
}

fn describe_hovered_files(hovered: &[egui::HoveredFile]) -> (bool, String) {
    for file in hovered {
        let candidate_name = file
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|n| n.to_str())
            .unwrap_or(file.mime.as_str());

        let ext = file
            .path
            .as_ref()
            .and_then(|p| p.extension())
            .and_then(|e| e.to_str())
            .or_else(|| {
                Path::new(candidate_name)
                    .extension()
                    .and_then(|e| e.to_str())
            })
            .unwrap_or("");

        if is_supported_extension(ext) {
            let label = if candidate_name.is_empty() {
                "Drop ROM to load into RustBox".to_string()
            } else {
                format!("Drop to load: {}", candidate_name)
            };
            return (true, label);
        }
    }

    (
        false,
        "Unsupported file — drop a .ch8, .gb, .gbc, .nes, .a26, .bin, or .ody ROM".to_string(),
    )
}

fn render_drop_overlay(ctx: &egui::Context, hovered: &[egui::HoveredFile]) {
    let (supported, subtitle) = describe_hovered_files(hovered);
    let screen_rect = ctx.screen_rect();
    let inset_rect = screen_rect.shrink(16.0_f32);

    let accent = if supported {
        egui::Color32::from_rgb(90, 205, 135)
    } else {
        egui::Color32::from_rgb(235, 95, 95)
    };

    let painter = ctx.layer_painter(egui::LayerId::new(
        egui::Order::Foreground,
        egui::Id::new("rustbox_drag_drop_overlay"),
    ));

    painter.rect_filled(
        screen_rect,
        0.0_f32,
        egui::Color32::from_rgba_unmultiplied(12, 14, 20, 210),
    );

    painter.rect_stroke(
        inset_rect,
        12.0_f32,
        egui::Stroke::new(2.5_f32, accent),
    );

    let center = screen_rect.center();
    let title = if supported {
        "📥 Release to Boot ROM"
    } else {
        "⚠ Unsupported File Type"
    };

    painter.text(
        center - egui::vec2(0.0_f32, 14.0_f32),
        egui::Align2::CENTER_CENTER,
        title,
        egui::FontId::proportional(24.0_f32),
        egui::Color32::WHITE,
    );

    painter.text(
        center + egui::vec2(0.0_f32, 18.0_f32),
        egui::Align2::CENTER_CENTER,
        subtitle,
        egui::FontId::proportional(15.0_f32),
        accent,
    );
}
