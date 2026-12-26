use eframe::egui;

#[derive(PartialEq, Clone, Copy)]
pub enum GbPalette {
    ClassicGreen,
    PocketGray,
    CrispBW,
    AmberCrt,
}

impl GbPalette {
    pub fn id(&self) -> &'static str {
        match self {
            GbPalette::ClassicGreen => "classic_green",
            GbPalette::PocketGray => "pocket_gray",
            GbPalette::CrispBW => "crisp_bw",
            GbPalette::AmberCrt => "amber_crt",
        }
    }

    pub fn from_id(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "pocket_gray" => GbPalette::PocketGray,
            "crisp_bw" => GbPalette::CrispBW,
            "amber_crt" => GbPalette::AmberCrt,
            _ => GbPalette::ClassicGreen,
        }
    }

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

    pub fn render_submenu(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.menu_button(format!("GB Palette: {}", self.label()), |ui| {
            let palettes = [
                GbPalette::ClassicGreen,
                GbPalette::PocketGray,
                GbPalette::CrispBW,
                GbPalette::AmberCrt,
            ];
            for pal in palettes {
                if ui.selectable_label(*self == pal, pal.label()).clicked() {
                    if *self != pal {
                        *self = pal;
                        changed = true;
                    }
                    ui.close_menu();
                }
            }
        });
        changed
    }
}

#[derive(PartialEq, Clone, Copy)]
pub enum Chip8Palette {
    ClassicBW,
    PhosphorGreen,
    AmberTerminal,
    CyberBlue,
}

impl Chip8Palette {
    pub fn id(&self) -> &'static str {
        match self {
            Chip8Palette::ClassicBW => "classic_bw",
            Chip8Palette::PhosphorGreen => "phosphor_green",
            Chip8Palette::AmberTerminal => "amber_terminal",
            Chip8Palette::CyberBlue => "cyber_blue",
        }
    }

    pub fn from_id(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "phosphor_green" => Chip8Palette::PhosphorGreen,
            "amber_terminal" => Chip8Palette::AmberTerminal,
            "cyber_blue" => Chip8Palette::CyberBlue,
            _ => Chip8Palette::ClassicBW,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Chip8Palette::ClassicBW => "Classic White & Black",
            Chip8Palette::PhosphorGreen => "Phosphor Green",
            Chip8Palette::AmberTerminal => "Amber Terminal",
            Chip8Palette::CyberBlue => "Cyber Blue",
        }
    }

    pub fn colors(&self) -> [u32; 4] {
        match self {
            Chip8Palette::ClassicBW => [0x000000, 0xFFFFFF, 0, 0],
            Chip8Palette::PhosphorGreen => [0x071A07, 0x33FF33, 0, 0],
            Chip8Palette::AmberTerminal => [0x1A0D00, 0xFFB000, 0, 0],
            Chip8Palette::CyberBlue => [0x061024, 0x38BDF8, 0, 0],
        }
    }

    pub fn render_submenu(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.menu_button(format!("CHIP-8 Theme: {}", self.label()), |ui| {
            let palettes = [
                Chip8Palette::ClassicBW,
                Chip8Palette::PhosphorGreen,
                Chip8Palette::AmberTerminal,
                Chip8Palette::CyberBlue,
            ];
            for pal in palettes {
                if ui.selectable_label(*self == pal, pal.label()).clicked() {
                    if *self != pal {
                        *self = pal;
                        changed = true;
                    }
                    ui.close_menu();
                }
            }
        });
        changed
    }
}
