const DUTY_TABLE: [[u8; 8]; 4] = [
    [0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 1u8], // 12.5%
    [1u8, 0u8, 0u8, 0u8, 0u8, 0u8, 0u8, 1u8], // 25%
    [1u8, 0u8, 0u8, 0u8, 0u8, 1u8, 1u8, 1u8], // 50%
    [0u8, 1u8, 1u8, 1u8, 1u8, 1u8, 1u8, 0u8], // 75%
];

pub struct PulseChannel {
    has_sweep: bool,
    pub enabled: bool,
    dac_enabled: bool,

    // Sweep (Channel 1)
    nr10: u8,
    sweep_period: u8,
    sweep_negate: bool,
    sweep_shift: u8,
    sweep_timer: u8,
    sweep_enabled: bool,
    shadow_freq: u16,

    // Duty & Length
    duty: u8,
    length_load: u8,
    length_counter: u16,
    pub length_enabled: bool,

    // Envelope
    nrx2: u8,
    initial_volume: u8,
    envelope_add: bool,
    envelope_period: u8,
    envelope_timer: u8,
    current_volume: u8,

    // Frequency & Timer
    freq: u16,
    freq_timer: u16,
    duty_pos: usize,
}

impl PulseChannel {
    pub fn new(has_sweep: bool) -> Self {
        Self {
            has_sweep,
            enabled: false,
            dac_enabled: false,
            nr10: 0,
            sweep_period: 0,
            sweep_negate: false,
            sweep_shift: 0,
            sweep_timer: 0,
            sweep_enabled: false,
            shadow_freq: 0,
            duty: 0,
            length_load: 0,
            length_counter: 0,
            length_enabled: false,
            nrx2: 0,
            initial_volume: 0,
            envelope_add: false,
            envelope_period: 0,
            envelope_timer: 0,
            current_volume: 0,
            freq: 0,
            freq_timer: 0,
            duty_pos: 0,
        }
    }

    pub fn reset(&mut self) {
        let has_sweep = self.has_sweep;
        *self = Self::new(has_sweep);
    }

    pub fn read_reg(&self, reg: usize) -> u8 {
        match reg {
            0 => {
                if self.has_sweep {
                    self.nr10 | 0x80
                } else {
                    0xFF
                }
            }
            1 => (self.duty << 6) | 0x3F,
            2 => self.nrx2,
            3 => 0xFF,
            4 => ((self.length_enabled as u8) << 6) | 0xBF,
            _ => 0xFF,
        }
    }

    pub fn write_reg(&mut self, reg: usize, val: u8) {
        match reg {
            0 if self.has_sweep => {
                self.nr10 = val;
                self.sweep_period = (val >> 4) & 0x07;
                self.sweep_negate = (val & 0x08) != 0;
                self.sweep_shift = val & 0x07;
            }
            1 => {
                self.duty = (val >> 6) & 0x03;
                self.length_load = val & 0x3F;
                self.length_counter = 64 - (self.length_load as u16);
            }
            2 => {
                self.nrx2 = val;
                self.initial_volume = (val >> 4) & 0x0F;
                self.envelope_add = (val & 0x08) != 0;
                self.envelope_period = val & 0x07;
                self.dac_enabled = (val & 0xF8) != 0;
                if !self.dac_enabled {
                    self.enabled = false;
                }
            }
            3 => {
                self.freq = (self.freq & 0x0700) | (val as u16);
            }
            4 => {
                self.freq = (self.freq & 0x00FF) | (((val & 0x07) as u16) << 8);
                self.length_enabled = (val & 0x40) != 0;
                if (val & 0x80) != 0 {
                    self.trigger();
                }
            }
            _ => {}
        }
    }

    fn trigger(&mut self) {
        self.enabled = self.dac_enabled;
        if self.length_counter == 0 {
            self.length_counter = 64;
        }
        self.freq_timer = (2048 - self.freq) * 4;
        self.envelope_timer = self.envelope_period;
        self.current_volume = self.initial_volume;

        if self.has_sweep {
            self.shadow_freq = self.freq;
            self.sweep_timer = if self.sweep_period == 0 {
                8
            } else {
                self.sweep_period
            };
            self.sweep_enabled = self.sweep_period != 0 || self.sweep_shift != 0;
            if self.sweep_shift != 0 {
                let _ = self.calc_sweep_freq();
            }
        }
    }

    fn calc_sweep_freq(&mut self) -> u16 {
        let delta = self.shadow_freq >> self.sweep_shift;
        let new_freq = if self.sweep_negate {
            self.shadow_freq.wrapping_sub(delta)
        } else {
            self.shadow_freq.wrapping_add(delta)
        };
        if new_freq > 2047 {
            self.enabled = false;
        }
        new_freq
    }

    pub fn step(&mut self, cycles: u32) {
        if self.freq_timer <= cycles as u16 {
            let period = (2048 - self.freq).max(1) * 4;
            let rem = (cycles as u16).saturating_sub(self.freq_timer);
            self.freq_timer = period - (rem % period);
            self.duty_pos = (self.duty_pos + 1) & 7;
        } else {
            self.freq_timer -= cycles as u16;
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

    pub fn tick_sweep(&mut self) {
        if !self.has_sweep {
            return;
        }
        if self.sweep_timer > 0 {
            self.sweep_timer -= 1;
        }
        if self.sweep_timer == 0 {
            self.sweep_timer = if self.sweep_period == 0 {
                8
            } else {
                self.sweep_period
            };
            if self.sweep_enabled && self.sweep_period != 0 {
                let new_freq = self.calc_sweep_freq();
                if new_freq <= 2047 && self.sweep_shift != 0 {
                    self.shadow_freq = new_freq;
                    self.freq = new_freq;
                    let _ = self.calc_sweep_freq();
                }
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
        let bit = DUTY_TABLE[self.duty as usize][self.duty_pos];
        let dac_in = if bit != 0 { self.current_volume } else { 0 };
        (dac_in as f32 / 7.5) - 1.0
    }
}
