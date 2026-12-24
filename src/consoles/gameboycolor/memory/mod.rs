mod cgb_io;

use crate::consoles::gameboy::apu::Apu;
use crate::consoles::gameboy::timer::Timer;
use cgb_io::CgbIoState;

pub struct CgbMemoryBus {
    rom: Vec<u8>,
    rom_bank: usize,
    ram_bank: usize,
    ram_enabled: bool,

    pub cgb_mode: bool,
    pub vram: [[u8; 0x2000]; 2], // 2x 8KB VRAM banks (VBK @ 0xFF4F)
    pub vbk: usize,
    wram: [[u8; 0x1000]; 8],     // 8x 4KB WRAM banks (SVBK @ 0xFF70)
    svbk: usize,
    eram: [[u8; 0x2000]; 16],    // Up to 128KB Cartridge RAM

    oam: [u8; 0xA0],
    pub io: [u8; 0x80],
    hram: [u8; 0x7F],
    pub ie: u8,
    pub keys: [bool; 16],

    pub cgb: CgbIoState,
    pub timer: Timer,
    pub apu: Apu,
}

impl CgbMemoryBus {
    pub fn new() -> Self {
        let mut io = [0; 0x80];
        io[0x40] = 0x91; // LCDC
        io[0x47] = 0xFC; // BGP
        io[0x48] = 0xFF; // OBP0
        io[0x49] = 0xFF; // OBP1

        Self {
            rom: vec![0; 0x8000],
            rom_bank: 1,
            ram_bank: 0,
            ram_enabled: false,
            cgb_mode: true,
            vram: [[0; 0x2000]; 2],
            vbk: 0,
            wram: [[0; 0x1000]; 8],
            svbk: 1,
            eram: [[0; 0x2000]; 16],
            oam: [0; 0xA0],
            io,
            hram: [0; 0x7F],
            ie: 0,
            keys: [false; 16],
            cgb: CgbIoState::new(),
            timer: Timer::new(),
            apu: Apu::new(),
        }
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.rom = data.to_vec();
        self.rom_bank = 1;
        self.ram_bank = 0;
        self.ram_enabled = false;
        self.vbk = 0;
        self.svbk = 1;
        self.cgb.reset_on_load();

        let cgb_flag = self.rom.get(0x0143).copied().unwrap_or(0);
        self.cgb_mode = (cgb_flag & 0x80) != 0;
    }

    pub fn is_double_speed(&self) -> bool {
        self.cgb.double_speed
    }

    pub fn perform_speed_switch(&mut self) -> bool {
        self.cgb.perform_speed_switch()
    }

    pub fn step_hdma_hblank(&mut self) {
        if !self.cgb.hdma_active {
            return;
        }
        self.copy_dma_block();
        if self.cgb.hdma_blocks == 0 {
            self.cgb.hdma_active = false;
            self.io[0x55] = 0xFF;
        } else {
            self.cgb.hdma_blocks -= 1;
            self.io[0x55] = self.cgb.hdma_blocks;
        }
    }

    fn copy_dma_block(&mut self) {
        let bank = self.vbk & 1;
        for i in 0..0x10u16 {
            let byte = self.read_byte(self.cgb.hdma_src.wrapping_add(i));
            let dst_idx = ((self.cgb.hdma_dst.wrapping_add(i)) & 0x1FFF) as usize;
            self.vram[bank][dst_idx] = byte;
        }
        self.cgb.hdma_src = self.cgb.hdma_src.wrapping_add(0x10);
        self.cgb.hdma_dst = 0x8000 | ((self.cgb.hdma_dst.wrapping_add(0x10)) & 0x1FFF);
    }

