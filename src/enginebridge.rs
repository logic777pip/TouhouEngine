//! JNI bridge for the Compose launcher: title detection over SAF file names or a ZIP descriptor.
//!
//! Detection is metadata only. The bridge never writes game data and closes any
//! descriptor it owns before returning.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::os::fd::FromRawFd;
use std::path::Path;

use jni::objects::{JClass, JString};
use jni::sys::jint;
use serde::Deserialize;
use touhou_engine::{Detection, Entry, detect};

#[derive(Deserialize)]
struct HeaderMap(std::collections::BTreeMap<String, String>);

fn from_hex(s: &str) -> Vec<u8> {
    let s = s.trim();
    if s.len() % 2 != 0 {
        return Vec::new();
    }
    (0..s.len())
        .step_by(2)
        .filter_map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect()
}

fn reply(d: &Detection) -> String {
    serde_json::to_string(d).unwrap_or_else(|e| {
        format!(
            r#"{{"best":null,"candidates":[],"can_play":false,"message":"serialize error: {e}"}}"#
        )
    })
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_zun_th08_EngineBridge_detectFolder<'c>(
    mut env: jni::EnvUnowned<'c>,
    _class: JClass<'c>,
    names: JString<'c>,
    headers: JString<'c>,
) -> JString<'c> {
    env.with_env(|env| -> jni::errors::Result<JString<'c>> {
        let names = names.try_to_string(env)?;
        let headers = headers.try_to_string(env)?;
        let names: Vec<String> = serde_json::from_str(&names).unwrap_or_default();
        let headers: HeaderMap = serde_json::from_str(&headers).unwrap_or(HeaderMap(Default::default()));
        let entries: Vec<Entry> = names
            .into_iter()
            .map(|name| {
                let h = headers.0.get(&name).map(|s| from_hex(s)).unwrap_or_default();
                Entry::new(name, h)
            })
            .collect();
        let d = detect(&entries);
        JString::from_str(env, reply(&d))
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_zun_th08_EngineBridge_detectZip<'c>(
    mut env: jni::EnvUnowned<'c>,
    _class: JClass<'c>,
    fd: jint,
) -> JString<'c> {
    env.with_env(|env| -> jni::errors::Result<JString<'c>> {
        let d = detect_zip_fd(fd).unwrap_or_else(|e| Detection::none(format!("ZIP 读取失败: {e}")));
        JString::from_str(env, reply(&d))
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

fn detect_zip_fd(fd: i32) -> anyhow::Result<Detection> {
    anyhow::ensure!(fd >= 0, "无效文件描述符");
    // SAFETY: the Kotlin caller detached this descriptor and transfers ownership.
    let file = unsafe { std::fs::File::from_raw_fd(fd) };
    let mut zip = zip::ZipArchive::new(file)?;
    let mut entries = Vec::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i)?;
        let name: String = f.name().map(|s| s.into_owned())?;
        let base = name
            .replace('\\', "/")
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase();
        let key = base.starts_with("th") && (base.ends_with(".dat") || base.ends_with(".exe"))
            || base == "thbgm.dat";
        let mut header = [0u8; 64];
        let n = if key { f.read(&mut header).unwrap_or(0) } else { 0 };
        entries.push(Entry::new(name, header[..n].to_vec()));
    }
    Ok(detect(&entries))
}

