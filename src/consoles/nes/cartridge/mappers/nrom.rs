pub struct NromState {
    prg_banks: usize,
}

impl NromState {
    pub fn new(prg_banks: usize) -> Self {
        Self {
            prg_banks: prg_banks.max(1),
        }
    }

    pub fn map_prg(&self, addr: u16) -> usize {
        let offset = (addr.saturating_sub(0x8000)) as usize;
        if self.prg_banks == 1 {
            offset & 0x3FFF
        } else {
            offset & 0x7FFF
        }
    }
}
