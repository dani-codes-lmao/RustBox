use crate::consoles::roms::{BuiltinRom, BUILTIN_ROMS};
use eframe::egui;

#[derive(PartialEq, Clone, Copy)]
pub enum RomSort {
    NameAsc,
    NameDesc,
    SizeDesc,
    SizeAsc,
}

impl RomSort {
    pub fn label(&self) -> &'static str {
        match self {
            RomSort::NameAsc => "A -> Z",
            RomSort::NameDesc => "Z -> A",
            RomSort::SizeDesc => "Largest -> Smallest",
            RomSort::SizeAsc => "Smallest -> Largest",
        }
    }

    pub fn sort_roms(&self, list: &mut [&'static BuiltinRom]) {
        match self {
            RomSort::NameAsc => {
                list.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            }
            RomSort::NameDesc => {
                list.sort_by(|a, b| b.title.to_lowercase().cmp(&a.title.to_lowercase()))
            }
            RomSort::SizeDesc => list.sort_by(|a, b| {
                b.raw_size
                    .cmp(&a.raw_size)
                    .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            }),
            RomSort::SizeAsc => list.sort_by(|a, b| {
                a.raw_size
                    .cmp(&b.raw_size)
                    .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            }),
        }
    }
}

pub struct RomExplorer {
    pub search_query: String,
    pub sort_mode: RomSort,
}

impl RomExplorer {
    pub fn new() -> Self {
        Self {
            search_query: String::new(),
            sort_mode: RomSort::NameAsc,
        }
    }

    pub fn render(&mut self, ui: &mut egui::Ui) -> Option<&'static BuiltinRom> {
        let mut selected_rom = None;

        ui.menu_button("📦 Built-in ROMs", |ui| {
            ui.set_min_width(290.0_f32);

            ui.horizontal(|ui| {
                ui.label("🔍");
                let text_edit = egui::TextEdit::singleline(&mut self.search_query)
                    .hint_text("Search all ROMs...")
                    .desired_width(210.0_f32);
                ui.add(text_edit);

                if !self.search_query.is_empty() && ui.small_button("✖").clicked() {
                    self.search_query.clear();
                }
            });

            ui.horizontal(|ui| {
                ui.label(egui::RichText::new("Sort:").weak().size(12.0_f32));
                let modes = [
                    RomSort::NameAsc,
                    RomSort::NameDesc,
                    RomSort::SizeDesc,
                    RomSort::SizeAsc,
                ];
                egui::ComboBox::from_id_salt("rom_sort_combo")
                    .selected_text(self.sort_mode.label())
                    .width(160.0_f32)
                    .show_ui(ui, |ui| {
                        for mode in modes {
                            ui.selectable_value(&mut self.sort_mode, mode, mode.label());
                        }
                    });
            });

            ui.separator();

            let query = self.search_query.trim().to_lowercase();
            if !query.is_empty() {
                let mut matches: Vec<&'static BuiltinRom> = BUILTIN_ROMS
                    .iter()
                    .filter(|r| {
                        r.title.to_lowercase().contains(&query)
                            || r.ext.to_lowercase().contains(&query)
                            || r.folder.to_lowercase().contains(&query)
                    })
                    .collect();

                self.sort_mode.sort_roms(&mut matches);

                if matches.is_empty() {
                    ui.label(
                        egui::RichText::new(format!("No ROMs matching \"{}\"", self.search_query))
                            .weak()
                            .italics(),
                    );
                } else {
                    ui.label(
                        egui::RichText::new(format!("{} result(s)", matches.len()))
                            .weak()
                            .size(11.0_f32),
                    );
                    egui::ScrollArea::vertical().max_height(380.0_f32).show(ui, |ui| {
                        for rom in matches {
                            if render_rom_row(ui, rom, true) {
                                selected_rom = Some(rom);
                                ui.close_menu();
                            }
                        }
                    });
                }
                return;
            }

            let gb_count = BUILTIN_ROMS.iter().filter(|r| r.ext == "gb").count();
            ui.menu_button(format!("📁 GB Files ({})", gb_count), |ui| {
                ui.set_min_width(275.0_f32);
                if let Some(rom) = render_console_folder(ui, "gb", self.sort_mode) {
                    selected_rom = Some(rom);
                }
            });

            let gbc_count = BUILTIN_ROMS.iter().filter(|r| r.ext == "gbc").count();
            ui.menu_button(format!("📁 GBC Files ({})", gbc_count), |ui| {
                ui.set_min_width(275.0_f32);
                if let Some(rom) = render_console_folder(ui, "gbc", self.sort_mode) {
                    selected_rom = Some(rom);
                }
            });

            let nes_count = BUILTIN_ROMS.iter().filter(|r| r.ext == "nes").count();
            ui.menu_button(format!("📁 NES Files ({})", nes_count), |ui| {
                ui.set_min_width(275.0_f32);
                if let Some(rom) = render_console_folder(ui, "nes", self.sort_mode) {
                    selected_rom = Some(rom);
                }
            });

            let a26_count = BUILTIN_ROMS.iter().filter(|r| r.ext == "a26").count();
            ui.menu_button(format!("📁 Atari 2600 Files ({})", a26_count), |ui| {
                ui.set_min_width(275.0_f32);
                if let Some(rom) = render_console_folder(ui, "a26", self.sort_mode) {
                    selected_rom = Some(rom);
                }
            });

            let ody_count = BUILTIN_ROMS.iter().filter(|r| r.ext == "ody").count();
            ui.menu_button(format!("📁 Magnavox Odyssey ({})", ody_count), |ui| {
                ui.set_min_width(275.0_f32);
                if let Some(rom) = render_console_folder(ui, "ody", self.sort_mode) {
                    selected_rom = Some(rom);
                }
            });

            let ch8_count = BUILTIN_ROMS.iter().filter(|r| r.ext == "ch8").count();
            ui.menu_button(format!("📁 CHIP-8 Files ({})", ch8_count), |ui| {
                ui.set_min_width(275.0_f32);
                if let Some(rom) = render_console_folder(ui, "ch8", self.sort_mode) {
                    selected_rom = Some(rom);
                }
            });
        });

