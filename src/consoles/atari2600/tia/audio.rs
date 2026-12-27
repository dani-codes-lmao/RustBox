use crate::state_codec::{StateReader, StateWriter};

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
            poly9: 0x1FF,
            output_bit: false,
        }
    }

    fn clock(&mut self) {
        if self.div_counter > 0 {
            self.div_counter -= 1;
            return;
        }
        self.div_counter = self.audf & 0x1F;

        let c = self.audc & 0x0F;
        match c {
            0x00 | 0x0B => self.output_bit = true,
            0x04 | 0x05 => self.output_bit = !self.output_bit,
            0x0C | 0x0D => {
                if self.div_counter % 3 == 0 {
                    self.output_bit = !self.output_bit;
                }
            }
            0x01 | 0x02 | 0x03 | 0x06 | 0x07 | 0x0A | 0x0E | 0x0F => {
                let bit = ((self.poly4 >> 1) ^ self.poly4) & 1;
                self.poly4 = (self.poly4 >> 1) | (bit << 3);
                self.output_bit = (self.poly4 & 1) != 0;
            }
            0x08 => {
                let bit = ((self.poly9 >> 4) ^ self.poly9) & 1;
                self.poly9 = (self.poly9 >> 1) | (bit << 8);
                self.output_bit = (self.poly9 & 1) != 0;
            }
            0x09 => {
                let bit = ((self.poly5 >> 2) ^ self.poly5) & 1;
                self.poly5 = (self.poly5 >> 1) | (bit << 4);
                self.output_bit = (self.poly5 & 1) != 0;
            }
            _ => {}
        }
    }

    fn sample(&self) -> f32 {
        let vol = (self.audv & 0x0F) as f32 / 15.0_f32;
        if self.output_bit {
            vol * 0.35_f32
        } else {
            -vol * 0.35_f32
        }
    }
}

pub struct TiaAudio {
    ch0: TiaChannel,
    ch1: TiaChannel,
    clock_accum: f64,
    sample_accum: f64,
    pending_samples: Vec<f32>,
}

impl TiaAudio {
    pub fn new() -> Self {
        Self {
            ch0: TiaChannel::new(),
            ch1: TiaChannel::new(),
            clock_accum: 0.0,
            sample_accum: 0.0,
            pending_samples: Vec::with_capacity(2048),
        }
    }

    pub fn write_reg(&mut self, reg: u16, val: u8) {
        match reg {
            0x15 => self.ch0.audc = val & 0x0F,
            0x16 => self.ch1.audc = val & 0x0F,
            0x17 => self.ch0.audf = val & 0x1F,
            0x18 => self.ch1.audf = val & 0x1F,
            0x19 => self.ch0.audv = val & 0x0F,
            0x1A => self.ch1.audv = val & 0x0F,
            _ => {}
        }
    }

    pub fn step_color_clock(&mut self, sample_rate: u32) {
        self.clock_accum += 1.0;
        if self.clock_accum >= 114.0 {
            self.clock_accum -= 114.0;
            self.ch0.clock();
            self.ch1.clock();
        }

        let rate = sample_rate.max(8000) as f64;
        self.sample_accum += rate;
        if self.sample_accum >= 3_579_545.0 {
            self.sample_accum -= 3_579_545.0;
            let mix = (self.ch0.sample() + self.ch1.sample()) * 0.5_f32;
            self.pending_samples.push(mix);
            self.pending_samples.push(mix);
        }
    }

    pub fn drain_samples(&mut self, _sample_rate: u32, out: &mut Vec<f32>) {
        if !self.pending_samples.is_empty() {
            out.extend_from_slice(&self.pending_samples);
            self.pending_samples.clear();
        }
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_u8(self.ch0.audc);
        w.write_u8(self.ch0.audf);
        w.write_u8(self.ch0.audv);
        w.write_u8(self.ch1.audc);
        w.write_u8(self.ch1.audf);
        w.write_u8(self.ch1.audv);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.ch0.audc = r.read_u8()?;
        self.ch0.audf = r.read_u8()?;
        self.ch0.audv = r.read_u8()?;
        self.ch1.audc = r.read_u8()?;
        self.ch1.audf = r.read_u8()?;
        self.ch1.audv = r.read_u8()?;
        Some(())
    }
}
