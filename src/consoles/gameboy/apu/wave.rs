pub struct WaveChannel {
    pub enabled: bool,
    dac_enabled: bool,
    length_load: u8,
    length_counter: u16,
    pub length_enabled: bool,
    volume_code: u8,
    freq: u16,
    freq_timer: u16,
    sample_pos: usize,
    pub wave_ram: [u8; 16],
}

impl WaveChannel {
    pub fn new() -> Self {
        Self {
            enabled: false,
            dac_enabled: false,
            length_load: 0,
            length_counter: 0,
            length_enabled: false,
            volume_code: 0,
            freq: 0,
            freq_timer: 0,
            sample_pos: 0,
            wave_ram: [0; 16],
        }
    }

    pub fn reset(&mut self) {
        let preserved_ram = self.wave_ram;
        *self = Self::new();
        self.wave_ram = preserved_ram;
    }

    pub fn read_reg(&self, reg: usize) -> u8 {
        match reg {
            0 => ((self.dac_enabled as u8) << 7) | 0x7F,
            1 => 0xFF,
            2 => (self.volume_code << 5) | 0x9F,
            3 => 0xFF,
            4 => ((self.length_enabled as u8) << 6) | 0xBF,
            _ => 0xFF,
        }
    }

    pub fn write_reg(&mut self, reg: usize, val: u8) {
        match reg {
            0 => {
                self.dac_enabled = (val & 0x80) != 0;
                if !self.dac_enabled {
                    self.enabled = false;
                }
            }
            1 => {
                self.length_load = val;
                self.length_counter = 256 - (val as u16);
            }
            2 => {
                self.volume_code = (val >> 5) & 0x03;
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
            self.length_counter = 256;
        }
        self.freq_timer = (2048 - self.freq) * 2;
        self.sample_pos = 0;
    }

    pub fn step(&mut self, cycles: u32) {
        if self.freq_timer <= cycles as u16 {
            let period = (2048 - self.freq).max(1) * 2;
            let rem = (cycles as u16).saturating_sub(self.freq_timer);
            self.freq_timer = period - (rem % period);
            self.sample_pos = (self.sample_pos + 1) & 31;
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

    pub fn output(&self) -> f32 {
        if !self.enabled || !self.dac_enabled {
            return 0.0;
        }
        let byte = self.wave_ram[self.sample_pos >> 1];
        let nibble = if (self.sample_pos & 1) == 0 {
            byte >> 4
        } else {
            byte & 0x0F
        };
        let shifted = match self.volume_code {
            0 => 0,
            1 => nibble,
            2 => nibble >> 1,
            3 => nibble >> 2,
            _ => 0,
        };
        (shifted as f32 / 7.5) - 1.0
    }
}
