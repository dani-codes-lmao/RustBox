use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::thread;
use xz2::write::XzEncoder;

struct RomEntry {
    ext: String,
    folder: String,
    title: String,
    src_path: PathBuf,
}

fn collect_roms(base_dir: &Path, current_dir: &Path, ext_filter: &str, out: &mut Vec<RomEntry>) {
    let Ok(entries) = fs::read_dir(current_dir) else {
        return;
    };

    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();

    for path in paths {
        if path.is_dir() {
            collect_roms(base_dir, &path, ext_filter, out);
        } else if path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.eq_ignore_ascii_case(ext_filter))
            .unwrap_or(false)
        {
            let folder = path
                .parent()
                .and_then(|p| p.strip_prefix(base_dir).ok())
                .map(|rel| rel.to_string_lossy().replace('\\', "/"))
                .unwrap_or_default();

            let title = path
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("Untitled")
                .to_string();

            out.push(RomEntry {
                ext: ext_filter.to_string(),
                folder,
                title,
                src_path: path,
            });
        }
    }
}

fn escape_rust_str(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

fn main() {
    let roots = [
        ("src/consoles/gameboy/roms", "gb"),
        ("src/consoles/gameboycolor/roms", "gbc"),
        ("src/consoles/chip8/roms", "ch8"),
    ];

    for (dir, _) in &roots {
        println!("cargo:rerun-if-changed={}", dir);
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR").expect("OUT_DIR not set"));
    let comp_dir = out_dir.join("compressed_roms");
    let _ = fs::remove_dir_all(&comp_dir);
    fs::create_dir_all(&comp_dir).expect("Failed to create compressed_roms dir");

    let mut entries = Vec::new();
    for (dir, ext) in &roots {
        let base = Path::new(dir);
        if base.exists() {
            collect_roms(base, base, ext, &mut entries);
        }
    }

    let workers = thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
        .min(8);

    let mut raw_sizes = vec![0usize; entries.len()];

    thread::scope(|s| {
        let chunk_size = (entries.len().max(1) + workers - 1) / workers;
        for (chunk_idx, (entry_chunk, size_chunk)) in entries
            .chunks(chunk_size)
            .zip(raw_sizes.chunks_mut(chunk_size))
            .enumerate()
        {
            let base_idx = chunk_idx * chunk_size;
            let comp_dir_ref = &comp_dir;
            s.spawn(move || {
                for (offset, (entry, raw_size_out)) in
                    entry_chunk.iter().zip(size_chunk.iter_mut()).enumerate()
                {
                    let idx = base_idx + offset;
                    let raw = fs::read(&entry.src_path).expect("Failed to read ROM");
                    *raw_size_out = raw.len();

                    // Preset 6 uses an 8MB dictionary (larger than any GB/GBC/CH8 ROM)
                    // with identical compression ratio to preset 9 at ~4x the speed.
                    let mut encoder = XzEncoder::new(Vec::with_capacity(raw.len() / 2), 6);
                    encoder.write_all(&raw).expect("XZ compress failed");
                    let compressed = encoder.finish().expect("XZ finish failed");

                    let dest = comp_dir_ref.join(format!("rom_{}.xz", idx));
                    fs::write(dest, compressed).expect("Failed to write compressed ROM");
                }
            });
        }
    });

    let mut generated = String::from("pub static BUILTIN_ROMS: &[BuiltinRom] = &[\n");
    for (idx, (entry, raw_size)) in entries.iter().zip(raw_sizes.iter()).enumerate() {
        generated.push_str(&format!(
            "    BuiltinRom {{ ext: \"{}\", folder: \"{}\", title: \"{}\", raw_size: {}, data: include_bytes!(concat!(env!(\"OUT_DIR\"), \"/compressed_roms/rom_{}.xz\")) }},\n",
            escape_rust_str(&entry.ext),
            escape_rust_str(&entry.folder),
            escape_rust_str(&entry.title),
            raw_size,
            idx
        ));
    }
    generated.push_str("];\n");

    fs::write(out_dir.join("generated_roms.rs"), generated)
        .expect("Failed to write generated_roms.rs");
}
