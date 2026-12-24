use flate2::write::DeflateEncoder;
use flate2::Compression;
use std::env;
use std::fs;
use std::io::Write;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=src/consoles/gameboy/roms");
    println!("cargo:rerun-if-changed=src/consoles/gameboycolor/roms");
    println!("cargo:rerun-if-changed=src/consoles/chip8/roms");

    let out_dir = env::var("OUT_DIR").unwrap();
    let out_path = Path::new(&out_dir);
    let comp_dir = out_path.join("compressed_roms");
    fs::create_dir_all(&comp_dir).unwrap();

    let dest_path = out_path.join("generated_roms.rs");

    let mut entries = Vec::new();

    collect_console_roms(
        "gb",
        Path::new("src/consoles/gameboy/roms"),
        Path::new("src/consoles/gameboy/roms"),
        &mut entries,
    );

    collect_console_roms(
        "gbc",
        Path::new("src/consoles/gameboycolor/roms"),
        Path::new("src/consoles/gameboycolor/roms"),
        &mut entries,
    );

    collect_console_roms(
        "ch8",
        Path::new("src/consoles/chip8/roms"),
        Path::new("src/consoles/chip8/roms"),
        &mut entries,
    );

    // Sort by console -> folder -> title
    entries.sort_by(|a, b| {
        a.0.cmp(b.0)
            .then_with(|| a.1.to_lowercase().cmp(&b.1.to_lowercase()))
            .then_with(|| a.2.to_lowercase().cmp(&b.2.to_lowercase()))
    });

    let mut code = String::new();
    code.push_str("pub const BUILTIN_ROMS: &[BuiltinRom] = &[\n");

    for (idx, (ext, folder, title, full_rel_path)) in entries.iter().enumerate() {
        let raw_bytes = fs::read(full_rel_path).unwrap();
        let raw_size = raw_bytes.len();

        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::best());
        encoder.write_all(&raw_bytes).unwrap();
        let compressed = encoder.finish().unwrap();

        let blob_name = format!("rom_{}.deflate", idx);
        let blob_path = comp_dir.join(&blob_name);
        fs::write(&blob_path, &compressed).unwrap();

        code.push_str(&format!(
            "    BuiltinRom {{ ext: {:?}, folder: {:?}, title: {:?}, raw_size: {}, data: include_bytes!(concat!(env!(\"OUT_DIR\"), \"/compressed_roms/{}\")) }},\n",
            ext, folder, title, raw_size, blob_name
        ));
    }

    code.push_str("];\n");
    fs::write(&dest_path, code).unwrap();
}

fn collect_console_roms(
    target_ext: &'static str,
    base: &Path,
    dir: &Path,
    out: &mut Vec<(&'static str, String, String, String)>,
) {
    if !dir.exists() {
        return;
    }

    let Ok(read_dir) = fs::read_dir(dir) else { return };
    for entry in read_dir.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_console_roms(target_ext, base, &path, out);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if ext.eq_ignore_ascii_case(target_ext) {
                let title = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Unknown")
                    .to_string();

                let rel_to_roms = path.strip_prefix(base).unwrap();
                let folder = rel_to_roms
                    .parent()
                    .map(|p| p.to_string_lossy().replace('\\', "/"))
                    .unwrap_or_default();

                let manifest_rel = path.to_string_lossy().replace('\\', "/");

                out.push((target_ext, folder, title, manifest_rel));
            }
        }
    }
}
