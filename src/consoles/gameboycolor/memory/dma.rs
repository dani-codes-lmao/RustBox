use super::CgbMemoryBus;

impl CgbMemoryBus {
    pub fn trigger_oam_dma(&mut self, val: u8) {
        let src_base = (val as u16) << 8;
        for i in 0..0xA0u16 {
            let byte = self.read_byte(src_base + i);
            self.oam[i as usize] = byte;
        }
        self.io[0x46] = val;
    }

    pub fn write_hdma5(&mut self, val: u8) {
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

    pub(super) fn copy_dma_block(&mut self) {
        let bank = self.vbk & 1;
        for i in 0..0x10u16 {
            let byte = self.read_byte(self.cgb.hdma_src.wrapping_add(i));
            let dst_idx = ((self.cgb.hdma_dst.wrapping_add(i)) & 0x1FFF) as usize;
            self.vram[bank][dst_idx] = byte;
        }
        self.cgb.hdma_src = self.cgb.hdma_src.wrapping_add(0x10);
        self.cgb.hdma_dst = 0x8000 | ((self.cgb.hdma_dst.wrapping_add(0x10)) & 0x1FFF);
    }
}
