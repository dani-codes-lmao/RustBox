use crate::state_codec::{StateReader, StateWriter};

pub struct Riot6532 {
    ram: [u8; 128],
    swcha: u8,
    swacnt: u8,
    swchb: u8,
    swbcnt: u8,
    intim: u8,
    instat: u8,
    timer_interval: u32,
    sub_cycles: u32,
}

impl Riot6532 {
    pub fn new() -> Self {
        Self {
            ram: [0; 128],
            swcha: 0xFF,
            swacnt: 0x00,
            swchb: 0x0B,
            swbcnt: 0x00,
            intim: 0xFF,
            instat: 0x00,
            timer_interval: 1024,
            sub_cycles: 0,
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

        let mut port_b = 0x0Bu8;
        if keys[13] {
            port_b &= !0x01;
        }
        if keys[14] {
            port_b &= !0x02;
        }
        self.swchb = port_b;
    }

    pub fn read_ram(&self, idx: usize) -> u8 {
        self.ram[idx & 0x7F]
    }

    pub fn write_ram(&mut self, idx: usize, val: u8) {
        self.ram[idx & 0x7F] = val;
    }

    pub fn read_io(&mut self, reg: u16) -> u8 {
        match reg & 0x07 {
            0x00 => self.swcha & !self.swacnt,
            0x01 => self.swacnt,
            0x02 => self.swchb & !self.swbcnt,
            0x03 => self.swbcnt,
            0x04 | 0x06 => {
                self.instat &= !0x80;
                self.intim
            }
            0x05 | 0x07 => {
                let status = self.instat;
                self.instat &= !0x40;
                status
            }
            _ => 0,
        }
    }

    pub fn write_io(&mut self, reg: u16, val: u8) {
        if (reg & 0x04) != 0 {
            self.timer_interval = match reg & 0x03 {
                0 => 1,
                1 => 8,
                2 => 64,
                _ => 1024,
            };
            self.intim = val;
            self.sub_cycles = 0;
            self.instat &= !0xC0;
            return;
        }

        match reg & 0x03 {
            0x00 => self.swcha = val,
            0x01 => self.swacnt = val,
            0x02 => self.swchb = val,
            0x03 => self.swbcnt = val,
            _ => {}
        }
    }

    pub fn step(&mut self, cpu_cycles: usize) {
        self.sub_cycles += cpu_cycles as u32;
        while self.sub_cycles >= self.timer_interval {
            self.sub_cycles -= self.timer_interval;
            if self.intim == 0 {
                self.intim = 0xFF;
                self.timer_interval = 1;
                self.instat |= 0xC0;
            } else {
                self.intim = self.intim.wrapping_sub(1);
            }
        }
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_bytes(&self.ram);
        w.write_u8(self.swcha);
        w.write_u8(self.swacnt);
        w.write_u8(self.swchb);
        w.write_u8(self.swbcnt);
        w.write_u8(self.intim);
        w.write_u8(self.instat);
        w.write_u32(self.timer_interval);
        w.write_u32(self.sub_cycles);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        r.read_bytes_into(&mut self.ram)?;
        self.swcha = r.read_u8()?;
        self.swacnt = r.read_u8()?;
        self.swchb = r.read_u8()?;
        self.swbcnt = r.read_u8()?;
        self.intim = r.read_u8()?;
        self.instat = r.read_u8()?;
        self.timer_interval = r.read_u32()?;
        self.sub_cycles = r.read_u32()?;
        Some(())
    }
}