        selected_rom
    }
}

fn render_rom_row(ui: &mut egui::Ui, rom: &'static BuiltinRom, show_ext_badge: bool) -> bool {
    let mut clicked = false;
    ui.horizontal(|ui| {
        let label = if show_ext_badge {
            format!("🎮 [{}] {}", rom.ext.to_uppercase(), rom.title)
        } else {
            format!("🎮 {}", rom.title)
        };
        if ui.button(label).clicked() {
            clicked = true;
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                egui::RichText::new(rom.formatted_size())
                    .monospace()
                    .size(11.0_f32)
                    .weak(),
            );
        });
    });
    clicked
}

fn render_console_folder(
    ui: &mut egui::Ui,
    ext: &str,
    sort_mode: RomSort,
) -> Option<&'static BuiltinRom> {
    let mut selected = None;
    let roms: Vec<&'static BuiltinRom> = BUILTIN_ROMS.iter().filter(|r| r.ext == ext).collect();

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

    for folder in folders {
        let mut folder_roms: Vec<&'static BuiltinRom> =
            roms.iter().copied().filter(|r| r.folder == folder).collect();
        sort_mode.sort_roms(&mut folder_roms);

        ui.menu_button(format!("📁 {} ({})", folder, folder_roms.len()), |ui| {
            ui.set_min_width(275.0_f32);
            egui::ScrollArea::vertical().max_height(380.0_f32).show(ui, |ui| {
                for rom in &folder_roms {
                    if render_rom_row(ui, *rom, false) {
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

    let mut root_roms: Vec<&'static BuiltinRom> =
        roms.iter().copied().filter(|r| r.folder.is_empty()).collect();
    sort_mode.sort_roms(&mut root_roms);

    egui::ScrollArea::vertical().max_height(400.0_f32).show(ui, |ui| {
        for rom in &root_roms {
            if render_rom_row(ui, *rom, false) {
                selected = Some(*rom);
                ui.close_menu();
            }
        }
    });

    selected
}
