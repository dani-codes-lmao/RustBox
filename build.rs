use std::env;
use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=src/consoles/gameboy/roms");

    let out_dir = env::var("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("generated_roms.rs");

    let roms_dir = Path::new("src/consoles/gameboy/roms");
    let mut games = Vec::new();
    let mut tests = Vec::new();

    if roms_dir.exists() {
        collect_roms(roms_dir, roms_dir, &mut games, &mut tests);
    }

    games.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));
    tests.sort_by(|a, b| a.0.to_lowercase().cmp(&b.0.to_lowercase()));

    let mut code = String::new();
    code.push_str("pub const BUILTIN_GB_ROMS: &[BuiltinRom] = &[\n");
    for (title, rel_path) in &games {
        code.push_str(&format!(
            "    BuiltinRom {{ title: {:?}, data: include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/src/consoles/gameboy/roms/{}\")) }},\n",
            title, rel_path
        ));
    }
    code.push_str("];\n\n");

    code.push_str("pub const BUILTIN_GB_TESTS: &[BuiltinRom] = &[\n");
    for (title, rel_path) in &tests {
        code.push_str(&format!(
            "    BuiltinRom {{ title: {:?}, data: include_bytes!(concat!(env!(\"CARGO_MANIFEST_DIR\"), \"/src/consoles/gameboy/roms/{}\")) }},\n",
            title, rel_path
        ));
    }
    code.push_str("];\n");

    fs::write(&dest_path, code).unwrap();
}

fn collect_roms(
    base: &Path,
    dir: &Path,
    games: &mut Vec<(String, String)>,
    tests: &mut Vec<(String, String)>,
) {
    let Ok(entries) = fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_roms(base, &path, games, tests);
        } else if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if ext.eq_ignore_ascii_case("gb") {
                let title = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Unknown")
                    .to_string();
                let rel = path
                    .strip_prefix(base)
                    .unwrap()
                    .to_string_lossy()
                    .replace('\\', "/");

                if rel.starts_with("tests/") {
                    tests.push((title, rel));
                } else {
                    games.push((title, rel));
                }
            }
        }
    }
}
