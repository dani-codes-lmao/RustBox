use super::apu::Apu;
use super::timer::Timer;
use crate::save_files::{expected_save_len, has_battery_ram};
use crate::state_codec::{StateReader, StateWriter};

pub struct MemoryBus {
    rom: Vec<u8>,
    rom_bank: usize,
    pub vram: [u8; 0x2000],
    eram: [u8; 0x2000],
    pub eram_dirty: bool,
    wram: [u8; 0x2000],
    oam: [u8; 0xA0],
    pub io: [u8; 0x80],
    hram: [u8; 0x7F],
    pub ie: u8,
    pub keys: [bool; 16],
    pub timer: Timer,
    pub apu: Apu,
}

impl MemoryBus {
    pub fn new() -> Self {
        let mut io = [0; 0x80];
        io[0x40] = 0x91;
        io[0x47] = 0xFC;
        io[0x48] = 0xFF;
        io[0x49] = 0xFF;

        Self {
            rom: vec![0; 0x8000],
            rom_bank: 1,
            vram: [0; 0x2000],
            eram: [0; 0x2000],
            eram_dirty: false,
            wram: [0; 0x2000],
            oam: [0; 0xA0],
            io,
            hram: [0; 0x7F],
            ie: 0,
            keys: [false; 16],
            timer: Timer::new(),
            apu: Apu::new(),
        }
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_usize(self.rom_bank);
        w.write_bytes(&self.vram);
        w.write_bytes(&self.eram);
        w.write_bytes(&self.wram);
        w.write_bytes(&self.oam);
        w.write_bytes(&self.io);
        w.write_bytes(&self.hram);
        w.write_u8(self.ie);
        self.timer.write_state(w);
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        self.rom_bank = r.read_usize()?;
        r.read_bytes_into(&mut self.vram)?;
        r.read_bytes_into(&mut self.eram)?;
        r.read_bytes_into(&mut self.wram)?;
        r.read_bytes_into(&mut self.oam)?;
        r.read_bytes_into(&mut self.io)?;
        r.read_bytes_into(&mut self.hram)?;
        self.ie = r.read_u8()?;
        self.timer.read_state(r)?;
        self.eram_dirty = true;
        Some(())
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.rom = data.to_vec();
        self.rom_bank = 1;
        self.eram.fill(0);
        self.eram_dirty = false;
    }

    pub fn has_battery(&self) -> bool {
        has_battery_ram(&self.rom)
    }

    pub fn export_eram(&self) -> Option<Vec<u8>> {
        if !self.has_battery() {
            return None;
        }
        let len = expected_save_len(&self.rom).min(self.eram.len());
        if len == 0 {
            return None;
        }
        Some(self.eram[..len].to_vec())
    }

    pub fn import_eram(&mut self, data: &[u8]) {
        let copy_len = data.len().min(self.eram.len());
        self.eram[..copy_len].copy_from_slice(&data[..copy_len]);
        self.eram_dirty = false;
    }

    fn read_joypad(&self) -> u8 {
        let select = self.io[0x00];
        let mut res = 0xCF | (select & 0x30);

        if (select & 0x10) == 0 {
            if self.keys[9] {
                res &= !0x01;
            }
            if self.keys[7] {
                res &= !0x02;
            }
            if self.keys[5] {
                res &= !0x04;
            }
            if self.keys[8] {
                res &= !0x08;
            }
        }
        if (select & 0x20) == 0 {
            if self.keys[0] {
                res &= !0x01;
            }
            if self.keys[10] {
                res &= !0x02;
            }
            if self.keys[14] {
                res &= !0x04;
            }
            if self.keys[13] {
                res &= !0x08;
            }
        }
        res
    }

    pub fn read_byte(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x3FFF => self.rom.get(addr as usize).copied().unwrap_or(0xFF),
            0x4000..=0x7FFF => {
                let offset = (self.rom_bank * 0x4000) + ((addr - 0x4000) as usize);
                self.rom.get(offset).copied().unwrap_or(0xFF)
            }
            0x8000..=0x9FFF => self.vram[(addr - 0x8000) as usize],
            0xA000..=0xBFFF => self.eram[(addr - 0xA000) as usize],
            0xC000..=0xDFFF => self.wram[(addr - 0xC000) as usize],
            0xE000..=0xFDFF => self.wram[(addr - 0xE000) as usize],
            0xFE00..=0xFE9F => self.oam[(addr - 0xFE00) as usize],
            0xFF00 => self.read_joypad(),
            0xFF04 => self.timer.read_div(),
            0xFF05 => self.timer.tima,
            0xFF06 => self.timer.tma,
            0xFF07 => self.timer.tac | 0xF8,
            0xFF0F => self.io[0x0F] | 0xE0,
            0xFF10..=0xFF3F => self.apu.read_byte(addr),
            0xFF01..=0xFF7F => self.io[(addr - 0xFF00) as usize],
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize],
            0xFFFF => self.ie,
            _ => 0xFF,
        }
    }

    pub fn write_byte(&mut self, addr: u16, val: u8) {
        match addr {
            0x2000..=0x3FFF => {
                let bank = (val as usize) & 0x7F;
                self.rom_bank = if bank == 0 { 1 } else { bank };
            }
            0x8000..=0x9FFF => self.vram[(addr - 0x8000) as usize] = val,
            0xA000..=0xBFFF => {
                let idx = (addr - 0xA000) as usize;
                if self.eram[idx] != val {
                    self.eram[idx] = val;
                    self.eram_dirty = true;
                }
            }
            0xC000..=0xDFFF => self.wram[(addr - 0xC000) as usize] = val,
            0xE000..=0xFDFF => self.wram[(addr - 0xE000) as usize] = val,
            0xFE00..=0xFE9F => self.oam[(addr - 0xFE00) as usize] = val,
            0xFF00 => self.io[0x00] = val & 0x30,
            0xFF04 => self.timer.reset_div(),
            0xFF05 => self.timer.tima = val,
            0xFF06 => self.timer.tma = val,
            0xFF07 => self.timer.tac = val & 0x07,
            0xFF10..=0xFF3F => self.apu.write_byte(addr, val),
            0xFF46 => {
                let src_base = (val as u16) << 8;
                for i in 0..0xA0u16 {
                    let byte = self.read_byte(src_base + i);
                    self.oam[i as usize] = byte;
                }
                self.io[0x46] = val;
            }
            0xFF01..=0xFF7F => self.io[(addr - 0xFF00) as usize] = val,
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize] = val,
            0xFFFF => self.ie = val,
            _ => {}
        }
    }

    pub fn read_word(&self, addr: u16) -> u16 {
        let lo = self.read_byte(addr) as u16;
        let hi = self.read_byte(addr.wrapping_add(1)) as u16;
        (hi << 8) | lo
    }

    pub fn write_word(&mut self, addr: u16, val: u16) {
        self.write_byte(addr, (val & 0xFF) as u8);
        self.write_byte(addr.wrapping_add(1), (val >> 8) as u8);
    }
}
