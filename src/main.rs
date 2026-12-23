mod consoles;
mod core;

use consoles::chip8::Chip8;
use core::Console;
use minifb::{Key, Scale, Window, WindowOptions};
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: cargo run -- <path_to_rom>");
        return;
    }

    let rom_data = fs::read(&args[1]).expect("Failed to read ROM file");

    // Easily swap cores here based on file extension later! (e.g., .ch8, .gb, .nes)
    let mut active_console: Box<dyn Console> = Box::new(Chip8::new());
    active_console.load_rom(&rom_data);

    let (width, height) = active_console.resolution();
    let mut window = Window::new(
        "Rust Multi-Console Emulator",
        width,
        height,
        WindowOptions {
            scale: Scale::X16, // Upscale 64x32 so it's visible
            ..WindowOptions::default()
        },
    )
    .expect("Unable to open window");

    window.set_target_fps(60);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        // Map keyboard to 16-key hex pad
        let keys = [
            window.is_key_down(Key::X),    // 0
            window.is_key_down(Key::Key1), // 1
            window.is_key_down(Key::Key2), // 2
            window.is_key_down(Key::Key3), // 3
            window.is_key_down(Key::Q),    // 4
            window.is_key_down(Key::W),    // 5
            window.is_key_down(Key::E),    // 6
            window.is_key_down(Key::A),    // 7
            window.is_key_down(Key::S),    // 8
            window.is_key_down(Key::D),    // 9
            window.is_key_down(Key::Z),    // A
            window.is_key_down(Key::C),    // B
            window.is_key_down(Key::Key4), // C
            window.is_key_down(Key::R),    // D
            window.is_key_down(Key::F),    // E
            window.is_key_down(Key::V),    // F
        ];

        active_console.set_keys(&keys);
        active_console.tick_frame();

        window
            .update_with_buffer(active_console.get_frame_buffer(), width, height)
            .unwrap();
    }
}
