mod noise;
mod pulse;
mod wave;

use noise::NoiseChannel;
use pulse::PulseChannel;
use wave::WaveChannel;

const CPU_CLOCK_HZ: f64 = 4_194_304.0;
const FRAME_SEQ_PERIOD: u32 = 8192; // 4,194,304 / 512 Hz

pub struct Apu {
    ch1: PulseChannel,
    ch2: PulseChannel,
    ch3: WaveChannel,
    ch4: NoiseChannel,

    nr50: u8, // Master volume & VIN panning
    nr51: u8, // Sound panning
    powered: bool,

    frame_seq_cycles: u32,
    frame_seq_step: u8,

    sample_rate: u32,
    sample_accum: f64,
    hp_cap_l: f32,
    hp_cap_r: f32,
    sample_buffer: Vec<f32>,
}

impl Apu {
    pub fn new() -> Self {
        Self {
            ch1: PulseChannel::new(true),
            ch2: PulseChannel::new(false),
            ch3: WaveChannel::new(),
            ch4: NoiseChannel::new(),
            nr50: 0x77,
            nr51: 0xF3,
            powered: true,
            frame_seq_cycles: 0,
            frame_seq_step: 0,
            sample_rate: 44_100,
            sample_accum: 0.0,
            hp_cap_l: 0.0,
            hp_cap_r: 0.0,
            sample_buffer: Vec::with_capacity(2048),
        }
    }

    pub fn set_sample_rate(&mut self, sample_rate: u32) {
        if sample_rate > 0 {
            self.sample_rate = sample_rate;
        }
    }

    pub fn drain_samples(&mut self, out: &mut Vec<f32>) {
        out.extend_from_slice(&self.sample_buffer);
        self.sample_buffer.clear();
    }

    pub fn read_byte(&self, addr: u16) -> u8 {
        match addr {
            0xFF10..=0xFF14 => self.ch1.read_reg((addr - 0xFF10) as usize),
            0xFF15..=0xFF19 => self.ch2.read_reg((addr - 0xFF15) as usize),
            0xFF1A..=0xFF1E => self.ch3.read_reg((addr - 0xFF1A) as usize),
            0xFF1F..=0xFF23 => self.ch4.read_reg((addr - 0xFF1F) as usize),
            0xFF24 => self.nr50,
            0xFF25 => self.nr51,
            0xFF26 => {
                let mut status = if self.powered { 0x80 } else { 0x00 };
                status |= 0x70;
                if self.ch1.enabled {
                    status |= 0x01;
                }
                if self.ch2.enabled {
                    status |= 0x02;
                }
                if self.ch3.enabled {
                    status |= 0x04;
                }
                if self.ch4.enabled {
                    status |= 0x08;
                }
                status
            }
            0xFF27..=0xFF2F => 0xFF,
            0xFF30..=0xFF3F => self.ch3.wave_ram[(addr - 0xFF30) as usize],
            _ => 0xFF,
        }
    }

    pub fn write_byte(&mut self, addr: u16, val: u8) {
        if addr == 0xFF26 {
            let new_power = (val & 0x80) != 0;
            if self.powered && !new_power {
                self.ch1.reset();
                self.ch2.reset();
                self.ch3.reset();
                self.ch4.reset();
                self.nr50 = 0;
                self.nr51 = 0;
                self.frame_seq_step = 0;
            }
            self.powered = new_power;
            return;
        }

        if addr >= 0xFF30 && addr <= 0xFF3F {
            self.ch3.wave_ram[(addr - 0xFF30) as usize] = val;
            return;
        }

        if !self.powered {
            // On DMG, length counters can still be written while powered off
            match addr {
                0xFF11 => self.ch1.write_reg(1, val),
                0xFF16 => self.ch2.write_reg(1, val),
                0xFF1B => self.ch3.write_reg(1, val),
                0xFF20 => self.ch4.write_reg(1, val),
                _ => {}
            }
            return;
        }

        match addr {
            0xFF10..=0xFF14 => self.ch1.write_reg((addr - 0xFF10) as usize, val),
            0xFF15..=0xFF19 => self.ch2.write_reg((addr - 0xFF15) as usize, val),
            0xFF1A..=0xFF1E => self.ch3.write_reg((addr - 0xFF1A) as usize, val),
            0xFF1F..=0xFF23 => self.ch4.write_reg((addr - 0xFF1F) as usize, val),
            0xFF24 => self.nr50 = val,
            0xFF25 => self.nr51 = val,
            _ => {}
        }
    }

    pub fn step(&mut self, cycles: u32) {
        if self.powered {
            self.ch1.step(cycles);
            self.ch2.step(cycles);
            self.ch3.step(cycles);
            self.ch4.step(cycles);

            self.frame_seq_cycles += cycles;
            while self.frame_seq_cycles >= FRAME_SEQ_PERIOD {
                self.frame_seq_cycles -= FRAME_SEQ_PERIOD;
                self.tick_frame_sequencer();
            }
        }

        let cycles_per_sample = CPU_CLOCK_HZ / (self.sample_rate as f64);
        self.sample_accum += cycles as f64;
        while self.sample_accum >= cycles_per_sample {
            self.sample_accum -= cycles_per_sample;
            let (l, r) = self.mix_stereo();
            self.sample_buffer.push(l);
            self.sample_buffer.push(r);
        }
    }

    fn tick_frame_sequencer(&mut self) {
        match self.frame_seq_step {
            0 | 4 => {
                self.ch1.tick_length();
                self.ch2.tick_length();
                self.ch3.tick_length();
                self.ch4.tick_length();
            }
            2 | 6 => {
                self.ch1.tick_length();
                self.ch2.tick_length();
                self.ch3.tick_length();
                self.ch4.tick_length();
                self.ch1.tick_sweep();
            }
            7 => {
                self.ch1.tick_envelope();
                self.ch2.tick_envelope();
                self.ch4.tick_envelope();
            }
            _ => {}
        }
        self.frame_seq_step = (self.frame_seq_step + 1) & 7;
    }

    fn mix_stereo(&mut self) -> (f32, f32) {
        if !self.powered {
            return (0.0, 0.0);
        }

        let s1 = self.ch1.output();
        let s2 = self.ch2.output();
        let s3 = self.ch3.output();
        let s4 = self.ch4.output();

        let mut left = 0.0_f32;
        let mut right = 0.0_f32;

        if (self.nr51 & 0x10) != 0 { left += s1; }
        if (self.nr51 & 0x20) != 0 { left += s2; }
        if (self.nr51 & 0x40) != 0 { left += s3; }
        if (self.nr51 & 0x80) != 0 { left += s4; }

        if (self.nr51 & 0x01) != 0 { right += s1; }
        if (self.nr51 & 0x02) != 0 { right += s2; }
        if (self.nr51 & 0x04) != 0 { right += s3; }
        if (self.nr51 & 0x08) != 0 { right += s4; }

        let left_vol = (((self.nr50 >> 4) & 0x07) + 1) as f32 / 8.0;
        let right_vol = ((self.nr50 & 0x07) + 1) as f32 / 8.0;

        let raw_l = (left / 4.0) * left_vol;
        let raw_r = (right / 4.0) * right_vol;

        // High-pass DC-blocking filter (matches real DMG capacitor)
        let hp_l = raw_l - self.hp_cap_l;
        self.hp_cap_l = raw_l - hp_l * 0.996;

        let hp_r = raw_r - self.hp_cap_r;
        self.hp_cap_r = raw_r - hp_r * 0.996;

        (hp_l * 0.35, hp_r * 0.35)
    }
}
