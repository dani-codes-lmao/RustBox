pub mod presets;

use presets::{JumperCardConfig, OFFICIAL_CARDS};

pub fn parse_card_rom(data: &[u8]) -> JumperCardConfig {
    if data.is_empty() {
        return OFFICIAL_CARDS[0];
    }

    if data.len() <= 4 {
        let num = data[0];
        if (1..=12).contains(&num) {
            return OFFICIAL_CARDS[(num - 1) as usize];
        }
    }

    if let Ok(text) = std::str::from_utf8(data) {
        // Extract first integer 1..=12 anywhere in the file (supports "CARD=10", "#10", "Card 10", or "10")
        let mut num_acc = 0u32;
        let mut in_digits = false;
        for ch in text.chars() {
            if let Some(d) = ch.to_digit(10) {
                in_digits = true;
                num_acc = num_acc * 10 + d;
            } else if in_digits {
                if (1..=12).contains(&num_acc) {
                    return OFFICIAL_CARDS[(num_acc - 1) as usize];
                }
                num_acc = 0;
                in_digits = false;
            }
        }
        if in_digits && (1..=12).contains(&num_acc) {
            return OFFICIAL_CARDS[(num_acc - 1) as usize];
        }
    }

    OFFICIAL_CARDS[0]
}
