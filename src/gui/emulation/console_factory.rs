use crate::consoles::atari2600::Atari2600;
use crate::consoles::chip8::Chip8;
use crate::consoles::gameboy::GameBoy;
use crate::consoles::gameboycolor::GameBoyColor;
use crate::consoles::magnavoxodyssey::MagnavoxOdyssey;
use crate::consoles::nes::Nes;
use crate::core::Console;
use crate::gui::ConsoleType;

pub fn create_console(target: ConsoleType, palette: [u32; 4]) -> Box<dyn Console> {
    let mut console: Box<dyn Console> = match target {
        ConsoleType::Chip8 => Box::new(Chip8::new()),
        ConsoleType::GameBoy => Box::new(GameBoy::new()),
        ConsoleType::GameBoyColor => Box::new(GameBoyColor::new()),
        ConsoleType::Nes => Box::new(Nes::new()),
        ConsoleType::Atari2600 => Box::new(Atari2600::new()),
        ConsoleType::MagnavoxOdyssey => Box::new(MagnavoxOdyssey::new()),
    };
    console.set_palette(palette);
    console
}
