use super::controls::render_controls_window;
use super::fpscap::{render_fps_hud, FpsCap};
use eframe::egui;

#[derive(PartialEq, Clone, Copy)]
pub enum GbPalette {
    ClassicGreen,
    PocketGray,
    CrispBW,
    AmberCrt,
}

impl GbPalette {
    pub fn label(&self) -> &'static str {
        match self {
            GbPalette::ClassicGreen => "Classic Green (DMG)",
            GbPalette::PocketGray => "Pocket Gray",
            GbPalette::CrispBW => "Crisp White & Black",
            GbPalette::AmberCrt => "Amber CRT",
        }
    }

    pub fn colors(&self) -> [u32; 4] {
        match self {
            GbPalette::ClassicGreen => [0x9BBC0F, 0x8BAC0F, 0x306230, 0x0F380F],
            GbPalette::PocketGray => [0xE8E8E8, 0xA0A0A0, 0x585858, 0x181818],
            GbPalette::CrispBW => [0xFFFFFF, 0xAAAAAA, 0x555555, 0x000000],
            GbPalette::AmberCrt => [0xFFB000, 0xCC8400, 0x7A4900, 0x261400],
        }
    }
}

pub struct Settings {
    pub show_fps: bool,
    pub show_controls: bool,
    pub fps_cap: FpsCap,
    pub gb_palette: GbPalette,
}

impl Settings {
    pub fn new() -> Self {
        Self {
            show_fps: false,
            show_controls: false,
            fps_cap: FpsCap::Fps60,
            gb_palette: GbPalette::ClassicGreen,
        }
    }

    pub fn render_menu(&mut self, ui: &mut egui::Ui) -> bool {
        let mut palette_changed = false;

        ui.menu_button("⚙ Settings", |ui| {
            ui.set_min_width(190.0);
            ui.checkbox(&mut self.show_fps, "Show Game FPS");
            ui.checkbox(&mut self.show_controls, "Controls Guide");
            ui.separator();

            self.fps_cap.render_submenu(ui);

            ui.menu_button(format!("GB Palette: {}", self.gb_palette.label()), |ui| {
                let palettes = [
                    GbPalette::ClassicGreen,
                    GbPalette::PocketGray,
                    GbPalette::CrispBW,
                    GbPalette::AmberCrt,
                ];
                for pal in palettes {
                    if ui
                        .selectable_label(self.gb_palette == pal, pal.label())
                        .clicked()
                    {
                        self.gb_palette = pal;
                        palette_changed = true;
                        ui.close_menu();
                    }
                }
            });
        });

        palette_changed
    }

    pub fn render_overlays(&mut self, ctx: &egui::Context, game_fps: f32) {
        render_fps_hud(ctx, self.show_fps, game_fps);
        render_controls_window(ctx, &mut self.show_controls);
    }
}
