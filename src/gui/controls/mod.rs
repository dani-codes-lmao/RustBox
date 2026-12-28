mod editor;
pub mod storage;

use super::ConsoleType;
use eframe::egui;

pub use editor::render_controls_window;

pub const GB_ACTION_LABELS: [&str; 8] = [
    "D-Pad Up",
    "D-Pad Down",
    "D-Pad Left",
    "D-Pad Right",
    "A Button",
    "B Button",
    "Select",
    "Start",
];

pub const CHIP8_KEYPAD_ORDER: [usize; 16] = [
    0x1, 0x2, 0x3, 0xC,
    0x4, 0x5, 0x6, 0xD,
    0x7, 0x8, 0x9, 0xE,
    0xA, 0x0, 0xB, 0xF,
];

pub const CHIP8_KEY_NAMES: [&str; 16] = [
    "0", "1", "2", "3", "4", "5", "6", "7",
    "8", "9", "A", "B", "C", "D", "E", "F",
];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BindingTarget {
    Gb(usize),
    Chip8(usize),
}

pub struct ControlConfig {
    pub gb: [egui::Key; 8],
    pub chip8: [egui::Key; 16],
    pub listening_for: Option<BindingTarget>,
}

impl ControlConfig {
    pub fn default_gb() -> [egui::Key; 8] {
        [
            egui::Key::W,
            egui::Key::S,
            egui::Key::A,
            egui::Key::D,
            egui::Key::X,
            egui::Key::Z,
            egui::Key::F,
            egui::Key::R,
        ]
    }

    pub fn default_chip8() -> [egui::Key; 16] {
        [
            egui::Key::X,
            egui::Key::Num1,
            egui::Key::Num2,
            egui::Key::Num3,
            egui::Key::Q,
            egui::Key::W,
            egui::Key::E,
            egui::Key::A,
            egui::Key::S,
            egui::Key::D,
            egui::Key::Z,
            egui::Key::C,
            egui::Key::Num4,
            egui::Key::R,
            egui::Key::F,
            egui::Key::V,
        ]
    }

    pub fn load() -> Self {
        let mut cfg = Self {
            gb: Self::default_gb(),
            chip8: Self::default_chip8(),
            listening_for: None,
        };
        storage::load_from_disk(&mut cfg);
        cfg
    }

    pub fn save(&self) {
        storage::save_to_disk(self);
    }

    pub fn reset_defaults(&mut self) {
        self.gb = Self::default_gb();
        self.chip8 = Self::default_chip8();
        self.listening_for = None;
        self.save();
    }

    pub fn is_capturing(&self) -> bool {
        self.listening_for.is_some()
    }
}

pub fn poll_keys(
    ctx: &egui::Context,
    selected_console: ConsoleType,
    config: &ControlConfig,
) -> [bool; 16] {
    if config.is_capturing() {
        return [false; 16];
    }

    ctx.input(|i| match selected_console {
        ConsoleType::Chip8 => {
            let mut keys = [false; 16];
            for idx in 0..16 {
                keys[idx] = i.key_down(config.chip8[idx]);
            }
            keys
        }
        ConsoleType::GameBoy
        | ConsoleType::GameBoyColor
        | ConsoleType::Nes
        | ConsoleType::Atari2600
        | ConsoleType::MagnavoxOdyssey => {
            let mut keys = [false; 16];
            keys[5] = i.key_down(config.gb[0]);
            keys[8] = i.key_down(config.gb[1]);
            keys[7] = i.key_down(config.gb[2]);
            keys[9] = i.key_down(config.gb[3]);
            keys[0] = i.key_down(config.gb[4]);
            keys[10] = i.key_down(config.gb[5]);
            keys[14] = i.key_down(config.gb[6]);
            keys[13] = i.key_down(config.gb[7]);
            keys
        }
    })
}
