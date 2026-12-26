use crate::state_codec::{StateReader, StateWriter};

pub struct CgbIoState {
    pub bg_palette_ram: [u8; 64],
    pub bgpi: u8,
    pub obj_palette_ram: [u8; 64],
    pub obpi: u8,

    pub double_speed: bool,
    pub speed_switch_armed: bool,

    pub hdma_src: u16,
    pub hdma_dst: u16,
    pub hdma_blocks: u8,
    pub hdma_active: bool,
}

impl CgbIoState {
    pub fn new() -> Self {
        Self {
            bg_palette_ram: [0xFF; 64],
            bgpi: 0,
            obj_palette_ram: [0xFF; 64],
            obpi: 0,
            double_speed: false,
            speed_switch_armed: false,
            hdma_src: 0,
            hdma_dst: 0,
            hdma_blocks: 0,
            hdma_active: false,
        }
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_bytes(&self.bg_palette_ram);
        w.write_u8(self.bgpi);
        w.write_bytes(&self.obj_palette_ram);
        w.write_u8(self.obpi);
        w.write_bool(self.double_speed);
        w.write_bool(self.speed_switch_armed);
        w.write_u16(self.hdma_src);
        w.write_u16(self.hdma_dst);
        w.write_u8(self.hdma_blocks);
        w.write_bool(self.hdma_active);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        r.read_bytes_into(&mut self.bg_palette_ram)?;
        self.bgpi = r.read_u8()?;
        r.read_bytes_into(&mut self.obj_palette_ram)?;
        self.obpi = r.read_u8()?;
        self.double_speed = r.read_bool()?;
        self.speed_switch_armed = r.read_bool()?;
        self.hdma_src = r.read_u16()?;
        self.hdma_dst = r.read_u16()?;
        self.hdma_blocks = r.read_u8()?;
        self.hdma_active = r.read_bool()?;
        Some(())
    }

    pub fn reset_on_load(&mut self) {
        self.double_speed = false;
        self.speed_switch_armed = false;
        self.hdma_active = false;
    }

    pub fn perform_speed_switch(&mut self) -> bool {
        if self.speed_switch_armed {
            self.double_speed = !self.double_speed;
            self.speed_switch_armed = false;
            true
        } else {
            false
        }
    }

    pub fn read_key1(&self) -> u8 {
        let spd = if self.double_speed { 0x80 } else { 0x00 };
        let arm = if self.speed_switch_armed { 0x01 } else { 0x00 };
        spd | arm | 0x7E
    }

    pub fn write_key1(&mut self, val: u8) {
        self.speed_switch_armed = (val & 0x01) != 0;
    }

    pub fn read_bgpi(&self) -> u8 {
        self.bgpi | 0x40
    }

    pub fn write_bgpi(&mut self, val: u8) {
        self.bgpi = val;
    }

    pub fn read_bgpd(&self) -> u8 {
        self.bg_palette_ram[(self.bgpi & 0x3F) as usize]
    }

    pub fn write_bgpd(&mut self, val: u8) {
        let idx = (self.bgpi & 0x3F) as usize;
        self.bg_palette_ram[idx] = val;
        if (self.bgpi & 0x80) != 0 {
            self.bgpi = (self.bgpi & 0x80) | ((self.bgpi.wrapping_add(1)) & 0x3F);
        }
    }

    pub fn read_obpi(&self) -> u8 {
        self.obpi | 0x40
    }

    pub fn write_obpi(&mut self, val: u8) {
        self.obpi = val;
    }

    pub fn read_obpd(&self) -> u8 {
        self.obj_palette_ram[(self.obpi & 0x3F) as usize]
    }

    pub fn write_obpd(&mut self, val: u8) {
        let idx = (self.obpi & 0x3F) as usize;
        self.obj_palette_ram[idx] = val;
        if (self.obpi & 0x80) != 0 {
            self.obpi = (self.obpi & 0x80) | ((self.obpi.wrapping_add(1)) & 0x3F);
        }
    }

    pub fn read_hdma5(&self) -> u8 {
        if self.hdma_active {
            self.hdma_blocks & 0x7F
        } else {
            0xFF
        }
    }
}
