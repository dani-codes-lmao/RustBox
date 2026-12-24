pub struct MemoryBus {
    rom: Vec<u8>,
    pub vram: [u8; 0x2000],
    eram: [u8; 0x2000],
    wram: [u8; 0x2000],
    oam: [u8; 0xA0],
    pub io: [u8; 0x80],
    hram: [u8; 0x7F],
    pub ie: u8,
    pub keys: [bool; 16],
}

impl MemoryBus {
    pub fn new() -> Self {
        let mut io = [0; 0x80];
        // Post-boot hardware defaults so games enable LCD & palette right away
        io[0x40] = 0x91; // LCDC: LCD On, BG On, 0x8000 tile data
        io[0x47] = 0xFC; // BGP: Standard 4-shade palette
        io[0x48] = 0xFF; // OBP0
        io[0x49] = 0xFF; // OBP1

        Self {
            rom: vec![0; 0x8000],
            vram: [0; 0x2000],
            eram: [0; 0x2000],
            wram: [0; 0x2000],
            oam: [0; 0xA0],
            io,
            hram: [0; 0x7F],
            ie: 0,
            keys: [false; 16],
        }
    }

    pub fn load_rom(&mut self, data: &[u8]) {
        self.rom = data.to_vec();
    }

    fn read_joypad(&self) -> u8 {
        let select = self.io[0x00];
        let mut res = 0xCF | (select & 0x30);

        // Key indices from gui.rs poll_keys:
        // 0:X(A), 4:Q, 5:W(Up), 6:E, 7:A(Left), 8:S(Down), 9:D(Right), 10:Z(B), 13:R(Start), 14:F(Select)
        if (select & 0x10) == 0 {
            // Direction keys selected (active-low: 0 = pressed)
            if self.keys[9] { res &= !0x01; } // Right (D)
            if self.keys[7] { res &= !0x02; } // Left (A)
            if self.keys[5] { res &= !0x04; } // Up (W)
            if self.keys[8] { res &= !0x08; } // Down (S)
        }
        if (select & 0x20) == 0 {
            // Action buttons selected (active-low: 0 = pressed)
            if self.keys[0] { res &= !0x01; }  // A (X)
            if self.keys[10] { res &= !0x02; } // B (Z)
            if self.keys[14] { res &= !0x04; } // Select (F)
            if self.keys[13] { res &= !0x08; } // Start (R)
        }
        res
    }

    pub fn read_byte(&self, addr: u16) -> u8 {
        match addr {
            0x0000..=0x7FFF => self.rom.get(addr as usize).copied().unwrap_or(0xFF),
            0x8000..=0x9FFF => self.vram[(addr - 0x8000) as usize],
            0xA000..=0xBFFF => self.eram[(addr - 0xA000) as usize],
            0xC000..=0xDFFF => self.wram[(addr - 0xC000) as usize],
            0xE000..=0xFDFF => self.wram[(addr - 0xE000) as usize],
            0xFE00..=0xFE9F => self.oam[(addr - 0xFE00) as usize],
            0xFF00 => self.read_joypad(),
            0xFF01..=0xFF7F => self.io[(addr - 0xFF00) as usize],
            0xFF80..=0xFFFE => self.hram[(addr - 0xFF80) as usize],
            0xFFFF => self.ie,
            _ => 0xFF,
        }
    }

    pub fn write_byte(&mut self, addr: u16, val: u8) {
        match addr {
            0x8000..=0x9FFF => self.vram[(addr - 0x8000) as usize] = val,
            0xA000..=0xBFFF => self.eram[(addr - 0xA000) as usize] = val,
            0xC000..=0xDFFF => self.wram[(addr - 0xC000) as usize] = val,
            0xE000..=0xFDFF => self.wram[(addr - 0xE000) as usize] = val,
            0xFE00..=0xFE9F => self.oam[(addr - 0xFE00) as usize] = val,
            0xFF00 => self.io[0x00] = val & 0x30,
            0xFF46 => {
                // OAM DMA Transfer: copy 160 bytes from (val << 8) to 0xFE00..0xFE9F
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
