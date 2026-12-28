pub mod board;
pub mod cards;
pub mod controls;

use crate::consoles::magnavoxodyssey::board::spots::{SCREEN_H, SCREEN_W};
use crate::consoles::magnavoxodyssey::board::OdysseyBoard;
use crate::consoles::magnavoxodyssey::cards::parse_card_rom;
use crate::consoles::magnavoxodyssey::controls::OdysseyControls;
use crate::core::Console;
use crate::state_codec::{StateReader, StateWriter};

const ODYSSEY_STATE_MAGIC: &[u8; 8] = b"RBX_ODY1";

pub struct MagnavoxOdyssey {
    board: OdysseyBoard,
    controls: OdysseyControls,
}

impl Default for MagnavoxOdyssey {
    fn default() -> Self {
        Self::new()
    }
}

impl MagnavoxOdyssey {
    pub fn new() -> Self {
        Self {
            board: OdysseyBoard::new(),
            controls: OdysseyControls::new(),
        }
    }
}

impl Console for MagnavoxOdyssey {
    fn name(&self) -> &'static str {
        "Magnavox Odyssey"
    }

    fn tick_frame(&mut self) {
        self.board.tick(&self.controls);
    }

    fn get_frame_buffer(&self) -> &[u32] {
        &self.board.frame_buffer
    }

    fn resolution(&self) -> (usize, usize) {
        (SCREEN_W, SCREEN_H)
    }

    fn set_keys(&mut self, keys: &[bool; 16]) {
        self.controls.update_from_keys(keys);
    }

    fn load_rom(&mut self, data: &[u8]) {
        let card = parse_card_rom(data);
        self.board.insert_card(card);
    }

    fn save_state(&self) -> Option<Vec<u8>> {
        let mut w = StateWriter::new(ODYSSEY_STATE_MAGIC);
        self.board.save_state(&mut w);
        w.write_bool(self.controls.overlay_enabled);
        Some(w.into_bytes())
    }

    fn load_state(&mut self, data: &[u8]) -> bool {
        let Some(mut r) = StateReader::new(data, ODYSSEY_STATE_MAGIC) else {
            return false;
        };
        if !self.board.load_state(&mut r) {
            return false;
        }
        let Some(overlay_enabled) = r.read_bool() else {
            return false;
        };
        if !r.is_eof() {
            return false;
        }
        self.controls.overlay_enabled = overlay_enabled;
        true
    }
}
