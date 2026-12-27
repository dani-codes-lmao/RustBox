use eframe::egui;
use std::fs::{self, File};
use std::io::BufReader;
use std::path::{Path, PathBuf};
use std::process::Command;

struct GalleryEntry {
    name: String,
    path: PathBuf,
}

pub struct ScreenshotGallery {
    pub open: bool,
    entries: Vec<GalleryEntry>,
    selected_idx: Option<usize>,
    cached_path: Option<PathBuf>,
    cached_texture: Option<egui::TextureHandle>,
    cached_size: (usize, usize),
    has_valid_preview: bool,
}

impl ScreenshotGallery {
    pub fn new() -> Self {
        let mut gallery = Self {
            open: false,
            entries: Vec::new(),
            selected_idx: None,
            cached_path: None,
            cached_texture: None,
            cached_size: (0, 0),
            has_valid_preview: false,
        };
        gallery.refresh();
        gallery
    }

    pub fn screenshots_dir() -> PathBuf {
        if let Ok(exe_path) = std::env::current_exe() {
            if let Some(dir) = exe_path.parent() {
                return dir.join("screenshots");
            }
        }
        PathBuf::from("screenshots")
    }

    pub fn refresh(&mut self) {
        let prev_selected = self
            .selected_idx
            .and_then(|i| self.entries.get(i))
            .map(|e| e.path.clone());

        self.entries.clear();
        if let Ok(read_dir) = fs::read_dir(Self::screenshots_dir()) {
            for entry in read_dir.flatten() {
                let path = entry.path();
                if path
                    .extension()
                    .and_then(|e| e.to_str())
                    .map(|ext| ext.eq_ignore_ascii_case("png"))
                    .unwrap_or(false)
                {
                    let name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or("screenshot.png")
                        .to_string();
                    self.entries.push(GalleryEntry { name, path });
                }
            }
        }

        self.entries.sort_by(|a, b| b.name.cmp(&a.name));

        if self.entries.is_empty() {
            self.selected_idx = None;
            self.cached_path = None;
            self.has_valid_preview = false;
        } else if let Some(prev) = prev_selected {
            self.selected_idx = self
                .entries
                .iter()
                .position(|e| e.path == prev)
                .or(Some(0));
        } else {
            self.selected_idx = Some(0);
        }
    }

    pub fn render_button(&mut self, ui: &mut egui::Ui) {
        if ui
            .selectable_label(self.open, "🖼 Gallery")
            .on_hover_text("Browse saved PNG screenshots")
            .clicked()
        {
            self.open = !self.open;
            if self.open {
                self.refresh();
            }
        }
    }

    pub fn render_window(&mut self, ctx: &egui::Context) {
        if !self.open {
            return;
        }

        let mut is_open = self.open;
        let mut refresh_needed = false;
        let mut delete_target: Option<PathBuf> = None;

        egui::Window::new("🖼 Screenshot Gallery")
            .open(&mut is_open)
            .default_size(egui::vec2(680.0_f32, 430.0_f32))
            .resizable(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui.button("🔄 Refresh").clicked() {
                        refresh_needed = true;
                    }
                    if ui.button("📂 Open Folder").clicked() {
                        let dir = Self::screenshots_dir();
                        let _ = fs::create_dir_all(&dir);
                        let _ = Command::new("explorer").arg(dir).spawn();
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(format!("{} screenshots", self.entries.len()));
                    });
                });

                ui.separator();

                if self.entries.is_empty() {
                    ui.centered_and_justified(|ui| {
                        ui.label(
                            "No screenshots yet. Press 📷 or F12 during gameplay to capture one!",
                        );
                    });
                    return;
                }

                ui.columns(2, |cols| {
                    cols[0].heading("Captures");
                    cols[0].add_space(4.0_f32);
                    egui::ScrollArea::vertical()
                        .id_salt("gallery_list_scroll")
                        .max_height(330.0_f32)
                        .show(&mut cols[0], |ui| {
                            for (idx, entry) in self.entries.iter().enumerate() {
                                let selected = self.selected_idx == Some(idx);
                                if ui.selectable_label(selected, &entry.name).clicked() {
                                    self.selected_idx = Some(idx);
                                }
                            }
                        });

                    if let Some(idx) = self.selected_idx {
                        if let Some(entry) = self.entries.get(idx) {
                            let path = entry.path.clone();
                            let name = entry.name.clone();
                            self.ensure_preview_loaded(ctx, &path);

                            cols[1].horizontal(|ui| {
                                ui.strong(&name);
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),

                                    |ui| {
                                        if ui.button("🗑 Delete").clicked() {
                                            delete_target = Some(path.clone());
                                        }
                                    },
                                );
                            });

                            let (w, h) = self.cached_size;
                            if w > 0 && h > 0 {
                                cols[1].label(
                                    egui::RichText::new(format!("Resolution: {}x{}", w, h))
                                        .small()
                                        .weak(),
                                );
                            }

                            cols[1].add_space(6.0_f32);
                            if self.has_valid_preview {
                                if let Some(tex) = &self.cached_texture {
                                    let avail = cols[1].available_size();
                                    let aspect = (w.max(1) as f32) / (h.max(1) as f32);
                                    let mut disp_w = avail.x.min(320.0_f32);
                                    let mut disp_h = disp_w / aspect;
                                    if disp_h > 250.0_f32 {
                                        disp_h = 250.0_f32;
                                        disp_w = disp_h * aspect;
                                    }
                                    cols[1].image((tex.id(), egui::vec2(disp_w, disp_h)));
                                }
                            }
                        }
                    }
                });
            });

        if let Some(path) = delete_target {
            let _ = fs::remove_file(&path);
            self.cached_path = None;
            refresh_needed = true;
        }
        if refresh_needed {
            self.refresh();
        }
        self.open = is_open;
    }

    fn ensure_preview_loaded(&mut self, ctx: &egui::Context, path: &Path) {
        if self.cached_path.as_deref() == Some(path) && self.has_valid_preview {
            return;
        }

        self.cached_path = Some(path.to_path_buf());
        self.has_valid_preview = false;
        self.cached_size = (0, 0);

        if let Some((w, h, color_image)) = decode_png_to_egui(path) {
            self.cached_size = (w, h);
            self.has_valid_preview = true;
            if let Some(tex) = &mut self.cached_texture {
                tex.set(color_image, egui::TextureOptions::NEAREST);
            } else {
                let tex = ctx.load_texture(
                    "rustbox_gallery_preview",
                    color_image,
                    egui::TextureOptions::NEAREST,
                );
                self.cached_texture = Some(tex);
            }
        }
    }
}

fn decode_png_to_egui(path: &Path) -> Option<(usize, usize, egui::ColorImage)> {
    let file = File::open(path).ok()?;
    let decoder = png::Decoder::new(BufReader::new(file));
    let mut reader = decoder.read_info().ok()?;
    let mut buf = vec![0; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).ok()?;
    let bytes = &buf[..info.buffer_size()];
    let w = info.width as usize;
    let h = info.height as usize;

    let color_image = match info.color_type {
        png::ColorType::Rgb => egui::ColorImage::from_rgb([w, h], bytes),
        png::ColorType::Rgba => egui::ColorImage::from_rgba_unmultiplied([w, h], bytes),
        _ => return None,
    };

    Some((w, h, color_image))
}
