use super::LENGTH_TABLE;

const TRIANGLE_TABLE: [u8; 32] = [
    15, 14, 13, 12, 11, 10, 9, 8, 7, 6, 5, 4, 3, 2, 1, 0, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11,
    12, 13, 14, 15,
];

const NOISE_PERIOD_TABLE: [u16; 16] = [
    4, 8, 16, 32, 64, 96, 128, 160, 202, 254, 380, 508, 762, 1016, 2034, 4068,
];

pub struct TriangleChannel {
    pub enabled: bool,
    control_flag: bool,
    linear_reload_val: u8,
    linear_counter: u8,
    linear_reload_flag: bool,
    timer_period: u16,
    timer_value: u16,
    seq_step: u8,
    pub length_counter: u8,
}

impl TriangleChannel {
    pub fn new() -> Self {
        Self {
            enabled: false,
            control_flag: false,
            linear_reload_val: 0,
            linear_counter: 0,
            linear_reload_flag: false,
            timer_period: 0,
            timer_value: 0,
            seq_step: 0,
            length_counter: 0,
        }
    }

    pub fn write_reg(&mut self, reg: u8, val: u8) {
        match reg {
            0 => {
                self.control_flag = (val & 0x80) != 0;
                self.linear_reload_val = val & 0x7F;
            }
            2 => {
                self.timer_period = (self.timer_period & 0x0700) | (val as u16);
            }
            3 => {
                self.timer_period = (self.timer_period & 0x00FF) | (((val & 0x07) as u16) << 8);
                if self.enabled {
                    self.length_counter = LENGTH_TABLE[(val >> 3) as usize];
                }
                self.linear_reload_flag = true;
            }
            _ => {}
        }
    }

    pub fn clock_timer(&mut self) {
        if self.timer_value == 0 {
            self.timer_value = self.timer_period;
            if self.length_counter > 0 && self.linear_counter > 0 {
                self.seq_step = (self.seq_step + 1) & 0x1F;
            }
        } else {
            self.timer_value -= 1;
        }
    }

    pub fn clock_linear(&mut self) {
        if self.linear_reload_flag {
            self.linear_counter = self.linear_reload_val;
        } else if self.linear_counter > 0 {
            self.linear_counter -= 1;
        }
        if !self.control_flag {
            self.linear_reload_flag = false;
        }
    }

    pub fn clock_length(&mut self) {
        if !self.control_flag && self.length_counter > 0 {
            self.length_counter -= 1;
        }
    }

    pub fn output(&self) -> u8 {
        if !self.enabled || self.length_counter == 0 || self.linear_counter == 0 {
            return 0;
        }
        if self.timer_period < 2 {
            return 0;
        }
        TRIANGLE_TABLE[self.seq_step as usize]
    }
}

pub struct NoiseChannel {
    pub enabled: bool,
    length_halt: bool,
    constant_volume: bool,
    volume_param: u8,
    env_start: bool,
    env_divider: u8,
    env_decay: u8,
    mode_flag: bool,
    timer_period: u16,
    timer_value: u16,
    lfsr: u16,
    pub length_counter: u8,
}

impl NoiseChannel {
    pub fn new() -> Self {
        Self {
            enabled: false,
            length_halt: false,
            constant_volume: false,
            volume_param: 0,
            env_start: false,
            env_divider: 0,
            env_decay: 0,
            mode_flag: false,
            timer_period: NOISE_PERIOD_TABLE[0],
            timer_value: 0,
            lfsr: 1,
            length_counter: 0,
        }
    }

    pub fn write_reg(&mut self, reg: u8, val: u8) {
        match reg {
            0 => {
                self.length_halt = (val & 0x20) != 0;
                self.constant_volume = (val & 0x10) != 0;
                self.volume_param = val & 0x0F;
            }
            2 => {
                self.mode_flag = (val & 0x80) != 0;
                self.timer_period = NOISE_PERIOD_TABLE[(val & 0x0F) as usize];
            }
            3 => {
                if self.enabled {
                    self.length_counter = LENGTH_TABLE[(val >> 3) as usize];
                }
                self.env_start = true;
            }
            _ => {}
        }
    }

    pub fn clock_timer(&mut self) {
        if self.timer_value == 0 {
            self.timer_value = self.timer_period;
            let tap_bit = if self.mode_flag { 6 } else { 1 };
            let feedback = (self.lfsr & 1) ^ ((self.lfsr >> tap_bit) & 1);
            self.lfsr = (self.lfsr >> 1) | (feedback << 14);
        } else {
            self.timer_value -= 1;
        }
    }

    pub fn clock_envelope(&mut self) {
        if self.env_start {
            self.env_start = false;
            self.env_decay = 15;
            self.env_divider = self.volume_param;
        } else if self.env_divider == 0 {
            self.env_divider = self.volume_param;
            if self.env_decay > 0 {
                self.env_decay -= 1;
            } else if self.length_halt {
                self.env_decay = 15;
            }
        } else {
            self.env_divider -= 1;
        }
    }

    pub fn clock_length(&mut self) {
        if !self.length_halt && self.length_counter > 0 {
            self.length_counter -= 1;
        }
    }

    pub fn output(&self) -> u8 {
        if !self.enabled || self.length_counter == 0 || (self.lfsr & 1) != 0 {
            return 0;
        }
        if self.constant_volume {
            self.volume_param
        } else {
            self.env_decay
        }
    }
}
