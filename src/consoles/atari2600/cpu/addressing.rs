use crate::consoles::atari2600::bus::AtariBus;
use crate::consoles::atari2600::cpu::Cpu6507;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AddrMode {
    Imm,
    Zp,
    ZpX,
    ZpY,
    Rel,
    Abs,
    AbsX,
    AbsY,
    Ind,
    IndX,
    IndY,
}

impl Cpu6507 {
    pub fn resolve_addr(&mut self, mode: AddrMode, bus: &mut AtariBus) -> (u16, bool) {
        match mode {
            AddrMode::Imm => {
                let addr = self.pc;
                self.pc = self.pc.wrapping_add(1) & 0x1FFF;
                (addr, false)
            }
            AddrMode::Zp => {
                let zp = self.fetch_byte(bus) as u16;
                (zp, false)
            }
            AddrMode::ZpX => {
                let base = self.fetch_byte(bus);
                (base.wrapping_add(self.x) as u16, false)
            }
            AddrMode::ZpY => {
                let base = self.fetch_byte(bus);
                (base.wrapping_add(self.y) as u16, false)
            }
            AddrMode::Rel => {
                let offset = self.fetch_byte(bus) as i8 as i16;
                let target = self.pc.wrapping_add(offset as u16) & 0x1FFF;
                let crossed = (self.pc & 0xFF00) != (target & 0xFF00);
                (target, crossed)
            }
            AddrMode::Abs => {
                let addr = self.fetch_word(bus) & 0x1FFF;
                (addr, false)
            }
            AddrMode::AbsX => {
                let base = self.fetch_word(bus);
                let addr = base.wrapping_add(self.x as u16);
                let crossed = (base & 0xFF00) != (addr & 0xFF00);
                (addr & 0x1FFF, crossed)
            }
            AddrMode::AbsY => {
                let base = self.fetch_word(bus);
                let addr = base.wrapping_add(self.y as u16);
                let crossed = (base & 0xFF00) != (addr & 0xFF00);
                (addr & 0x1FFF, crossed)
            }
            AddrMode::Ind => {
                let ptr = self.fetch_word(bus);
                let lo = bus.read(ptr) as u16;
                // Classic 6502 page-boundary wrap bug on indirect JMP
                let hi_addr = (ptr & 0xFF00) | ((ptr.wrapping_add(1)) & 0x00FF);
                let hi = bus.read(hi_addr) as u16;
                (((hi << 8) | lo) & 0x1FFF, false)
            }
            AddrMode::IndX => {
                let base = self.fetch_byte(bus).wrapping_add(self.x);
                let lo = bus.read(base as u16) as u16;
                let hi = bus.read(base.wrapping_add(1) as u16) as u16;
                (((hi << 8) | lo) & 0x1FFF, false)
            }
            AddrMode::IndY => {
                let zp = self.fetch_byte(bus);
                let lo = bus.read(zp as u16) as u16;
                let hi = bus.read(zp.wrapping_add(1) as u16) as u16;
                let base = (hi << 8) | lo;
                let addr = base.wrapping_add(self.y as u16);
                let crossed = (base & 0xFF00) != (addr & 0xFF00);
                (addr & 0x1FFF, crossed)
            }
        }
    }
}

