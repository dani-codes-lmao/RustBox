use crate::consoles::roms::load::{is_supported_extension, load_from_path, LoadedRom};
use eframe::egui;
use std::fs;
use std::path::{Path, PathBuf};

const MAX_RECENT_ROMS: usize = 10;

pub struct RecentRoms {
    entries: Vec<PathBuf>,
}

impl RecentRoms {
    pub fn new() -> Self {
        let mut store = Self {
            entries: Vec::new(),
        };
        store.load_from_disk();
        store
    }

    pub fn record(&mut self, path: &Path) {
        let canonical = fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
        let ext = canonical
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("");
        if !is_supported_extension(ext) || !canonical.is_file() {
            return;
        }

        self.entries.retain(|existing| existing != &canonical);
        self.entries.insert(0, canonical);
        self.entries.truncate(MAX_RECENT_ROMS);
        self.save_to_disk();
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.save_to_disk();
    }

    pub fn render_menu(&mut self, ui: &mut egui::Ui) -> Option<LoadedRom> {
        let mut selected_rom = None;
        let mut missing_idx = None;
        let mut clear_clicked = false;

        ui.menu_button("🕒 Recent", |ui| {
            ui.set_min_width(220.0_f32);

            if self.entries.is_empty() {
                ui.label("No recent external ROMs");
                return;
            }

            for (idx, path) in self.entries.iter().enumerate() {
                let file_name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Unknown ROM");

                let ext_tag = path
                    .extension()
                    .and_then(|e| e.to_str())
                    .unwrap_or("")
                    .to_ascii_uppercase();

                let label = format!("[{}] {}", ext_tag, file_name);
                let resp = ui.button(label).on_hover_text(path.to_string_lossy());

                if resp.clicked() {
                    if let Some(rom) = load_from_path(path) {
                        selected_rom = Some(rom);
                    } else {
                        missing_idx = Some(idx);
                    }
                    ui.close_menu();
                }
            }

            ui.separator();
            if ui.button("🗑 Clear Recent").clicked() {
                clear_clicked = true;
                ui.close_menu();
            }
        });

        if let Some(idx) = missing_idx {
            self.entries.remove(idx);
            self.save_to_disk();
        }
        if clear_clicked {
            self.clear();
        }

        selected_rom
    }

    fn storage_path() -> PathBuf {
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(dir) = exe_path.parent() {
                return dir.join("recent_roms.txt");
            }
        }
        PathBuf::from("recent_roms.txt")
    }

    fn load_from_disk(&mut self) {
        let Ok(content) = fs::read_to_string(Self::storage_path()) else {
            return;
        };

        let mut loaded = Vec::new();
        let mut pruned = false;

        for line in content.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let path = PathBuf::from(trimmed);
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");
            if path.is_file() && is_supported_extension(ext) && !loaded.contains(&path) {
                loaded.push(path);
                if loaded.len() >= MAX_RECENT_ROMS {
                    break;
                }
            } else {
                pruned = true;
            }
        }

        self.entries = loaded;
        if pruned {
            self.save_to_disk();
        }
    }

    fn save_to_disk(&self) {
        let mut out = String::new();
        for path in &self.entries {
            out.push_str(&path.to_string_lossy());
            out.push('\n');
        }
        let _ = fs::write(Self::storage_path(), out);
    }
}
