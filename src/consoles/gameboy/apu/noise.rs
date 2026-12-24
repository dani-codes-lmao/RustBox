const DIVISORS: [u32; 8] = [8u32, 16u32, 32u32, 48u32, 64u32, 80u32, 96u32, 112u32];

pub struct NoiseChannel {
    pub enabled: bool,
    dac_enabled: bool,

    length_load: u8,
    length_counter: u16,
    pub length_enabled: bool,

    nr42: u8,
    initial_volume: u8,
    envelope_add: bool,
    envelope_period: u8,
    envelope_timer: u8,
    current_volume: u8,

    nr43: u8,
    clock_shift: u8,
    width_mode_7bit: bool,
    divisor_code: u8,

    freq_timer: u32,
    lfsr: u16,
}

impl NoiseChannel {
    pub fn new() -> Self {
        Self {
            enabled: false,
            dac_enabled: false,
            length_load: 0,
            length_counter: 0,
            length_enabled: false,
            nr42: 0,
            initial_volume: 0,
            envelope_add: false,
            envelope_period: 0,
            envelope_timer: 0,
            current_volume: 0,
            nr43: 0,
            clock_shift: 0,
            width_mode_7bit: false,
            divisor_code: 0,
            freq_timer: 8,
            lfsr: 0x7FFF,
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn read_reg(&self, reg: usize) -> u8 {
        match reg {
            1 => 0xFF,
            2 => self.nr42,
            3 => self.nr43,
            4 => ((self.length_enabled as u8) << 6) | 0xBF,
            _ => 0xFF,
        }
    }

    pub fn write_reg(&mut self, reg: usize, val: u8) {
        match reg {
            1 => {
                self.length_load = val & 0x3F;
                self.length_counter = 64 - (self.length_load as u16);
            }
            2 => {
                self.nr42 = val;
                self.initial_volume = (val >> 4) & 0x0F;
                self.envelope_add = (val & 0x08) != 0;
                self.envelope_period = val & 0x07;
                self.dac_enabled = (val & 0xF8) != 0;
                if !self.dac_enabled {
                    self.enabled = false;
                }
            }
            3 => {
                self.nr43 = val;
                self.clock_shift = (val >> 4) & 0x0F;
                self.width_mode_7bit = (val & 0x08) != 0;
                self.divisor_code = val & 0x07;
            }
            4 => {
                self.length_enabled = (val & 0x40) != 0;
                if (val & 0x80) != 0 {
                    self.trigger();
                }
            }
            _ => {}
        }
    }

    fn period(&self) -> u32 {
        DIVISORS[self.divisor_code as usize] << self.clock_shift
    }

    fn trigger(&mut self) {
        self.enabled = self.dac_enabled;
        if self.length_counter == 0 {
            self.length_counter = 64;
        }
        self.freq_timer = self.period();
        self.envelope_timer = self.envelope_period;
        self.current_volume = self.initial_volume;
        self.lfsr = 0x7FFF;
    }

    pub fn step(&mut self, cycles: u32) {
        if self.clock_shift >= 14 {
            return;
        }
        if self.freq_timer <= cycles {
            let p = self.period().max(1);
            let rem = cycles - self.freq_timer;
            self.freq_timer = p - (rem % p);

            let xor_bit = (self.lfsr & 1) ^ ((self.lfsr >> 1) & 1);
            self.lfsr = (self.lfsr >> 1) | (xor_bit << 14);
            if self.width_mode_7bit {
                self.lfsr &= !(1 << 6);
                self.lfsr |= xor_bit << 6;
            }
        } else {
            self.freq_timer -= cycles;
        }
    }

    pub fn tick_length(&mut self) {
        if self.length_enabled && self.length_counter > 0 {
            self.length_counter -= 1;
            if self.length_counter == 0 {
                self.enabled = false;
            }
        }
    }

    pub fn tick_envelope(&mut self) {
        if self.envelope_period == 0 {
            return;
        }
        if self.envelope_timer > 0 {
            self.envelope_timer -= 1;
        }
        if self.envelope_timer == 0 {
            self.envelope_timer = self.envelope_period;
            if self.envelope_add && self.current_volume < 15 {
                self.current_volume += 1;
            } else if !self.envelope_add && self.current_volume > 0 {
                self.current_volume -= 1;
            }
        }
    }

    pub fn output(&self) -> f32 {
        if !self.enabled || !self.dac_enabled {
            return 0.0;
        }
        let bit = (!self.lfsr) & 1;
        let dac_in = if bit != 0 { self.current_volume } else { 0 };
        (dac_in as f32 / 7.5) - 1.0
    }
}