/// Extract only the files a native core reads. The ZIP is opened through its
/// central directory, so ZIP64 archives and data descriptors from SAF providers
/// work on Android; `java.util.zip.ZipInputStream` rejects some of those with
/// "malformed[N]".
#[unsafe(no_mangle)]
pub extern "system" fn Java_com_zun_th08_EngineBridge_extractZip<'c>(
    mut env: jni::EnvUnowned<'c>,
    _class: JClass<'c>,
    fd: jint,
    dest: JString<'c>,
    core: JString<'c>,
) -> JString<'c> {
    env.with_env(|env| -> jni::errors::Result<JString<'c>> {
        let dest = dest.try_to_string(env)?;
        let core = core.try_to_string(env)?;
        let result = extract_zip_fd(fd, Path::new(&dest), &core)
            .map(|()| String::new())
            .unwrap_or_else(|e| format!("{e:#}"));
        JString::from_str(env, &result)
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

#[unsafe(no_mangle)]
pub extern "system" fn Java_com_zun_th08_EngineBridge_extractPbg3<'c>(
    mut env: jni::EnvUnowned<'c>,
    _class: JClass<'c>,
    dir: JString<'c>,
) -> JString<'c> {
    env.with_env(|env| -> jni::errors::Result<JString<'c>> {
        let dir = dir.try_to_string(env)?;
        let result = extract_th06_pbg3_dir(Path::new(&dir))
            .map(|()| String::new())
            .unwrap_or_else(|e| format!("{e:#}"));
        JString::from_str(env, &result)
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

fn extract_th06_pbg3_dir(dir: &Path) -> anyhow::Result<()> {
    for name in [
        "th06_IN.DAT",
        "th06_TL.DAT",
        "th06_ST.DAT",
        "th06_MD.DAT",
        "th06_ED.DAT",
        "th06_CM.DAT",
    ] {
        let archive = dir.join(name);
        if archive.is_file() {
            extract_pbg3_to_data(&archive, dir)?;
        }
    }
    Ok(())
}

fn extract_zip_fd(fd: i32, dest: &Path, core: &str) -> anyhow::Result<()> {
    anyhow::ensure!(fd >= 0, "无效文件描述符");
    anyhow::ensure!(matches!(core, "th06" | "th07" | "th08" | "th09" | "th10" | "th11"), "未知内核");
    std::fs::create_dir_all(dest)?;
    // SAFETY: the Kotlin caller detached this descriptor for this call.
    let file = unsafe { std::fs::File::from_raw_fd(fd) };
    let mut zip = zip::ZipArchive::new(file)?;
    if core == "th06" {
        return extract_th06(&mut zip, dest);
    }
    let dat = format!("{core}.dat");
    let dat_cn = format!("{core}c.dat");
    let mut found_dat = false;
    let mut found_bgm = false;
    // A Chinese TH07 patch and a Japanese disc can both contain th07.dat with
    // different capitalisation. The exact lowercase name is the Chinese one.
    let mut dat_priority = 0u8;
    let mut bgm_priority = 0u8;

    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let name: String = entry.name().map(|s| s.into_owned())?;
        let base = name
            .replace('\\', "/")
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_string();
        let lower = base.to_ascii_lowercase();
        let depth = name.matches('/').count().min(9) as u8;
        let (target, priority) = if lower == dat_cn {
            (dat.clone(), 103 - depth * 10)
        } else if base == dat {
            (dat.clone(), 102 - depth * 10)
        } else if lower == dat {
            (dat.clone(), 101 - depth * 10)
        } else if lower == "thbgm.dat" {
            ("thbgm.dat".to_string(), 50 - depth * 10)
        } else if lower == "msgothic.ttc" {
            ("msgothic.ttc".to_string(), 50 - depth * 10)
        } else {
            continue;
        };
        if target == dat && priority <= dat_priority {
            continue;
        }
        if target == "thbgm.dat" && priority <= bgm_priority {
            continue;
        }
        let out = dest.join(&target);
        let mut f = std::fs::File::create(&out)?;
        std::io::copy(&mut entry, &mut f)?;
        f.flush()?;
        if target == dat {
            found_dat = true;
            dat_priority = priority;
        }
        if target == "thbgm.dat" {
            found_bgm = true;
            bgm_priority = priority;
        }
    }
    anyhow::ensure!(found_dat, "ZIP 中没有 {dat} / {dat_cn}");
    anyhow::ensure!(found_bgm, "ZIP 中没有 thbgm.dat");
    Ok(())
}

/// TH06 predates thNN.dat: its resources are six th06_XX.DAT archives and its
/// music is BGM/th06_NN.ogg. Chinese patches add th06c_XX.DAT; the original
/// core only opens th06_XX.DAT, so the patch is renamed during extraction.
fn extract_th06(zip: &mut zip::ZipArchive<std::fs::File>, dest: &Path) -> anyhow::Result<()> {
    let mut priorities: BTreeMap<String, u8> = BTreeMap::new();
    let mut found_dat = false;
    let mut found_bgm = false;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let name: String = entry.name().map(|s| s.into_owned())?;
        let path = name.replace('\\', "/");
        let base = path.rsplit('/').next().unwrap_or_default().to_string();
        let lower = base.to_ascii_lowercase();
        let lower_path = path.to_ascii_lowercase();
        let depth = path.matches('/').count().min(9) as u8;
        let is_bgm = (lower_path.starts_with("bgm/") || lower_path.contains("/bgm/"))
            && lower_path.ends_with(".ogg");
        let (target, priority) = if is_bgm {
            (format!("BGM/{base}"), 40 - depth * 10)
        } else if lower.starts_with("th06c_") && lower.ends_with(".dat") {
            (format!("th06{}", &base[5..]), 103 - depth * 10)
        } else if lower.starts_with("th06_") && lower.ends_with(".dat") {
            (base.clone(), 102 - depth * 10)
        } else if lower == "thbgm.dat" {
            ("thbgm.dat".to_string(), 50 - depth * 10)
        } else {
            continue;
        };
        let previous = priorities.get(&target).copied().unwrap_or(0);
        if priority != 0 && priority <= previous {
            continue;
        }
        let out = dest.join(&target);
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut f = std::fs::File::create(&out)?;
        std::io::copy(&mut entry, &mut f)?;
        f.flush()?;
        priorities.insert(target.clone(), priority);
        if target == "thbgm.dat" || target.starts_with("BGM/") {
            found_bgm = true;
        } else {
            found_dat = true;
        }
    }
    anyhow::ensure!(found_dat, "ZIP 中没有 th06_*.DAT / th06c_*.DAT");
    anyhow::ensure!(found_bgm, "ZIP 中没有 BGM/*.ogg");
    // The native TH06 core normally reads these PBG3 archives directly. Some
    // translated rebuilds have a different archive path/layout, so also expose
    // the startup assets as loose session files; the C++ loader falls back to
    // them when its archive lookup misses. Everything stays in the transient
    // session cache and is removed with the session.
    let _ = extract_th06_pbg3_dir(dest);
    Ok(())
}

