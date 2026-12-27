use super::super::addressing::AddrMode;
use super::super::Cpu6507;
use crate::consoles::atari2600::bus::AtariBus;

impl Cpu6507 {
    fn lda(&mut self, bus: &mut AtariBus, mode: AddrMode, base: u32) -> u32 {
        let (addr, page_cross) = self.fetch_operand_addr(bus, mode);
        self.a = bus.read(addr);
        self.update_zn(self.a);
        base + if page_cross { 1 } else { 0 }
    }

    fn ldx(&mut self, bus: &mut AtariBus, mode: AddrMode, base: u32) -> u32 {
        let (addr, page_cross) = self.fetch_operand_addr(bus, mode);
        self.x = bus.read(addr);
        self.update_zn(self.x);
        base + if page_cross { 1 } else { 0 }
    }

    fn ldy(&mut self, bus: &mut AtariBus, mode: AddrMode, base: u32) -> u32 {
        let (addr, page_cross) = self.fetch_operand_addr(bus, mode);
        self.y = bus.read(addr);
        self.update_zn(self.y);
        base + if page_cross { 1 } else { 0 }
    }

    fn sta(&mut self, bus: &mut AtariBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        bus.write(addr, self.a);
        cycles
    }

    fn stx(&mut self, bus: &mut AtariBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        bus.write(addr, self.x);
        cycles
    }

    fn sty(&mut self, bus: &mut AtariBus, mode: AddrMode, cycles: u32) -> u32 {
        let (addr, _) = self.fetch_operand_addr(bus, mode);
        bus.write(addr, self.y);
        cycles
    }

    pub(super) fn exec_load_store(&mut self, bus: &mut AtariBus, op: u8) -> Option<u32> {
        let cycles = match op {
            0xA9 => self.lda(bus, AddrMode::Imm, 2),
            0xA5 => self.lda(bus, AddrMode::Zp, 3),
            0xB5 => self.lda(bus, AddrMode::ZpX, 4),
            0xAD => self.lda(bus, AddrMode::Abs, 4),
            0xBD => self.lda(bus, AddrMode::AbsX, 4),
            0xB9 => self.lda(bus, AddrMode::AbsY, 4),
            0xA1 => self.lda(bus, AddrMode::IndX, 6),
            0xB1 => self.lda(bus, AddrMode::IndY, 5),

            0xA2 => self.ldx(bus, AddrMode::Imm, 2),
            0xA6 => self.ldx(bus, AddrMode::Zp, 3),
            0xB6 => self.ldx(bus, AddrMode::ZpY, 4),
            0xAE => self.ldx(bus, AddrMode::Abs, 4),
            0xBE => self.ldx(bus, AddrMode::AbsY, 4),

            0xA0 => self.ldy(bus, AddrMode::Imm, 2),
            0xA4 => self.ldy(bus, AddrMode::Zp, 3),
            0xB4 => self.ldy(bus, AddrMode::ZpX, 4),
            0xAC => self.ldy(bus, AddrMode::Abs, 4),
            0xBC => self.ldy(bus, AddrMode::AbsX, 4),

            0x85 => self.sta(bus, AddrMode::Zp, 3),
            0x95 => self.sta(bus, AddrMode::ZpX, 4),
            0x8D => self.sta(bus, AddrMode::Abs, 4),
            0x9D => self.sta(bus, AddrMode::AbsX, 5),
            0x99 => self.sta(bus, AddrMode::AbsY, 5),
            0x81 => self.sta(bus, AddrMode::IndX, 6),
            0x91 => self.sta(bus, AddrMode::IndY, 6),

            0x86 => self.stx(bus, AddrMode::Zp, 3),
            0x96 => self.stx(bus, AddrMode::ZpY, 4),
            0x8E => self.stx(bus, AddrMode::Abs, 4),

            0x84 => self.sty(bus, AddrMode::Zp, 3),
            0x94 => self.sty(bus, AddrMode::ZpX, 4),
            0x8C => self.sty(bus, AddrMode::Abs, 4),

            0xAA => {
                self.x = self.a;
                self.update_zn(self.x);
                2
            }
            0xA8 => {
                self.y = self.a;
                self.update_zn(self.y);
                2
            }
            0xBA => {
                self.x = self.sp;
                self.update_zn(self.x);
                2
            }
            0x8A => {
                self.a = self.x;
                self.update_zn(self.a);
                2
            }
            0x9A => {
                self.sp = self.x;
                2
            }
            0x98 => {
                self.a = self.y;
                self.update_zn(self.a);
                2
            }

            0x48 => {
                self.push_byte(bus, self.a);
                3
            }
            0x08 => {
                self.push_byte(bus, self.status | 0x30);
                3
            }
            0x68 => {
                self.a = self.pop_byte(bus);
                self.update_zn(self.a);
                4
            }
            0x28 => {
                let val = self.pop_byte(bus);
                self.status = (val & 0xEF) | 0x20;
                4
            }
            _ => return None,
        };
        Some(cycles)
    }
}
