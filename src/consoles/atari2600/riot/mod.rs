use crate::state_codec::{StateReader, StateWriter};

pub struct Riot6532 {
    ram: [u8; 128],
    swcha_out: u8,
    swacnt: u8,
    swchb_out: u8,
    swbcnt: u8,
    joy_up: bool,
    joy_down: bool,
    joy_left: bool,
    joy_right: bool,
    sw_reset: bool,
    sw_select: bool,
    intim: u8,
    prescaler: u32,
    sub_ticks: u32,
    underflowed: bool,
    timer_irq_flag: bool,
    pa7_irq_flag: bool,
}

impl Default for Riot6532 {
    fn default() -> Self {
        Self::new()
    }
}

impl Riot6532 {
    pub fn new() -> Self {
        Self {
            ram: [0; 128],
            swcha_out: 0xFF,
            swacnt: 0x00,
            swchb_out: 0x3F,
            swbcnt: 0x00,
            joy_up: false,
            joy_down: false,
            joy_left: false,
            joy_right: false,
            sw_reset: false,
            sw_select: false,
            intim: 0xFF,
            prescaler: 1024,
            sub_ticks: 0,
            underflowed: false,
            timer_irq_flag: false,
            pa7_irq_flag: false,
        }
    }

    pub fn reset(&mut self) {
        self.swcha_out = 0xFF;
        self.swacnt = 0x00;
        self.swchb_out = 0x3F;
        self.swbcnt = 0x00;
        self.intim = 0xFF;
        self.prescaler = 1024;
        self.sub_ticks = 0;
        self.underflowed = false;
        self.timer_irq_flag = false;
        self.pa7_irq_flag = false;
    }

    pub fn set_inputs(
        &mut self,
        up: bool,
        down: bool,
        left: bool,
        right: bool,
        reset: bool,
        select: bool,
    ) {
        self.joy_up = up;
        self.joy_down = down;
        self.joy_left = left;
        self.joy_right = right;
        self.sw_reset = reset;
        self.sw_select = select;
    }

    #[inline]
    pub fn read_ram(&self, addr: u16) -> u8 {
        self.ram[(addr & 0x007F) as usize]
    }

    #[inline]
    pub fn write_ram(&mut self, addr: u16, val: u8) {
        self.ram[(addr & 0x007F) as usize] = val;
    }

    pub fn step_cycles(&mut self, cycles: u32) {
        for _ in 0..cycles {
            if self.underflowed {
                self.intim = self.intim.wrapping_sub(1);
            } else {
                self.sub_ticks += 1;
                if self.sub_ticks >= self.prescaler {
                    self.sub_ticks = 0;
                    if self.intim == 0 {
                        self.intim = 0xFF;
                        self.underflowed = true;
                        self.timer_irq_flag = true;
                    } else {
                        self.intim -= 1;
                    }
                }
            }
        }
    }

    fn read_swcha(&self) -> u8 {
        // Active-low P0 directions in bits 4..=7, P1 idle high in bits 0..=3
        let mut ext = 0xFFu8;
        if self.joy_up {
            ext &= !0x10;
        }
        if self.joy_down {
            ext &= !0x20;
        }
        if self.joy_left {
            ext &= !0x40;
        }
        if self.joy_right {
            ext &= !0x80;
        }
        (ext & !self.swacnt) | (self.swcha_out & self.swacnt)
    }

    fn read_swchb(&self) -> u8 {
        // Bit 0: Reset (0 = pressed), Bit 1: Select (0 = pressed), Bit 3: Color (1 = Color)
        // Bits 6 & 7: P0/P1 difficulty (0 = B / Amateur)
        let mut ext = 0x3Bu8;
        if self.sw_reset {
            ext &= !0x01;
        }
        if self.sw_select {
            ext &= !0x02;
        }
        (ext & !self.swbcnt) | (self.swchb_out & self.swbcnt)
    }

    pub fn read_io(&mut self, addr: u16) -> u8 {
        match addr & 0x07 {
            0x00 | 0x02 => self.read_swcha(),
            0x01 => self.swacnt,
            0x03 => self.swbcnt,
            0x04 | 0x06 => {
                // Reading INTIM clears the timer interrupt flag
                self.timer_irq_flag = false;
                self.intim
            }
            0x05 | 0x07 => {
                // Reading INSTAT returns flags in bits 7 and 6, then clears PA7 flag
                let mut status = 0u8;
                if self.timer_irq_flag {
                    status |= 0x80;
                }
                if self.pa7_irq_flag {
                    status |= 0x40;
                }
                self.pa7_irq_flag = false;
                status
            }
            _ => self.read_swchb(),
        }
    }

    pub fn peek_io(&self, addr: u16) -> u8 {
        match addr & 0x07 {
            0x00 | 0x02 => self.read_swcha(),
            0x01 => self.swacnt,
            0x03 => self.swbcnt,
            0x04 | 0x06 => self.intim,
            0x05 | 0x07 => {
                let mut status = 0u8;
                if self.timer_irq_flag {
                    status |= 0x80;
                }
                if self.pa7_irq_flag {
                    status |= 0x40;
                }
                status
            }
            _ => self.read_swchb(),
        }
    }

    pub fn write_io(&mut self, addr: u16, val: u8) {
        if (addr & 0x04) != 0 {
            // Timer write: A4=1 (0x294..=0x297) enables timer IRQ, A4=0 (0x284..=0x287) disables
            self.prescaler = match addr & 0x03 {
                0x00 => 1,
                0x01 => 8,
                0x02 => 64,
                _ => 1024,
            };
            self.intim = val;
            self.sub_ticks = 0;
            self.underflowed = false;
            self.timer_irq_flag = false;
        } else {
            match addr & 0x03 {
                0x00 => self.swcha_out = val,
                0x01 => self.swacnt = val,
                0x02 => self.swchb_out = val,
                _ => self.swbcnt = val,
            }
        }
    }

    pub fn save_state(&self, w: &mut StateWriter) {
        w.write_bytes(&self.ram);
        w.write_u8(self.swcha_out);
        w.write_u8(self.swacnt);
        w.write_u8(self.swchb_out);
        w.write_u8(self.swbcnt);
        w.write_u8(self.intim);
        w.write_u32(self.prescaler);
        w.write_u32(self.sub_ticks);
        w.write_bool(self.underflowed);
        w.write_bool(self.timer_irq_flag);
        w.write_bool(self.pa7_irq_flag);
    }

    pub fn load_state(&mut self, r: &mut StateReader<'_>) -> bool {
        if r.read_bytes_into(&mut self.ram).is_none() {
            return false;
        }
        let (
            Some(swcha_out),
            Some(swacnt),
            Some(swchb_out),
            Some(swbcnt),
            Some(intim),
            Some(prescaler),
            Some(sub_ticks),
            Some(underflowed),
            Some(timer_irq_flag),
            Some(pa7_irq_flag),
        ) = (
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u8(),
            r.read_u32(),
            r.read_u32(),
            r.read_bool(),
            r.read_bool(),
            r.read_bool(),
        )
        else {
            return false;
        };

        if !matches!(prescaler, 1 | 8 | 64 | 1024) {
            return false;
        }

        self.swcha_out = swcha_out;
        self.swacnt = swacnt;
        self.swchb_out = swchb_out;
        self.swbcnt = swbcnt;
        self.intim = intim;
        self.prescaler = prescaler;
        self.sub_ticks = sub_ticks;
        self.underflowed = underflowed;
        self.timer_irq_flag = timer_irq_flag;
        self.pa7_irq_flag = pa7_irq_flag;
        true
    }
}
