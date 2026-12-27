use crate::state_codec::{StateReader, StateWriter};

pub struct Riot6532 {
    ram: [u8; 128],
    swcha: u8,
    swacnt: u8,
    swchb: u8,
    swbcnt: u8,
    pub inpt4: u8,
    pub inpt5: u8,
    timer_val: u8,
    timer_prescaler: u32,
    timer_sub: u32,
    timer_underflowed: bool,
}

impl Riot6532 {
    pub fn new() -> Self {
        Self {
            ram: [0; 128],
            swcha: 0xFF,
            swacnt: 0,
            swchb: 0x3F,
            swbcnt: 0,
            inpt4: 0x80,
            inpt5: 0x80,
            timer_val: 0xFF,
            timer_prescaler: 1024,
            timer_sub: 0,
            timer_underflowed: false,
        }
    }

    pub fn set_keys(&mut self, keys: &[bool; 16]) {
        let mut port_a = 0xFFu8;
        if keys[5] {
            port_a &= !0x10;
        }
        if keys[8] {
            port_a &= !0x20;
        }
        if keys[7] {
            port_a &= !0x40;
        }
        if keys[9] {
            port_a &= !0x80;
        }
        self.swcha = port_a;

        self.inpt4 = if keys[0] || keys[10] { 0x00 } else { 0x80 };
        self.inpt5 = 0x80;

        let mut port_b = 0x3Fu8;
        if keys[13] {
            port_b &= !0x01;
        }
        if keys[14] {
            port_b &= !0x02;
        }
        self.swchb = port_b;
    }

    pub fn step_timer(&mut self, cycles: u32) {
        for _ in 0..cycles {
            if self.timer_underflowed {
                self.timer_val = self.timer_val.wrapping_sub(1);
            } else if self.timer_sub == 0 {
                if self.timer_val == 0 {
                    self.timer_val = 0xFF;
                    self.timer_underflowed = true;
                } else {
                    self.timer_val -= 1;
                    self.timer_sub = self.timer_prescaler - 1;
                }
            } else {
                self.timer_sub -= 1;
            }
        }
    }

    pub fn read_ram(&self, idx: u16) -> u8 {
        self.ram[(idx as usize) & 0x7F]
    }

    pub fn write_ram(&mut self, idx: u16, val: u8) {
        self.ram[(idx as usize) & 0x7F] = val;
    }

    pub fn read_io(&mut self, reg: u16) -> u8 {
        match reg & 0x07 {
            0x00 => self.swcha,
            0x01 => self.swacnt,
            0x02 => self.swchb,
            0x03 => self.swbcnt,
            0x04 | 0x06 => {
                self.timer_underflowed = false;
                self.timer_val
            }
            0x05 | 0x07 => {
                if self.timer_underflowed {
                    0x80
                } else {
                    0x00
                }
            }
            _ => 0,
        }
    }

    pub fn peek_io(&self, reg: u16) -> u8 {
        match reg & 0x07 {
            0x00 => self.swcha,
            0x01 => self.swacnt,
            0x02 => self.swchb,
            0x03 => self.swbcnt,
            0x04 | 0x06 => self.timer_val,
            0x05 | 0x07 => {
                if self.timer_underflowed {
                    0x80
                } else {
                    0x00
                }
            }
            _ => 0,
        }
    }

    pub fn write_io(&mut self, reg: u16, val: u8) {
        match reg & 0x1F {
            0x01 => self.swacnt = val,
            0x03 => self.swbcnt = val,
            0x14 | 0x1C => self.set_timer(val, 1),
            0x15 | 0x1D => self.set_timer(val, 8),
            0x16 | 0x1E => self.set_timer(val, 64),
            0x17 | 0x1F => self.set_timer(val, 1024),
            _ => {}
        }
    }

    fn set_timer(&mut self, val: u8, prescaler: u32) {
        self.timer_val = val;
        self.timer_prescaler = prescaler;
        self.timer_sub = 0;
        self.timer_underflowed = false;
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_bytes(&self.ram);
        w.write_u8(self.swcha);
        w.write_u8(self.swacnt);
        w.write_u8(self.swchb);
        w.write_u8(self.swbcnt);
        w.write_u8(self.inpt4);
        w.write_u8(self.inpt5);
        w.write_u8(self.timer_val);
        w.write_u32(self.timer_prescaler);
        w.write_u32(self.timer_sub);
        w.write_bool(self.timer_underflowed);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        r.read_bytes_into(&mut self.ram)?;
        self.swcha = r.read_u8()?;
        self.swacnt = r.read_u8()?;
        self.swchb = r.read_u8()?;
        self.swbcnt = r.read_u8()?;
        self.inpt4 = r.read_u8()?;
        self.inpt5 = r.read_u8()?;
        self.timer_val = r.read_u8()?;
        self.timer_prescaler = r.read_u32()?;
        self.timer_sub = r.read_u32()?;
        self.timer_underflowed = r.read_bool()?;
        Some(())
    }
}
