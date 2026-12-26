use super::LENGTH_TABLE;

const DUTY_TABLE: [u8; 32] = [
    0, 1, 0, 0, 0, 0, 0, 0,
    0, 1, 1, 0, 0, 0, 0, 0,
    0, 1, 1, 1, 1, 0, 0, 0,
    1, 0, 0, 1, 1, 1, 1, 1,
];

pub struct PulseChannel {
    is_channel_1: bool,
    pub enabled: bool,
    duty: u8,
    length_halt: bool,
    constant_volume: bool,
    volume_param: u8,
    env_start: bool,
    env_divider: u8,
    env_decay: u8,
    sweep_enabled: bool,
    sweep_period: u8,
    sweep_negate: bool,
    sweep_shift: u8,
    sweep_reload: bool,
    sweep_divider: u8,
    timer_period: u16,
    timer_value: u16,
    duty_step: u8,
    pub length_counter: u8,
}

impl PulseChannel {
    pub fn new(is_channel_1: bool) -> Self {
        Self {
            is_channel_1,
            enabled: false,
            duty: 0,
            length_halt: false,
            constant_volume: false,
            volume_param: 0,
            env_start: false,
            env_divider: 0,
            env_decay: 0,
            sweep_enabled: false,
            sweep_period: 0,
            sweep_negate: false,
            sweep_shift: 0,
            sweep_reload: false,
            sweep_divider: 0,
            timer_period: 0,
            timer_value: 0,
            duty_step: 0,
            length_counter: 0,
        }
    }

    pub fn write_reg(&mut self, reg: u8, val: u8) {
        match reg {
            0 => {
                self.duty = (val >> 6) & 0x03;
                self.length_halt = (val & 0x20) != 0;
                self.constant_volume = (val & 0x10) != 0;
                self.volume_param = val & 0x0F;
            }
            1 => {
                self.sweep_enabled = (val & 0x80) != 0;
                self.sweep_period = (val >> 4) & 0x07;
                self.sweep_negate = (val & 0x08) != 0;
                self.sweep_shift = val & 0x07;
                self.sweep_reload = true;
            }
            2 => {
                self.timer_period = (self.timer_period & 0x0700) | (val as u16);
            }
            3 => {
                self.timer_period = (self.timer_period & 0x00FF) | (((val & 0x07) as u16) << 8);
                if self.enabled {
                    self.length_counter = LENGTH_TABLE[(val >> 3) as usize];
                }
                self.duty_step = 0;
                self.env_start = true;
            }
            _ => {}
        }
    }

    pub fn clock_timer(&mut self) {
        if self.timer_value == 0 {
            self.timer_value = self.timer_period;
            self.duty_step = (self.duty_step + 1) & 0x07;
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

    fn sweep_target_period(&self) -> u16 {
        let delta = self.timer_period >> self.sweep_shift;
        if self.sweep_negate {
            let sub = if self.is_channel_1 { delta + 1 } else { delta };
            self.timer_period.saturating_sub(sub)
        } else {
            self.timer_period.wrapping_add(delta)
        }
    }

    pub fn clock_length_and_sweep(&mut self) {
        if !self.length_halt && self.length_counter > 0 {
            self.length_counter -= 1;
        }

        let target = self.sweep_target_period();
        let muted = self.timer_period < 8 || target > 0x07FF;

        if self.sweep_divider == 0 && self.sweep_enabled && self.sweep_shift > 0 && !muted {
            self.timer_period = target;
        }

        if self.sweep_divider == 0 || self.sweep_reload {
            self.sweep_divider = self.sweep_period;
            self.sweep_reload = false;
        } else {
            self.sweep_divider -= 1;
        }
    }

    pub fn output(&self) -> u8 {
        if !self.enabled || self.length_counter == 0 {
            return 0;
        }
        if self.timer_period < 8 || self.sweep_target_period() > 0x07FF {
            return 0;
        }
        let duty_idx = ((self.duty & 0x03) as usize) * 8 + ((self.duty_step & 0x07) as usize);
        if DUTY_TABLE[duty_idx] == 0 {
            return 0;
        }
        if self.constant_volume {
            self.volume_param
        } else {
            self.env_decay
        }
    }
}
