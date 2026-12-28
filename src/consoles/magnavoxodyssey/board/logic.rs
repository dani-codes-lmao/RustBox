use crate::consoles::magnavoxodyssey::board::spots::{Spot, SCREEN_H, SCREEN_W};
use crate::consoles::magnavoxodyssey::cards::presets::JumperCardConfig;
use crate::consoles::magnavoxodyssey::controls::OdysseyControls;

pub struct DtlLogicState {
    pub p1: Spot,
    pub p2: Spot,
    pub ball: Spot,
    pub ball_vx: f32,
    pub ball_vy: f32,
    pub english_voltage: f32,
    pub ball_in_play: bool,
    pub p1_serves_next: bool,
    pub ai_phase: f32,
    pub score_p1: u8,
    pub score_p2: u8,
    pub round_pause_frames: u16,
    pub match_over_reset: bool,
}

impl DtlLogicState {
    pub fn new(card: &JumperCardConfig) -> Self {
        let mut s = Self {
            p1: Spot::new(56.0_f32, 120.0_f32, 5.0_f32, 14.0_f32, card.show_p1),
            p2: Spot::new(264.0_f32, 120.0_f32, 5.0_f32, 14.0_f32, card.show_p2),
            ball: Spot::new(160.0_f32, 120.0_f32, 4.0_f32, 4.0_f32, card.show_ball),
            ball_vx: 0.0_f32,
            ball_vy: 0.0_f32,
            english_voltage: 0.0_f32,
            ball_in_play: false,
            p1_serves_next: true,
            ai_phase: 0.0_f32,
            score_p1: 0,
            score_p2: 0,
            round_pause_frames: 0,
            match_over_reset: false,
        };
        s.apply_card_layout(card);
        s
    }

    pub fn apply_card_layout(&mut self, card: &JumperCardConfig) {
        self.p1 = Spot::new(56.0_f32, 120.0_f32, 5.0_f32, 14.0_f32, card.show_p1);
        self.p2 = Spot::new(264.0_f32, 120.0_f32, 5.0_f32, 14.0_f32, card.show_p2);
        self.ball = Spot::new(160.0_f32, 120.0_f32, 4.0_f32, 4.0_f32, card.show_ball);
        self.ball_vx = 0.0_f32;
        self.ball_vy = 0.0_f32;
        self.english_voltage = 0.0_f32;
        self.ball_in_play = false;
        self.p1_serves_next = true;
        self.score_p1 = 0;
        self.score_p2 = 0;
        self.round_pause_frames = 0;
        self.match_over_reset = false;
    }

    pub fn serve_ball(&mut self, card: &JumperCardConfig) {
        if self.match_over_reset {
            self.score_p1 = 0;
            self.score_p2 = 0;
            self.match_over_reset = false;
        }
        self.round_pause_frames = 0;
        self.p1.visible = card.show_p1;
        self.p2.visible = card.show_p2;
        self.ball.visible = card.show_ball;
        self.english_voltage = 0.0_f32;

        let speed = if card.ball_speed_x > 0.0_f32 {
            card.ball_speed_x
        } else {
            2.4_f32
        };

        if self.p1_serves_next {
            self.ball.x = self.p1.x + 12.0_f32;
            self.ball.y = self.p1.y;
            self.ball_vx = speed;
        } else {
            self.ball.x = self.p2.x - 12.0_f32;
            self.ball.y = self.p2.y;
            self.ball_vx = -speed;
        }
        self.ball_vy = 0.35_f32;
        self.ball_in_play = true;
    }

