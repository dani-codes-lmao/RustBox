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
pub enum ScaleFactor {
    Auto,
    X1,
    X2,
    X3,
    X4,
    X5,
    X6,
}

impl ScaleFactor {
    pub const ALL: [ScaleFactor; 7] = [
        ScaleFactor::Auto,
        ScaleFactor::X1,
        ScaleFactor::X2,
        ScaleFactor::X3,
        ScaleFactor::X4,
        ScaleFactor::X5,
        ScaleFactor::X6,
    ];

    pub fn id(&self) -> &'static str {
        match self {
            ScaleFactor::Auto => "auto",
            ScaleFactor::X1 => "1x",
            ScaleFactor::X2 => "2x",
            ScaleFactor::X3 => "3x",
            ScaleFactor::X4 => "4x",
            ScaleFactor::X5 => "5x",
            ScaleFactor::X6 => "6x",
        }
    }

    pub fn from_id(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "1x" | "1" => ScaleFactor::X1,
            "2x" | "2" => ScaleFactor::X2,
            "3x" | "3" => ScaleFactor::X3,
            "4x" | "4" => ScaleFactor::X4,
            "5x" | "5" => ScaleFactor::X5,
            "6x" | "6" => ScaleFactor::X6,
            _ => ScaleFactor::Auto,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ScaleFactor::Auto => "Auto (Fit Window)",
            ScaleFactor::X1 => "1x Native",
            ScaleFactor::X2 => "2x",
            ScaleFactor::X3 => "3x",
            ScaleFactor::X4 => "4x",
            ScaleFactor::X5 => "5x",
            ScaleFactor::X6 => "6x",
        }
    }

    pub fn short_label(&self) -> &'static str {
        match self {
            ScaleFactor::Auto => "Auto",
            ScaleFactor::X1 => "1x",
            ScaleFactor::X2 => "2x",
            ScaleFactor::X3 => "3x",
            ScaleFactor::X4 => "4x",
            ScaleFactor::X5 => "5x",
            ScaleFactor::X6 => "6x",
        }
    }

    pub fn multiplier(&self) -> Option<f32> {
        match self {
            ScaleFactor::Auto => None,
            ScaleFactor::X1 => Some(1.0),
            ScaleFactor::X2 => Some(2.0),
            ScaleFactor::X3 => Some(3.0),
            ScaleFactor::X4 => Some(4.0),
            ScaleFactor::X5 => Some(5.0),
            ScaleFactor::X6 => Some(6.0),
        }
    }
}

#[derive(PartialEq, Eq, Clone, Copy, Debug)]
pub struct DisplayOptions {
    pub integer_scaling: bool,
    pub scale_factor: ScaleFactor,
    pub filter: ScreenFilter,
}

impl Default for DisplayOptions {
    fn default() -> Self {
        Self {
            integer_scaling: false,
            scale_factor: ScaleFactor::Auto,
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
        let avail_w = available.x.max(width);
        let avail_h = available.y.max(height);

        let max_int_scale = (avail_w / width).floor().min((avail_h / height).floor()).max(1.0);

        if let Some(requested) = self.scale_factor.multiplier() {
            let clamped = requested.min(max_int_scale).max(1.0);
            return egui::vec2(width * clamped, height * clamped);
        }

        if self.integer_scaling {
            egui::vec2(width * max_int_scale, height * max_int_scale)
        } else {
            let aspect = width / height;
            let mut display_w = avail_w;
            let mut display_h = display_w / aspect;
            if display_h > avail_h {
                display_h = avail_h;
                display_w = display_h * aspect;
            }
            egui::vec2(display_w, display_h)
        }
    }

    pub fn format_scaled_resolution(
        &self,
        available: egui::Vec2,
        resolution: (usize, usize),
    ) -> String {
        let size = self.compute_display_size(available, resolution);
        let out_w = size.x.round() as usize;
        let out_h = size.y.round() as usize;
        let base_w = resolution.0.max(1) as f32;
        let scale = size.x / base_w;

        if (scale - scale.round()).abs() < 0.01 {
            format!("{}x{} ({}x)", out_w, out_h, scale.round() as usize)
        } else {
            format!("{}x{} ({:.2}x)", out_w, out_h, scale)
        }
    }

    pub fn render_menu_items(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;

        ui.menu_button(
            format!("Display Scale: {}", self.scale_factor.short_label()),

            |ui| {
                for scale in ScaleFactor::ALL {
                    let selected = self.scale_factor == scale;
                    if ui.selectable_label(selected, scale.label()).clicked() {
                        if !selected {
                            self.scale_factor = scale;
                            changed = true;
                        }
                        ui.close_menu();
                    }
                }
            },
        );

        ui.add_enabled_ui(self.scale_factor == ScaleFactor::Auto, |ui| {
            if ui
                .checkbox(&mut self.integer_scaling, "Integer Scaling")
                .on_hover_text("Scale Auto fit by exact whole-number multiples")
                .changed()
            {
                changed = true;
            }
        });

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
