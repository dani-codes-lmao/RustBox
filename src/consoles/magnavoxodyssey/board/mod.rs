pub mod logic;
pub mod spots;
pub mod video;

use crate::consoles::magnavoxodyssey::board::logic::DtlLogicState;
use crate::consoles::magnavoxodyssey::board::spots::{SCREEN_H, SCREEN_W};
use crate::consoles::magnavoxodyssey::board::video::render_composite_frame;
use crate::consoles::magnavoxodyssey::cards::presets::{JumperCardConfig, OFFICIAL_CARDS};
use crate::consoles::magnavoxodyssey::controls::OdysseyControls;
use crate::state_codec::{StateReader, StateWriter};

pub const FRAME_PIXELS: usize = SCREEN_W * SCREEN_H;

pub struct OdysseyBoard {
    pub card: JumperCardConfig,
    pub logic: DtlLogicState,
    pub frame_buffer: Vec<u32>,
}

impl Default for OdysseyBoard {
    fn default() -> Self {
        Self::new()
    }
}

impl OdysseyBoard {
    pub fn new() -> Self {
        let card = OFFICIAL_CARDS[0];
        let logic = DtlLogicState::new(&card);
        let mut board = Self {
            card,
            logic,
            frame_buffer: vec![0x101216; FRAME_PIXELS],
        };
        render_composite_frame(&board.logic, &board.card, true, &mut board.frame_buffer);
        board
    }

    pub fn insert_card(&mut self, card: JumperCardConfig) {
        self.card = card;
        self.logic.apply_card_layout(&self.card);
        render_composite_frame(&self.logic, &self.card, true, &mut self.frame_buffer);
    }

    pub fn tick(&mut self, ctrl: &OdysseyControls) {
        self.logic.step_frame(&self.card, ctrl);
        render_composite_frame(
            &self.logic,
            &self.card,
            ctrl.overlay_enabled,
            &mut self.frame_buffer,
        );
    }

    pub fn save_state(&self, w: &mut StateWriter) {
        w.write_u8(self.card.card_number);
        w.write_u32(self.logic.p1.x.to_bits());
        w.write_u32(self.logic.p1.y.to_bits());
        w.write_bool(self.logic.p1.visible);
        w.write_u32(self.logic.p2.x.to_bits());
        w.write_u32(self.logic.p2.y.to_bits());
        w.write_bool(self.logic.p2.visible);
        w.write_u32(self.logic.ball.x.to_bits());
        w.write_u32(self.logic.ball.y.to_bits());
        w.write_bool(self.logic.ball.visible);
        w.write_u32(self.logic.ball_vx.to_bits());
        w.write_u32(self.logic.ball_vy.to_bits());
        w.write_u32(self.logic.english_voltage.to_bits());
        w.write_bool(self.logic.ball_in_play);
        w.write_bool(self.logic.p1_serves_next);
        w.write_u8(self.logic.score_p1);
        w.write_u8(self.logic.score_p2);
        w.write_u16(self.logic.round_pause_frames);
        w.write_bool(self.logic.match_over_reset);
    }

    pub fn load_state(&mut self, r: &mut StateReader<'_>) -> bool {
        let (
            Some(card_num),
            Some(p1x),
            Some(p1y),
            Some(p1v),
            Some(p2x),
            Some(p2y),
            Some(p2v),
            Some(bx),
            Some(by),
            Some(bv),
            Some(bvx),
            Some(bvy),
            Some(eng),
            Some(in_play),
            Some(p1_serves),
            Some(score_p1),
            Some(score_p2),
            Some(pause_frames),
            Some(match_over),
        ) = (
            r.read_u8(),
            r.read_u32(),
            r.read_u32(),
            r.read_bool(),
            r.read_u32(),
            r.read_u32(),
            r.read_bool(),
            r.read_u32(),
            r.read_u32(),
            r.read_bool(),
            r.read_u32(),
            r.read_u32(),
            r.read_u32(),
            r.read_bool(),
            r.read_bool(),
            r.read_u8(),
            r.read_u8(),
            r.read_u16(),
            r.read_bool(),
        )
        else {
            return false;
        };

        if (1..=12).contains(&card_num) {
            self.card = OFFICIAL_CARDS[(card_num - 1) as usize];
        }
        self.logic.p1.x = f32::from_bits(p1x);
        self.logic.p1.y = f32::from_bits(p1y);
        self.logic.p1.visible = p1v;
        self.logic.p2.x = f32::from_bits(p2x);
        self.logic.p2.y = f32::from_bits(p2y);
        self.logic.p2.visible = p2v;
        self.logic.ball.x = f32::from_bits(bx);
        self.logic.ball.y = f32::from_bits(by);
        self.logic.ball.visible = bv;
        self.logic.ball_vx = f32::from_bits(bvx);
        self.logic.ball_vy = f32::from_bits(bvy);
        self.logic.english_voltage = f32::from_bits(eng);
        self.logic.ball_in_play = in_play;
        self.logic.p1_serves_next = p1_serves;
        self.logic.score_p1 = score_p1;
        self.logic.score_p2 = score_p2;
        self.logic.round_pause_frames = pause_frames;
        self.logic.match_over_reset = match_over;
        render_composite_frame(&self.logic, &self.card, true, &mut self.frame_buffer);
        true
    }
}