    fn read_joypad(&self) -> u8 {
        let select = self.io[0x00];
        let mut res = 0xCF | (select & 0x30);

        if (select & 0x10) == 0 {
            if self.keys[9] { res &= !0x01; } // Right (D)
            if self.keys[7] { res &= !0x02; } // Left (A)
            if self.keys[5] { res &= !0x04; } // Up (W)
            if self.keys[8] { res &= !0x08; } // Down (S)
        }
        if (select & 0x20) == 0 {
            if self.keys[0] { res &= !0x01; }  // A (X)
            if self.keys[10] { res &= !0x02; } // B (Z)
            if self.keys[14] { res &= !0x04; } // Select (F)
            if self.keys[13] { res &= !0x08; } // Start (R)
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
            0x8000..=0x9FFF => self.vram[self.vbk & 1][(addr - 0x8000) as usize],
            0xA000..=0xBFFF => {
                if self.ram_enabled {
                    self.eram[self.ram_bank & 0x0F][(addr - 0xA000) as usize]
                } else {
                    0xFF
                }
            }
            0xC000..=0xCFFF => self.wram[0][(addr - 0xC000) as usize],
            0xD000..=0xDFFF => self.wram[self.svbk][(addr - 0xD000) as usize],
            0xE000..=0xEFFF => self.wram[0][(addr - 0xE000) as usize],
            0xF000..=0xFDFF => self.wram[self.svbk][(addr - 0xF000) as usize],
            0xFE00..=0xFE9F => self.oam[(addr - 0xFE00) as usize],
            0xFF00 => self.read_joypad(),
            0xFF04 => self.timer.read_div(),
            0xFF05 => self.timer.tima,
            0xFF06 => self.timer.tma,
            0xFF07 => self.timer.tac | 0xF8,
            0xFF0F => self.io[0x0F] | 0xE0,
            0xFF10..=0xFF3F => self.apu.read_byte(addr),
            0xFF4D => self.cgb.read_key1(),
            0xFF4F => (self.vbk as u8) | 0xFE,
            0xFF55 => self.cgb.read_hdma5(),
            0xFF68 => self.cgb.read_bgpi(),
            0xFF69 => self.cgb.read_bgpd(),
            0xFF6A => self.cgb.read_obpi(),
            0xFF6B => self.cgb.read_obpd(),
            0xFF70 => (self.svbk as u8) | 0xF8,
            0xFF01..=0xFF7F => self.io[(addr - 0xFF00) as usize],
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize],
            0xFFFF => self.ie,
            _ => 0xFF,
        }
    }

    pub fn write_byte(&mut self, addr: u16, val: u8) {
        match addr {
            0x0000..=0x1FFF => {
                self.ram_enabled = (val & 0x0F) == 0x0A;
            }
            0x2000..=0x2FFF => {
                let bank = (self.rom_bank & 0x100) | (val as usize);
                self.rom_bank = if bank == 0 { 1 } else { bank };
            }
            0x3000..=0x3FFF => {
                let cart_type = self.rom.get(0x0147).copied().unwrap_or(0);
                if matches!(cart_type, 0x19..=0x1E) {
                    self.rom_bank = (self.rom_bank & 0xFF) | (((val & 0x01) as usize) << 8);
                } else {
                    let bank = (val as usize) & 0x7F;
                    self.rom_bank = if bank == 0 { 1 } else { bank };
                }
            }
            0x4000..=0x5FFF => {
                self.ram_bank = (val as usize) & 0x0F;
            }
            0x8000..=0x9FFF => self.vram[self.vbk & 1][(addr - 0x8000) as usize] = val,
            0xA000..=0xBFFF => {
                if self.ram_enabled {
                    self.eram[self.ram_bank & 0x0F][(addr - 0xA000) as usize] = val;
                }
            }
            0xC000..=0xCFFF => self.wram[0][(addr - 0xC000) as usize] = val,
            0xD000..=0xDFFF => self.wram[self.svbk][(addr - 0xD000) as usize] = val,
            0xE000..=0xEFFF => self.wram[0][(addr - 0xE000) as usize] = val,
            0xF000..=0xFDFF => self.wram[self.svbk][(addr - 0xF000) as usize] = val,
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
            0xFF4D => self.cgb.write_key1(val),
            0xFF4F => self.vbk = (val & 0x01) as usize,
            0xFF51 => self.cgb.hdma_src = (self.cgb.hdma_src & 0x00FF) | ((val as u16) << 8),
            0xFF52 => self.cgb.hdma_src = (self.cgb.hdma_src & 0xFF00) | ((val & 0xF0) as u16),
            0xFF53 => {
                self.cgb.hdma_dst =
                    0x8000 | (self.cgb.hdma_dst & 0x00FF) | (((val & 0x1F) as u16) << 8)
            }
            0xFF54 => self.cgb.hdma_dst = (self.cgb.hdma_dst & 0xFF00) | ((val & 0xF0) as u16),
            0xFF55 => {
                let blocks = (val & 0x7F) + 1;
                if (val & 0x80) == 0 {
                    if self.cgb.hdma_active {
                        self.cgb.hdma_active = false;
                        self.io[0x55] = val | 0x80;
                    } else {
                        for _ in 0..blocks {
                            self.copy_dma_block();
                        }
                        self.io[0x55] = 0xFF;
                    }
                } else {
                    self.cgb.hdma_blocks = val & 0x7F;
                    self.cgb.hdma_active = true;
                    self.io[0x55] = self.cgb.hdma_blocks;
                }
            }
            0xFF68 => self.cgb.write_bgpi(val),
            0xFF69 => self.cgb.write_bgpd(val),
            0xFF6A => self.cgb.write_obpi(val),
            0xFF6B => self.cgb.write_obpd(val),
            0xFF70 => {
                let bank = (val & 0x07) as usize;
                self.svbk = if bank == 0 { 1 } else { bank };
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

    pub fn read_oam(&self, idx: usize) -> u8 {
        self.oam[idx]
    }
}
