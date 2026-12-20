//! `detect <game folder>`: metadata-only title detection, useful before an APK is built.
use std::io::Read;
use touhou_engine::{Entry, detect};

fn main() {
    let Some(dir) = std::env::args().nth(1) else {
        eprintln!("usage: detect <game folder>");
        std::process::exit(2);
    };
    let mut entries = Vec::new();
    let Ok(rd) = std::fs::read_dir(&dir) else {
        eprintln!("cannot read {dir}");
        std::process::exit(2);
    };
    for e in rd.flatten() {
        let p = e.path();
        if !p.is_file() {
            continue;
        }
        let name = p
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let lower = name.to_ascii_lowercase();
        let key = lower.starts_with("th")
            && (lower.ends_with(".dat")
                || lower.ends_with(".exe")
                || lower.ends_with(".hdi")
                || lower.ends_with(".fdi")
                || lower.ends_with(".d88"))
            || lower == "thbgm.dat";
        let header = if key {
            let mut f = std::fs::File::open(&p).unwrap();
            let mut b = [0u8; 64];
            let n = f.read(&mut b).unwrap_or(0);
            b[..n].to_vec()
        } else {
            Vec::new()
        };
        entries.push(Entry::new(name, header));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&detect(&entries)).unwrap()
    );
}
