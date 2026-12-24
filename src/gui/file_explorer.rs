use crate::consoles::roms::{BuiltinRom, BUILTIN_ROMS};
use eframe::egui;

/// Renders the "📦 Built-in ROMs" folder explorer dropdown and returns the clicked ROM (if any).
pub fn render_builtin_explorer(ui: &mut egui::Ui) -> Option<&'static BuiltinRom> {
    let mut selected_rom = None;

    ui.menu_button("📦 Built-in ROMs", |ui| {
        ui.set_min_width(195.0);

        let gb_count = BUILTIN_ROMS.iter().filter(|r| r.ext == "gb").count();
        ui.menu_button(format!("📁 GB Files ({})", gb_count), |ui| {
            ui.set_min_width(260.0);
            if let Some(rom) = render_console_folder(ui, "gb") {
                selected_rom = Some(rom);
            }
        });

        let gbc_count = BUILTIN_ROMS.iter().filter(|r| r.ext == "gbc").count();
        ui.menu_button(format!("📁 GBC Files ({})", gbc_count), |ui| {
            ui.set_min_width(260.0);
            if let Some(rom) = render_console_folder(ui, "gbc") {
                selected_rom = Some(rom);
            }
        });

        let ch8_count = BUILTIN_ROMS.iter().filter(|r| r.ext == "ch8").count();
        ui.menu_button(format!("📁 CHIP-8 Files ({})", ch8_count), |ui| {
            ui.set_min_width(260.0);
            if let Some(rom) = render_console_folder(ui, "ch8") {
                selected_rom = Some(rom);
            }
        });
    });

    selected_rom
}

fn render_rom_row(ui: &mut egui::Ui, rom: &'static BuiltinRom) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        if ui.button(format!("🎮 {}", rom.title)).clicked() {
            clicked = true;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(rom.formatted_size())
                    .monospace()
                    .size(11.0)
                    .weak(),
            );
        });
    });
    clicked
}

fn render_console_folder(ui: &mut egui::Ui, ext: &str) -> Option<&'static BuiltinRom> {
    let mut selected = None;
    let roms: Vec<&BuiltinRom> = BUILTIN_ROMS.iter().filter(|r| r.ext == ext).collect();

    if roms.is_empty() {
        ui.label(egui::RichText::new("(Empty folder)").weak().italics());
        return None;
    }

    let mut folders: Vec<&str> = roms
        .iter()
        .map(|r| r.folder)
        .filter(|f| !f.is_empty())
        .collect();
    folders.sort();
    folders.dedup();

    // 1. Subfolders first
    for folder in folders {
        let folder_roms: Vec<&&BuiltinRom> = roms.iter().filter(|r| r.folder == folder).collect();
        ui.menu_button(format!("📁 {} ({})", folder, folder_roms.len()), |ui| {
            ui.set_min_width(260.0);
            egui::ScrollArea::vertical().max_height(380.0).show(ui, |ui| {
                for rom in folder_roms {
                    if render_rom_row(ui, *rom) {
                        selected = Some(*rom);
                        ui.close_menu();
                    }
                }
            });
        });
    }

    if roms.iter().any(|r| !r.folder.is_empty()) {
        ui.separator();
    }

    // 2. Root files in this console folder
    egui::ScrollArea::vertical().max_height(400.0).show(ui, |ui| {
        for rom in roms.iter().filter(|r| r.folder.is_empty()) {
            if render_rom_row(ui, *rom) {
                selected = Some(*rom);
                ui.close_menu();
            }
        }
    });

    selected
}
