pub mod mappers;

use crate::state_codec::{StateReader, StateWriter};
use mappers::{MapperState, Mirroring};

pub struct Cartridge {
    prg_rom: Vec<u8>,
    chr_mem: Vec<u8>,
    chr_is_ram: bool,
    prg_ram: [u8; 0x2000],
    pub has_battery: bool,
    pub sram_dirty: bool,
    pub mapper: MapperState,
}

impl Cartridge {
    pub fn empty() -> Self {
        Self {
            prg_rom: vec![0; 0x8000],
            chr_mem: vec![0; 0x2000],
            chr_is_ram: true,
            prg_ram: [0; 0x2000],
            has_battery: false,
            sram_dirty: false,
            mapper: MapperState::new(0, Mirroring::Horizontal, 2, 0),
        }
    }

    pub fn from_ines(data: &[u8]) -> Self {
        if data.len() < 16 || &data[0..4] != b"NES\x1A" {
            return Self::empty();
        }

        let prg_banks = (data[4] as usize).max(1);
        let chr_banks = data[5] as usize;
        let flags6 = data[6];
        let flags7 = data[7];

        let has_trainer = (flags6 & 0x04) != 0;
        let has_battery = (flags6 & 0x02) != 0;
        let mirroring = if (flags6 & 0x08) != 0 {
            Mirroring::FourScreen
        } else if (flags6 & 0x01) != 0 {
            Mirroring::Vertical
        } else {
            Mirroring::Horizontal
        };

        let mapper_id = (flags7 & 0xF0) | (flags6 >> 4);
        let mut offset = 16 + if has_trainer { 512 } else { 0 };

        let prg_size = prg_banks * 0x4000;
        let mut prg_rom = vec![0; prg_size];
        if offset < data.len() {
            let take = (data.len() - offset).min(prg_size);
            prg_rom[..take].copy_from_slice(&data[offset..offset + take]);
            offset += take;
        }

        let chr_is_ram = chr_banks == 0;
        let chr_size = if chr_is_ram {
            if mapper_id == 30 {
                0x8000
            } else {
                0x2000
            }
        } else {
            chr_banks * 0x2000
        };
        let mut chr_mem = vec![0; chr_size];
        if !chr_is_ram && offset < data.len() {
            let take = (data.len() - offset).min(chr_size);
            chr_mem[..take].copy_from_slice(&data[offset..offset + take]);
        }

        Self {
            prg_rom,
            chr_mem,
            chr_is_ram,
            prg_ram: [0; 0x2000],
            has_battery,
            sram_dirty: false,
            mapper: MapperState::new(mapper_id, mirroring, prg_banks, chr_banks),
        }
    }

    pub fn cpu_read(&self, addr: u16) -> u8 {
        match addr {
            0x6000..=0x7FFF => self.prg_ram[(addr - 0x6000) as usize],
            0x8000..=0xFFFF => {
                let idx = self.mapper.map_prg_addr(addr, self.prg_rom.len());
                self.prg_rom.get(idx).copied().unwrap_or(0)
            }
            _ => 0,
        }
    }

    pub fn cpu_write(&mut self, addr: u16, val: u8) {
        match addr {
            0x6000..=0x7FFF => {
                let idx = (addr - 0x6000) as usize;
                if self.prg_ram[idx] != val {
                    self.prg_ram[idx] = val;
                    self.sram_dirty = true;
                }
            }
            0x8000..=0xFFFF => self.mapper.write_prg(addr, val),
            _ => {}
        }
    }

    pub fn ppu_read(&self, addr: u16) -> u8 {
        let idx = self.mapper.map_chr_addr(addr, self.chr_mem.len());
        self.chr_mem.get(idx).copied().unwrap_or(0)
    }

    pub fn ppu_write(&mut self, addr: u16, val: u8) {
        if self.chr_is_ram {
            let idx = self.mapper.map_chr_addr(addr, self.chr_mem.len());
            if let Some(byte) = self.chr_mem.get_mut(idx) {
                *byte = val;
            }
        }
    }

    pub fn export_sram(&self) -> Option<Vec<u8>> {
        if !self.has_battery {
            return None;
        }
        Some(self.prg_ram.to_vec())
    }

    pub fn import_sram(&mut self, data: &[u8]) {
        let take = data.len().min(self.prg_ram.len());
        self.prg_ram[..take].copy_from_slice(&data[..take]);
        self.sram_dirty = false;
    }

    pub fn write_state(&self, w: &mut StateWriter) {
        w.write_bytes(&self.prg_ram);
        self.mapper.write_state(w);
        if self.chr_is_ram {
            w.write_bytes(&self.chr_mem);
        }
    }

    pub fn read_state(&mut self, r: &mut StateReader) -> Option<()> {
        r.read_bytes_into(&mut self.prg_ram)?;
        self.mapper.read_state(r)?;
        if self.chr_is_ram {
            r.read_bytes_into(&mut self.chr_mem)?;
        }
        self.sram_dirty = true;
        Some(())
    }
}