    pub fn step_frame(&mut self, card: &JumperCardConfig, ctrl: &OdysseyControls) {
        let move_speed = 2.8_f32;
        if ctrl.p1_up {
            self.p1.y -= move_speed;
        }
        if ctrl.p1_down {
            self.p1.y += move_speed;
        }
        if ctrl.p1_left {
            self.p1.x -= move_speed;
        }
        if ctrl.p1_right {
            self.p1.x += move_speed;
        }
        self.p1.clamp_to_screen();

        if card.wall_blocks_players && card.show_wall {
            let max_p1_x = card.wall_x - self.p1.half_w - 4.0_f32;
            if self.p1.x > max_p1_x {
                self.p1.x = max_p1_x;
            }
        }

        // Player 2 analog pot simulation when enabled by jumper card
        if card.auto_p2_ai && self.p2.visible {
            self.ai_phase += 0.045_f32;
            let target_y = if self.ball_in_play && card.ball_speed_x > 0.0_f32 {
                self.ball.y + (self.ai_phase.sin() * 8.0_f32)
            } else {
                120.0_f32 + (self.ai_phase.sin() * 68.0_f32)
            };
            let dy = target_y - self.p2.y;
            self.p2.y += dy.clamp(-card.p2_ai_speed, card.p2_ai_speed);
            self.p2.clamp_to_screen();
        }

        // English (curve) potentiometer voltage
        if card.english_active {
            if ctrl.english_up {
                self.english_voltage = (self.english_voltage - 0.14_f32).max(-2.6_f32);
            } else if ctrl.english_down {
                self.english_voltage = (self.english_voltage + 0.14_f32).min(2.6_f32);
            } else {
                self.english_voltage *= 0.94_f32;
            }
        }

        // Handle post-point score banner countdown & auto-start next round
        if self.round_pause_frames > 0 {
            self.round_pause_frames -= 1;
            if self.round_pause_frames == 0 || ctrl.p1_reset {
                self.serve_ball(card);
            }
            return;
        }

        if ctrl.p1_reset {
            self.serve_ball(card);
        }

        // Cat & Mouse / Haunted House direct player-to-player coincidence gate
        if card.extinguish_on_hit && !card.show_ball && self.p1.overlaps(&self.p2) {
            self.p2.visible = false;
        }

        // Touching the stationary ball with Player 1 immediately launches it
        if self.ball.visible && !self.ball_in_play && self.ball.overlaps(&self.p1) {
            let speed = if card.ball_speed_x > 0.0_f32 {
                card.ball_speed_x
            } else {
                2.4_f32
            };
            self.ball.x = self.p1.x + self.p1.half_w + self.ball.half_w + 1.0_f32;
            self.ball_vx = speed;
            let offset = (self.ball.y - self.p1.y) / self.p1.half_h;
            self.ball_vy = offset * 1.4_f32;
            self.ball_in_play = true;
            self.p1_serves_next = false;
        }

        if !self.ball.visible || !self.ball_in_play {
            return;
        }

        let prev_x = self.ball.x;
        self.ball.x += self.ball_vx;
        self.ball.y += self.ball_vy + self.english_voltage;

        // Top & bottom vertical reflection latches
        let top_bound = self.ball.half_h + 4.0_f32;
        let bot_bound = (SCREEN_H as f32) - self.ball.half_h - 4.0_f32;
        if self.ball.y < top_bound {
            self.ball.y = top_bound;
            self.ball_vy = self.ball_vy.abs();
            self.english_voltage = -self.english_voltage * 0.5_f32;
        } else if self.ball.y > bot_bound {
            self.ball.y = bot_bound;
            self.ball_vy = -self.ball_vy.abs();
            self.english_voltage = -self.english_voltage * 0.5_f32;
        }

        // Center wall / net coincidence gate
        if card.show_wall && card.wall_bounces_ball {
            let crossed_wall = (prev_x < card.wall_x && self.ball.x >= card.wall_x)
                || (prev_x > card.wall_x && self.ball.x <= card.wall_x);
            let in_gap = card.wall_gap_half_h > 0.0_f32
                && (self.ball.y - card.wall_gap_y).abs() <= card.wall_gap_half_h;
            if crossed_wall && !in_gap {
                self.ball_vx = -self.ball_vx;
                self.ball.x = if prev_x < card.wall_x {
                    card.wall_x - 3.0_f32
                } else {
                    card.wall_x + 3.0_f32
                };
            }
        }

        let hit_speed = if card.ball_speed_x > 0.0_f32 {
            card.ball_speed_x.abs()
        } else {
            2.4_f32
        };

        // Player 1 & Player 2 diode coincidence gates
        if self.ball_vx < 0.0_f32 && self.ball.overlaps(&self.p1) {
            if card.extinguish_on_hit {
                self.ball.visible = false;
                self.ball_in_play = false;
                return;
            }
            self.ball.x = self.p1.x + self.p1.half_w + self.ball.half_w + 1.0_f32;
            self.ball_vx = hit_speed;
            let offset = (self.ball.y - self.p1.y) / self.p1.half_h;
            self.ball_vy = offset * 1.4_f32;
            self.p1_serves_next = false;
        } else if self.ball_vx > 0.0_f32 && self.ball.overlaps(&self.p2) {
            if card.extinguish_on_hit {
                self.ball.visible = false;
                self.ball_in_play = false;
                return;
            }
            self.ball.x = self.p2.x - self.p2.half_w - self.ball.half_w - 1.0_f32;
            self.ball_vx = -hit_speed;
            let offset = (self.ball.y - self.p2.y) / self.p2.half_h;
            self.ball_vy = offset * 1.4_f32;
            self.p1_serves_next = true;
        }

        // Goal / out-of-bounds scoring (first to 3 points wins the set and starts a fresh 0-0 match)
        if self.ball.x < 0.0_f32 {
            self.ball.visible = false;
            self.ball_in_play = false;
            self.score_p2 = (self.score_p2 + 1).min(3);
            self.p1_serves_next = true;
            if self.score_p2 >= 3 {
                self.match_over_reset = true;
                self.round_pause_frames = 120;
            } else {
                self.round_pause_frames = 75;
            }
        } else if self.ball.x > (SCREEN_W as f32) {
            self.ball.visible = false;
            self.ball_in_play = false;
            self.score_p1 = (self.score_p1 + 1).min(3);
            self.p1_serves_next = false;
            if self.score_p1 >= 3 {
                self.match_over_reset = true;
                self.round_pause_frames = 120;
            } else {
                self.round_pause_frames = 75;
            }
        }
    }
}