struct Pbg3Bits<'a> {
    data: &'a [u8],
    pos: usize,
    cur: u8,
    mask: u8,
}

impl<'a> Pbg3Bits<'a> {
    fn new(data: &'a [u8], pos: usize) -> Self {
        Self { data, pos, cur: 0, mask: 0x80 }
    }

    fn bit(&mut self) -> u32 {
        if self.mask == 0x80 {
            self.cur = self.data.get(self.pos).copied().unwrap_or(0);
            self.pos += 1;
        }
        let value = if self.cur & self.mask != 0 { 1 } else { 0 };
        self.mask >>= 1;
        if self.mask == 0 {
            self.mask = 0x80;
        }
        value
    }

    fn bits(&mut self, count: u32) -> u32 {
        let mut value = 0u32;
        for _ in 0..count {
            value = (value << 1) | self.bit();
        }
        value
    }

    fn align(&mut self) {
        while self.mask != 0x80 {
            self.bit();
        }
    }

    fn varint(&mut self) -> u32 {
        let mut header = 0u32;
        if self.bit() != 0 {
            header = 2;
        }
        if self.bit() != 0 {
            header |= 1;
        }
        let count = [8, 16, 24, 32][header as usize];
        self.bits(count)
    }

    fn string(&mut self) -> String {
        let mut bytes = Vec::new();
        loop {
            let byte = self.bits(8) as u8;
            if byte == 0 {
                break;
            }
            bytes.push(byte);
        }
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

struct Pbg3Entry {
    name: String,
    offset: u32,
    size: u32,
}

fn parse_pbg3(data: &[u8]) -> anyhow::Result<Vec<Pbg3Entry>> {
    anyhow::ensure!(data.len() > 12, "PBG3 too short");
    let mut bits = Pbg3Bits::new(data, 0);
    let magic = bits.bits(8) | (bits.bits(8) << 8) | (bits.bits(8) << 16) | (bits.bits(8) << 24);
    anyhow::ensure!(magic == 0x3347_4250, "PBG3 magic");
    let count = bits.varint();
    let table = bits.varint() as usize;
    anyhow::ensure!(table < data.len(), "PBG3 table");
    bits.align();
    bits.pos = table;
    bits.mask = 0x80;
    let mut entries = Vec::with_capacity(count as usize);
    for _ in 0..count {
        let _ = bits.varint();
        let _ = bits.varint();
        let _ = bits.varint();
        let offset = bits.varint();
        let size = bits.varint();
        let name = bits.string();
        entries.push(Pbg3Entry { name, offset, size });
    }
    Ok(entries)
}

fn decompress_pbg3(data: &[u8], offset: u32, size: u32) -> anyhow::Result<Vec<u8>> {
    anyhow::ensure!(offset as usize <= data.len(), "PBG3 offset");
    if size == 0 {
        return Ok(Vec::new());
    }
    let mut bits = Pbg3Bits::new(data, offset as usize);
    let mut output = Vec::with_capacity(size as usize);
    let mut dictionary = [0u8; 0x2000];
    let mut head = 1usize;
    while output.len() <= size as usize + 0x2000 {
        let literal = bits.bit() != 0;
        if literal {
            let byte = bits.bits(8) as u8;
            output.push(byte);
            dictionary[head] = byte;
            head = (head + 1) & 0x1fff;
        } else {
            let match_offset = bits.bits(13) as usize;
            if match_offset == 0 {
                break;
            }
            let length = bits.bits(4) + 3;
            for index in 0..length {
                let byte = dictionary[(match_offset + index as usize) & 0x1fff];
                output.push(byte);
                dictionary[head] = byte;
                head = (head + 1) & 0x1fff;
            }
        }
    }
    Ok(output)
}

fn extract_pbg3_to_data(archive: &Path, dest: &Path) -> anyhow::Result<()> {
    let data = std::fs::read(archive)?;
    for entry in parse_pbg3(&data)? {
        let raw = match decompress_pbg3(&data, entry.offset, entry.size) {
            Ok(raw) if !raw.is_empty() => raw,
            _ => continue,
        };
        let base = entry.name.rsplit('/').next().unwrap_or(&entry.name);
        let lower = base.to_ascii_lowercase();
        let mut targets = vec![format!("data/{base}")];
        if lower.ends_with(".wav") {
            targets.push(format!("data/wav/{base}"));
        }
        if lower == "th06logo.jpg"
            || lower.starts_with("title")
            || lower.starts_with("select")
            || lower.starts_with("slpl")
        {
            targets.push(format!("data/title/{base}"));
        }
        for target in targets {
            let path = dest.join(target);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            // First writer wins; later archives may repeat shared names.
            if !path.exists() {
                std::fs::write(path, &raw)?;
            }
        }
    }
    Ok(())
}
