use super::CgbMemoryBus;
use crate::save_files::{expected_save_len, has_battery_ram};

impl CgbMemoryBus {
    pub fn has_battery(&self) -> bool {
        has_battery_ram(&self.rom)
    }

    pub fn export_eram(&self) -> Option<Vec<u8>> {
        if !self.has_battery() {
            return None;
        }
        let target_len = expected_save_len(&self.rom).min(16 * 0x2000);
        if target_len == 0 {
            return None;
        }
        let mut flat = Vec::with_capacity(target_len);
        for bank in &self.eram {
            if flat.len() >= target_len {
                break;
            }
            let take = (target_len - flat.len()).min(bank.len());
            flat.extend_from_slice(&bank[..take]);
        }
        Some(flat)
    }

    pub fn import_eram(&mut self, data: &[u8]) {
        let mut offset = 0;
        for bank in &mut self.eram {
            if offset >= data.len() {
                break;
            }
            let take = (data.len() - offset).min(bank.len());
            bank[..take].copy_from_slice(&data[offset..offset + take]);
            offset += take;
        }
        self.eram_dirty = false;
    }
}
