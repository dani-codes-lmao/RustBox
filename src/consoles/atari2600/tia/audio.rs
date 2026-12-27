use crate::state_codec::{StateReader, StateWriter};

const TIA_AUDIO_CLOCK_HZ: f64 = 31_400.0_f64;

struct TiaChannel {
    audc: u8,
    audf: u8,
    audv: u8,
    div_counter: u8,
    poly4: u8,
    poly5: u8,
    poly9: u16,
    output_bit: bool,
}

impl TiaChannel {
    fn new() -> Self {
        Self {
            audc: 0,
            audf: 0,
            audv: 0,
            div_counter: 0,
            poly4: 0x0F,
            poly5: 0x1F,
            poly9: 0x01FF,
            output_bit: false,
        }
    }

    fn reset(&mut self) {
        *self = Self::new();
    }

    fn clock_poly4(&mut self) -> bool {
        let feedback = ((self.poly4 & 0x01) ^ ((self.poly4 >> 1) & 0x01)) != 0;
        self.poly4 = (self.poly4 >> 1) | (if feedback { 0x08 } else { 0x00 });
        (self.poly4 & 0x01) != 0
    }

    fn clock_poly5(&mut self) -> bool {
        let feedback = ((self.poly5 & 0x01) ^ ((self.poly5 >> 2) & 0x01)) != 0;
        self.poly5 = (self.poly5 >> 1) | (if feedback { 0x10 } else { 0x00 });
        (self.poly5 & 0x01) != 0
    }

    fn clock_poly9(&mut self) -> bool {
        let feedback = ((self.poly9 & 0x01) ^ ((self.poly9 >> 4) & 0x01)) != 0;
        self.poly9 = (self.poly9 >> 1) | (if feedback { 0x0100 } else { 0x0000 });
        (self.poly9 & 0x01) != 0
    }

    fn tick_31khz(&mut self) {
        if self.div_counter > 0 {
            self.div_counter -= 1;
            return;
        }
        self.div_counter = self.audf & 0x1F;

        match self.audc & 0x0F {
            0x00 | 0x0B => self.output_bit = true,
            0x01 => self.output_bit = self.clock_poly4(),
            0x02 => {
                if self.clock_poly5() && (self.poly5 & 0x0F) == 0x0F {
                    self.output_bit = self.clock_poly4();
                }
            }
            0x03 => {
                if self.clock_poly5() {
                    self.output_bit = self.clock_poly4();
                }
            }
            0x04 | 0x05 => self.output_bit = !self.output_bit,
            0x06 | 0x0A => {
                if self.clock_poly5() {
                    self.output_bit = !self.output_bit;
                }
            }
            0x07 | 0x09 => self.output_bit = self.clock_poly5(),
            0x08 => self.output_bit = self.clock_poly9(),
            0x0C | 0x0D => self.output_bit = !self.output_bit,
            0x0E => {
                if self.clock_poly5() {
                    self.output_bit = !self.output_bit;
                }
            }
            _ => {
                if self.clock_poly5() {
                    self.output_bit = self.clock_poly4();
                }
            }
        }
    }

    #[inline]
    fn sample(&self) -> f32 {
        if self.audv == 0 || !self.output_bit {
            0.0_f32
        } else {
            (self.audv as f32) / 15.0_f32
        }
    }
}

pub struct TiaAudio {
    ch: [TiaChannel; 2],
    clock_accum: f64,
    sample_accum: f64,
    ring: Vec<f32>,
}

impl Default for TiaAudio {
    fn default() -> Self {
        Self::new()
    }
}

impl TiaAudio {
    pub fn new() -> Self {
        Self {
            ch: [TiaChannel::new(), TiaChannel::new()],
            clock_accum: 0.0_f64,
            sample_accum: 0.0_f64,
            ring: Vec::with_capacity(4096),
        }
    }

    pub fn reset(&mut self) {
        self.ch[0].reset();
        self.ch[1].reset();
        self.clock_accum = 0.0_f64;
        self.sample_accum = 0.0_f64;
        self.ring.clear();
    }

    pub fn write_audc(&mut self, idx: usize, val: u8) {
        self.ch[idx].audc = val & 0x0F;
    }

    pub fn write_audf(&mut self, idx: usize, val: u8) {
        self.ch[idx].audf = val & 0x1F;
    }

    pub fn write_audv(&mut self, idx: usize, val: u8) {
        self.ch[idx].audv = val & 0x0F;
    }

    pub fn is_active(&self) -> bool {
        self.ch[0].audv > 0 || self.ch[1].audv > 0
    }

    pub fn step_color_clocks(&mut self, color_clocks: u32) {
        // 114 color clocks = 1 TIA 31.4 kHz audio tick
        self.clock_accum += color_clocks as f64;
        while self.clock_accum >= 114.0_f64 {
            self.clock_accum -= 114.0_f64;
            self.ch[0].tick_31khz();
            self.ch[1].tick_31khz();

            // Buffer mono-to-stereo normalized sample at 31.4 kHz for resampling
            let s0 = self.ch[0].sample();
            let s1 = self.ch[1].sample();
            let mixed = (s0 + s1) * 0.35_f32;
            if self.ring.len() < 16_384 {
                self.ring.push(mixed);
            }
        }
    }

    pub fn drain_stereo(&mut self, sample_rate: u32, out: &mut Vec<f32>) {
        if self.ring.is_empty() || sample_rate == 0 {
            self.ring.clear();
            return;
        }
        let target_rate = sample_rate as f64;
        let step = TIA_AUDIO_CLOCK_HZ / target_rate;
        let available = self.ring.len();
        let mut idx = self.sample_accum;

        while (idx as usize) < available {
            let s = self.ring[idx as usize];
            // Slight stereo width between channel 0 and channel 1
            out.push(s);
            out.push(s);
            idx += step;
        }

        self.sample_accum = idx - (available as f64);
        if self.sample_accum < 0.0_f64 {
            self.sample_accum = 0.0_f64;
        }
        self.ring.clear();
    }

    pub fn save_state(&self, w: &mut StateWriter) {
        for c in &self.ch {
            w.write_u8(c.audc);
            w.write_u8(c.audf);
            w.write_u8(c.audv);
            w.write_u8(c.div_counter);
            w.write_u8(c.poly4);
            w.write_u8(c.poly5);
            w.write_u16(c.poly9);
            w.write_bool(c.output_bit);
        }
    }

    pub fn load_state(&mut self, r: &mut StateReader<'_>) -> bool {
        for c in &mut self.ch {
            let (
                Some(audc),
                Some(audf),
                Some(audv),
                Some(div_counter),
                Some(poly4),
                Some(poly5),
                Some(poly9),
                Some(output_bit),
            ) = (
                r.read_u8(),
                r.read_u8(),
                r.read_u8(),
                r.read_u8(),
                r.read_u8(),
                r.read_u8(),
                r.read_u16(),
                r.read_bool(),
            )
            else {
                return false;
            };
            c.audc = audc & 0x0F;
            c.audf = audf & 0x1F;
            c.audv = audv & 0x0F;
            c.div_counter = div_counter;
            c.poly4 = poly4;
            c.poly5 = poly5;
            c.poly9 = poly9;
            c.output_bit = output_bit;
        }
        self.ring.clear();
        true
    }
}
