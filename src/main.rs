mod consoles;
mod core;

use consoles::{chip8::Chip8, gameboy::GameBoy};
use core::Console;
use minifb::{Key, Scale, Window, WindowOptions};
use rfd::FileDialog;
use std::fs;

fn main() {
    // Open native OS file picker
    let file_path = FileDialog::new()
        .add_filter("Console ROMs", &["ch8", "gb"])
        .set_title("Select a ROM to Play")
        .pick_file();

    let path = match file_path {
        Some(p) => p,
        None => return, // User closed the dialog
    };

    let rom_data = fs::read(&path).expect("Failed to read ROM file");
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_lowercase();

    // Route to the right console core & pick a good window scale
    let (mut active_console, scale): (Box<dyn Console>, Scale) = match ext.as_str() {
        "ch8" => (Box::new(Chip8::new()), Scale::X16),
        "gb" => (Box::new(GameBoy::new()), Scale::X4),
        _ => panic!("Unsupported ROM format: .{}", ext),
    };

    active_console.load_rom(&rom_data);

    let (width, height) = active_console.resolution();
    let mut window = Window::new(
        &format!("Rust Multi-Emu - {}", path.file_name().unwrap().to_string_lossy()),
        width,
        height,
        WindowOptions {
            scale,
            ..WindowOptions::default()
        },
    )
    .expect("Unable to open window");

    window.set_target_fps(60);

    while window.is_open() && !window.is_key_down(Key::Escape) {
        let keys = [
            window.is_key_down(Key::X),
            window.is_key_down(Key::Key1),
            window.is_key_down(Key::Key2),
            window.is_key_down(Key::Key3),
            window.is_key_down(Key::Q),
            window.is_key_down(Key::W),
            window.is_key_down(Key::E),
            window.is_key_down(Key::A),
            window.is_key_down(Key::S),
            window.is_key_down(Key::D),
            window.is_key_down(Key::Z),
            window.is_key_down(Key::C),
            window.is_key_down(Key::Key4),
            window.is_key_down(Key::R),
            window.is_key_down(Key::F),
            window.is_key_down(Key::V),
        ];

        active_console.set_keys(&keys);
        active_console.tick_frame();

        window
            .update_with_buffer(active_console.get_frame_buffer(), width, height)
            .unwrap();
    }
}
