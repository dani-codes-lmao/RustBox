pub mod presets;

use presets::{JumperCardConfig, OFFICIAL_CARDS};

pub fn parse_card_rom(data: &[u8]) -> JumperCardConfig {
    // Supports:
    // 1. Text .ody / .odyssey files starting with "CARD=1".."CARD=12" or a single byte 1..=12
    // 2. Fallback to Card #1 (Table Tennis) if empty or unrecognized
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
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(rest) = trimmed.strip_prefix("CARD=") {
                if let Ok(num) = rest.trim().parse::<u8>() {
                    if (1..=12).contains(&num) {
                        return OFFICIAL_CARDS[(num - 1) as usize];
                    }
                }
            }
        }
        // Also match card number anywhere in title/header
        for card in &OFFICIAL_CARDS {
            let tag = format!("#{}", card.card_number);
            if text.contains(&tag) {
                return *card;
            }
        }
    }

    OFFICIAL_CARDS[0]
}
