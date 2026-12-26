use eframe::egui;

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub enum ScreenFilter {
    None,
    LcdGrid,
    CrtScanlines,
}

impl ScreenFilter {
    pub const ALL: [ScreenFilter; 3] = [
        ScreenFilter::None,
        ScreenFilter::LcdGrid,
        ScreenFilter::CrtScanlines,
    ];

    pub fn id(&self) -> &'static str {
        match self {
            ScreenFilter::None => "none",
            ScreenFilter::LcdGrid => "lcd_grid",
            ScreenFilter::CrtScanlines => "crt_scanlines",
        }
    }

    pub fn from_id(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "lcd_grid" | "lcd" => ScreenFilter::LcdGrid,
            "crt_scanlines" | "crt" | "scanlines" => ScreenFilter::CrtScanlines,
            _ => ScreenFilter::None,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ScreenFilter::None => "Off (Raw Pixels)",
            ScreenFilter::LcdGrid => "Handheld LCD Grid",
            ScreenFilter::CrtScanlines => "CRT Scanlines",
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            ScreenFilter::None => "Off",
            ScreenFilter::LcdGrid => "LCD Grid",
            ScreenFilter::CrtScanlines => "CRT",
        }
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub struct DisplayOptions {
    pub integer_scaling: bool,
    pub filter: ScreenFilter,
}

impl Default for DisplayOptions {
    fn default() -> Self {
        Self {
            integer_scaling: false,
            filter: ScreenFilter::None,
        }
    }
}

impl DisplayOptions {
    pub fn compute_display_size(
        &self,
        available: egui::Vec2,
        resolution: (usize, usize),
    ) -> egui::Vec2 {
        let width = resolution.0.max(1) as f32;
        let height = resolution.1.max(1) as f32;

        if self.integer_scaling {
            let max_scale_x = (available.x / width).floor();
            let max_scale_y = (available.y / height).floor();
            let scale = max_scale_x.min(max_scale_y).max(1.0);
            egui::vec2(width * scale, height * scale)
        } else {
            let aspect = width / height;
            let mut display_w = available.x;
            let mut display_h = display_w / aspect;
            if display_h > available.y {
                display_h = available.y;
                display_w = display_h * aspect;
            }
            egui::vec2(display_w, display_h)
        }
    }

    pub fn render_menu_items(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        if ui
            .checkbox(&mut self.integer_scaling, "Integer Scaling")
            .on_hover_text("Scale display by exact whole-number multiples for crisp pixels")
            .changed()
        {
            changed = true;
        }

        ui.menu_button(
            format!("Screen Filter: {}", self.filter.short_label()),

            |ui| {
                for filter in ScreenFilter::ALL {
                    let selected = self.filter == filter;
                    if ui.selectable_label(selected, filter.label()).clicked() {
                        if !selected {
                            self.filter = filter;
                            changed = true;
                        }
                        ui.close_menu();
                    }
                }
            },
        );

        changed
    }

    pub fn render_overlay(
        &self,
        painter: &egui::Painter,
        rect: egui::Rect,
        resolution: (usize, usize),
    ) {
        if self.filter == ScreenFilter::None {
            return;
        }

        let cols = resolution.0.max(1);
        let rows = resolution.1.max(1);
        let cell_w = rect.width() / (cols as f32);
        let cell_h = rect.height() / (rows as f32);

        match self.filter {
            ScreenFilter::None => {}
            ScreenFilter::LcdGrid => {
                if cell_w < 2.5 || cell_h < 2.5 {
                    return;
                }
                let alpha = if cell_w >= 5.0 { 58 } else { 36 };
                let grid_color = egui::Color32::from_rgba_unmultiplied(0, 0, 0, alpha);
                let stroke = egui::Stroke::new(1.0, grid_color);

                for c in 1..cols {
                    let x = rect.left() + (c as f32) * cell_w;
                    painter.line_segment(
                        [egui::pos2(x, rect.top()), egui::pos2(x, rect.bottom())],
                        stroke,
                    );
                }

                for r in 1..rows {
                    let y = rect.top() + (r as f32) * cell_h;
                    painter.line_segment(
                        [egui::pos2(rect.left(), y), egui::pos2(rect.right(), y)],
                        stroke,
                    );
                }
            }
            ScreenFilter::CrtScanlines => {
                if cell_h < 2.0 {
                    return;
                }
                let band_h = (cell_h * 0.45).max(1.0);
                let scan_color = egui::Color32::from_rgba_unmultiplied(0, 0, 0, 82);

                for r in 0..rows {
                    let y_top = rect.top() + (r as f32) * cell_h + (cell_h - band_h);
                    let scan_rect = egui::Rect::from_min_max(
                        egui::pos2(rect.left(), y_top),
                        egui::pos2(rect.right(), (y_top + band_h).min(rect.bottom())),
                    );
                    painter.rect_filled(scan_rect, 0.0, scan_color);
                }
            }
        }
    }
}
