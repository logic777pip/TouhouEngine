//! Host check for the same ZIP scan used by EngineBridge.detectZip.
use std::fs::File;
use std::io::Read;
use touhou_engine::{Entry, detect};

fn main() {
    let path = std::env::args().nth(1).expect("usage: detect_zip <file.zip>");
    let mut zip = zip::ZipArchive::new(File::open(path).unwrap()).unwrap();
    let mut entries = Vec::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).unwrap();
        let name = f.name().unwrap().to_string();
        let mut header = [0u8; 64];
        let n = f.read(&mut header).unwrap_or(0);
        entries.push(Entry::new(name, header[..n].to_vec()));
    }
    println!("{}", serde_json::to_string_pretty(&detect(&entries)).unwrap());
}
