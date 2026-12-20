//! Universal Touhou title detection for the Android engine host.
//!
//! The detector only needs file names and a few magic bytes. It never reads whole
//! game archives and never copies game data: callers keep the original bytes at
//! their source (SAF file descriptor, user folder or ZIP).

use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Platform {
    Pc98,
    Windows,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum EngineFamily {
    /// Not a Windows integer work (e.g. PC-98 or a doujin title).
    None,
    /// TH06–TH09: PBG3/PBGZ-era engine.
    Gen1,
    /// TH10–TH11: PBG4-era engine.
    Gen2,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Runtime {
    /// The integer work has a native core in this build.
    Native,
    /// Detection and import are ready; the per-title core is not bundled yet.
    Planned,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Title {
    Th01,
    Th02,
    Th03,
    Th04,
    Th05,
    Th06,
    Th07,
    Th08,
    Th09,
    Th10,
    Th11,
    Th12,
    Th13,
    Th14,
    Th15,
    Th16,
    Th17,
    Th18,
    Th19,
    /// Doujin work: 東方慕華祭 ～ Fantastic Danmaku Festival (THMHJ, MonoGame/.NET).
    Thmhj,
}

impl Title {
    pub const ALL: [Title; 20] = [
        Title::Th01,
        Title::Th02,
        Title::Th03,
        Title::Th04,
        Title::Th05,
        Title::Th06,
        Title::Th07,
        Title::Th08,
        Title::Th09,
        Title::Th10,
        Title::Th11,
        Title::Th12,
        Title::Th13,
        Title::Th14,
        Title::Th15,
        Title::Th16,
        Title::Th17,
        Title::Th18,
        Title::Th19,
        Title::Thmhj,
    ];

    pub const fn id(self) -> &'static str {
        match self {
            Title::Th01 => "th01",
            Title::Th02 => "th02",
            Title::Th03 => "th03",
            Title::Th04 => "th04",
            Title::Th05 => "th05",
            Title::Th06 => "th06",
            Title::Th07 => "th07",
            Title::Th08 => "th08",
            Title::Th09 => "th09",
            Title::Th10 => "th10",
            Title::Th11 => "th11",
            Title::Th12 => "th12",
            Title::Th13 => "th13",
            Title::Th14 => "th14",
            Title::Th15 => "th15",
            Title::Th16 => "th16",
            Title::Th17 => "th17",
            Title::Th18 => "th18",
            Title::Th19 => "th19",
            Title::Thmhj => "thmhj",
        }
    }

    pub const fn number(self) -> u8 {
        match self {
            Title::Th01 => 1,
            Title::Th02 => 2,
            Title::Th03 => 3,
            Title::Th04 => 4,
            Title::Th05 => 5,
            Title::Th06 => 6,
            Title::Th07 => 7,
            Title::Th08 => 8,
            Title::Th09 => 9,
            Title::Th10 => 10,
            Title::Th11 => 11,
            Title::Th12 => 12,
            Title::Th13 => 13,
            Title::Th14 => 14,
            Title::Th15 => 15,
            Title::Th16 => 16,
            Title::Th17 => 17,
            Title::Th18 => 18,
            Title::Th19 => 19,
            // Not a numbered Team Shanghai Alice work.
            Title::Thmhj => 0,
        }
    }

    pub const fn name_zh(self) -> &'static str {
        match self {
            Title::Th01 => "东方灵异传 ～ Highly Responsive to Prayers",
            Title::Th02 => "东方封魔录 ～ the Story of Eastern Wonderland",
            Title::Th03 => "东方梦时空 ～ Phantasmagoria of Dim.Dream",
            Title::Th04 => "东方幻想乡 ～ Lotus Land Story",
            Title::Th05 => "东方怪绮谈 ～ Mystic Square",
            Title::Th06 => "东方红魔乡 ～ the Embodiment of Scarlet Devil",
            Title::Th07 => "东方妖妖梦 ～ Perfect Cherry Blossom",
            Title::Th08 => "东方永夜抄 ～ Imperishable Night",
            Title::Th09 => "东方花映塚 ～ Phantasmagoria of Flower View",
            Title::Th10 => "东方风神录 ～ Mountain of Faith",
            Title::Th11 => "东方地灵殿 ～ Subterranean Animism",
            Title::Th12 => "东方星莲船 ～ Undefined Fantastic Object",
            Title::Th13 => "东方神灵庙 ～ Ten Desires",
            Title::Th14 => "东方辉针城 ～ Double Dealing Character",
            Title::Th15 => "东方绀珠传 ～ Legacy of Lunatic Kingdom",
            Title::Th16 => "东方天空璋 ～ Hidden Star in Four Seasons",
            Title::Th17 => "东方鬼形兽 ～ Wily Beast and Weakest Creature",
            Title::Th18 => "东方虹龙洞 ～ Unconnected Marketeers",
            Title::Th19 => "东方兽王园 ～ Unfinished Dream of All Living Ghost",
            Title::Thmhj => "东方慕华祭 ～ Fantastic Danmaku Festival",
        }
    }

    pub const fn name_en(self) -> &'static str {
        match self {
            Title::Th01 => "Highly Responsive to Prayers",
            Title::Th02 => "the Story of Eastern Wonderland",
            Title::Th03 => "Phantasmagoria of Dim.Dream",
            Title::Th04 => "Lotus Land Story",
            Title::Th05 => "Mystic Square",
            Title::Th06 => "the Embodiment of Scarlet Devil",
            Title::Th07 => "Perfect Cherry Blossom",
            Title::Th08 => "Imperishable Night",
            Title::Th09 => "Phantasmagoria of Flower View",
            Title::Th10 => "Mountain of Faith",
            Title::Th11 => "Subterranean Animism",
            Title::Th12 => "Undefined Fantastic Object",
            Title::Th13 => "Ten Desires",
            Title::Th14 => "Double Dealing Character",
            Title::Th15 => "Legacy of Lunatic Kingdom",
            Title::Th16 => "Hidden Star in Four Seasons",
            Title::Th17 => "Wily Beast and Weakest Creature",
            Title::Th18 => "Unconnected Marketeers",
            Title::Th19 => "Unfinished Dream of All Living Ghost",
            Title::Thmhj => "Fantastic Danmaku Festival",
        }
    }

    pub const fn platform(self) -> Platform {
        match self {
            Title::Th01 | Title::Th02 | Title::Th03 | Title::Th04 | Title::Th05 => Platform::Pc98,
            _ => Platform::Windows,
        }
    }

    pub const fn runtime(self) -> Runtime {
        if matches!(self, Title::Th06 | Title::Th07 | Title::Th08 | Title::Th09 | Title::Th10 | Title::Th11) {
            Runtime::Native
        } else {
            Runtime::Planned
        }
    }

    pub const fn family(self) -> EngineFamily {
        match self {
            Title::Th06 | Title::Th07 | Title::Th08 | Title::Th09 => EngineFamily::Gen1,
            Title::Th10 | Title::Th11 => EngineFamily::Gen2,
            _ => EngineFamily::None,
        }
    }

    pub const fn data_files(self) -> &'static [&'static str] {
        match self {
            Title::Th01 => &["th01.hdi", "th01.fdi", "th01.d88"],
            Title::Th02 => &["th02.hdi", "th02.fdi", "th02.d88"],
            Title::Th03 => &["th03.hdi", "th03.fdi", "th03.d88"],
            Title::Th04 => &["th04.hdi", "th04.fdi", "th04.d88"],
            Title::Th05 => &["th05.hdi", "th05.fdi", "th05.d88"],
            Title::Th06 => &[
                "th06.exe",
                "th06_IN.DAT",
                "th06_ST.DAT",
                "th06_CM.DAT",
                "th06_ED.DAT",
                "th06_MD.DAT",
                "th06_TL.DAT",
                "th06c_IN.DAT",
            ],
            Title::Th07 => &["th07.exe", "th07.dat", "thbgm.dat"],
            Title::Th08 => &["th08.exe", "th08.dat", "thbgm.dat"],
            Title::Th09 => &["th09.exe", "th09.dat", "th09c.dat", "thbgm.dat"],
            Title::Th10 => &["th10.exe", "th10.dat", "th10c.dat", "thbgm.dat"],
            Title::Th11 => &["th11.exe", "th11.dat", "th11c.dat", "thbgm.dat"],
            Title::Th12 => &["th12.exe", "th12.dat", "thbgm.dat"],
            Title::Th13 => &["th13.exe", "th13.dat", "thbgm.dat"],
            Title::Th14 => &["th14.exe", "th14.dat", "thbgm.dat"],
            Title::Th15 => &["th15.exe", "th15.dat", "thbgm.dat"],
            Title::Th16 => &["th16.exe", "th16.dat", "thbgm.dat"],
            Title::Th17 => &["th17.exe", "th17.dat", "thbgm.dat"],
            Title::Th18 => &["th18.exe", "th18.dat", "thbgm.dat"],
            Title::Th19 => &["th19.exe", "th19.dat", "thbgm.dat"],
            Title::Thmhj => &["thmhj.exe", "thmhjhp.exe", "monogame.framework.dll"],
        }
    }
}

/// Input entry: a relative name plus the first bytes of the file when the caller
/// could read them. Headers are optional; names alone are often enough.
#[derive(Debug, Clone)]
pub struct Entry {
    pub name: String,
    pub header: Vec<u8>,
}

impl Entry {
    pub fn new(name: impl Into<String>, header: impl Into<Vec<u8>>) -> Self {
        Self {
            name: name.into(),
            header: header.into(),
        }
    }

    fn basename(&self) -> String {
        self.name
            .replace('\\', "/")
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .to_ascii_lowercase()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Candidate {
    pub title: Title,
    pub title_id: &'static str,
    pub name_zh: &'static str,
    pub name_en: &'static str,
    pub platform: Platform,
    pub family: EngineFamily,
    pub confidence: u8,
    pub runtime: Runtime,
    pub evidence: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Detection {
    pub best: Option<Candidate>,
    pub candidates: Vec<Candidate>,
    pub can_play: bool,
    pub message: String,
}

impl Detection {
    pub fn none(message: impl Into<String>) -> Self {
        Self {
            best: None,
            candidates: Vec::new(),
            can_play: false,
            message: message.into(),
        }
    }
}

fn magic(entry: &Entry) -> Option<&'static str> {
    let h = entry.header.as_slice();
    if h.starts_with(b"PBGZ") {
        Some("PBGZ")
    } else if h.starts_with(b"PBG3") {
        Some("PBG3")
    } else if h.starts_with(b"PBG4") {
        Some("PBG4")
    } else if h.starts_with(b"PBG5") {
        Some("PBG5")
    } else if h.starts_with(b"ZWAV") {
        Some("ZWAV")
    } else if h.starts_with(b"MZ") {
        Some("PE/MZ")
    } else if h.starts_with(b"Rar!") {
        Some("RAR")
    } else {
        None
    }
}

fn score_thmhj(entries: &BTreeMap<String, Entry>) -> Candidate {
    let mut evidence = Vec::new();
    let mut confidence = 0u8;
    if let Some(e) = entries.get("thmhj.exe") {
        confidence += 50;
        evidence.push(match magic(e) {
            Some(m) => format!("THMHJ.exe: {m}"),
            None => "THMHJ.exe: present".into(),
        });
    }
    if let Some(e) = entries.get("thmhjhp.exe") {
        confidence += 20;
        evidence.push(match magic(e) {
            Some(m) => format!("THMHJhp.exe: {m}"),
            None => "THMHJhp.exe: present".into(),
        });
    }
    if entries.contains_key("monogame.framework.dll") {
        confidence += 30;
        evidence.push("MonoGame.Framework.dll: .NET/MonoGame runtime".into());
    }
    if entries.contains_key("custom.ini") {
        confidence += 10;
        evidence.push("custom.ini: THMHJ settings".into());
    }
    if entries.contains_key("content") {
        confidence += 10;
        evidence.push("Content/: THMHJ assets".into());
    }
    let confidence = confidence.min(100);
    Candidate {
        title: Title::Thmhj,
        title_id: Title::Thmhj.id(),
        name_zh: Title::Thmhj.name_zh(),
        name_en: Title::Thmhj.name_en(),
        platform: Title::Thmhj.platform(),
        family: Title::Thmhj.family(),
        confidence,
        runtime: Title::Thmhj.runtime(),
        evidence,
    }
}

fn score_title(title: Title, entries: &BTreeMap<String, Entry>) -> Candidate {
    if title == Title::Thmhj {
        return score_thmhj(entries);
    }
    let mut evidence = Vec::new();
    let mut confidence = 0u8;
    let number = title.number();
    let expected = title.data_files();

    let dat = format!("th{number:02}.dat");
    let dat_cn = format!("th{number:02}c.dat");
    let exe = format!("th{number:02}.exe");
    let bgm = "thbgm.dat".to_string();

    if let Some((name, e)) = entries.get(&dat).map(|e| (&dat, e)).or_else(|| entries.get(&dat_cn).map(|e| (&dat_cn, e))) {
        confidence += if title.platform() == Platform::Windows {
            50
        } else {
            0
        };
        match magic(e) {
            Some(m) => evidence.push(format!("{name}: {m}")),
            None if title.platform() == Platform::Windows => {
                evidence.push(format!("{name}: unknown magic"))
            }
            None => {}
        }
    }
    if let Some(e) = entries.get(&exe) {
        confidence += 30;
        evidence.push(match magic(e) {
            Some(m) => format!("{exe}: {m}"),
            None => format!("{exe}: present"),
        });
    }
    if entries.contains_key(&bgm) {
        confidence += if title.platform() == Platform::Windows {
            15
        } else {
            0
        };
        if let Some(e) = entries.get(&bgm) {
            if let Some(m) = magic(e) {
                evidence.push(format!("{bgm}: {m}"));
            } else {
                evidence.push(format!("{bgm}: present"));
            }
        }
    }

    if title == Title::Th06 {
        // TH06 uses six th06_XX.DAT archives and BGM/*.ogg instead of one
        // thNN.dat + thbgm.dat.
        if entries.keys().any(|n| n.starts_with("th06_") && n.ends_with(".dat")) {
            confidence += 20;
            evidence.push("th06_*.DAT: PBG3 resources".into());
        }
        if entries.keys().any(|n| n.starts_with("th06_") && n.ends_with(".ogg")) {
            confidence += 10;
            evidence.push("BGM/*.ogg: OGG soundtrack".into());
        }
    }

    if title.platform() == Platform::Pc98 {
        confidence = 80;
        for name in expected {
            if let Some(e) = entries.get(*name) {
                evidence.push(format!("{name}: PC-98 disk image"));
                if let Some(m) = magic(e) {
                    evidence.push(format!("{name}: {m}"));
                }
            }
        }
    }

    // A TH08 archive must be PBGZ. A repacked archive is still the user's data,
    // but the native core has not been tested against it.
    if title == Title::Th08 {
        if let Some(e) = entries.get(&dat) {
            if magic(e) != Some("PBGZ") {
                confidence = confidence.saturating_sub(20);
                evidence.push("th08.dat is not PBGZ (repacked or patched?)".into());
            }
        }
    }

    let confidence = confidence.min(100);
    Candidate {
        title,
        title_id: title.id(),
        name_zh: title.name_zh(),
        name_en: title.name_en(),
        platform: title.platform(),
        family: title.family(),
        confidence,
        runtime: title.runtime(),
        evidence,
    }
}

/// Detect the best known Touhou title (integer work or supported doujin work)
/// from file names and optional header bytes.
///
/// The scan deliberately ignores `custom.exe`, `replayview.exe`, `thbgm.fmt`,
/// translation packs and saves, so a normal game folder does not create
/// duplicates.
pub fn detect(entries: &[Entry]) -> Detection {
    if entries.is_empty() {
        return Detection::none("没有可识别的文件；请选择游戏文件夹或 ZIP");
    }
    let mut by_name: BTreeMap<String, Entry> = BTreeMap::new();
    for e in entries {
        by_name.insert(e.basename(), e.clone());
    }

    let mut candidates = Vec::new();
    for title in Title::ALL {
        let number = title.number();
        let present = if title == Title::Thmhj {
            by_name.contains_key("thmhj.exe") || by_name.contains_key("thmhjhp.exe")
        } else if title.platform() == Platform::Pc98 {
            title
                .data_files()
                .iter()
                .any(|name| by_name.contains_key(*name))
        } else {
            // A shared thbgm.dat is not evidence for every Windows title; require
            // the title's own executable or archive.
            by_name.contains_key(&format!("th{number:02}.dat"))
                || by_name.contains_key(&format!("th{number:02}c.dat"))
                || by_name.contains_key(&format!("th{number:02}.exe"))
                || (title == Title::Th06 && by_name.keys().any(|n| n.starts_with("th06_") && n.ends_with(".dat")))
        };
        if present {
            let c = score_title(title, &by_name);
            if c.confidence > 0 {
                candidates.push(c);
            }
        }
    }
    candidates.sort_by(|a, b| b.confidence.cmp(&a.confidence).then(a.title.cmp(&b.title)));
    candidates.dedup_by_key(|c| c.title);

    let Some(best) = candidates.first().cloned() else {
        return Detection::none("未发现 TH01–TH19 的整数作特征文件");
    };

    let dat = format!("th{:02}.dat", best.title.number());
    let dat_cn = format!("th{:02}c.dat", best.title.number());
    let is_th06 = best.title == Title::Th06;
    let data_name = if is_th06 {
        "th06_*.DAT".to_string()
    } else if by_name.contains_key(&dat_cn) {
        dat_cn.clone()
    } else {
        dat.clone()
    };
    let bgm = if is_th06 { "BGM/*.ogg" } else { "thbgm.dat" };
    let has_data = by_name.contains_key(&dat)
        || by_name.contains_key(&dat_cn)
        || (is_th06 && by_name.keys().any(|n| n.starts_with("th06_") && n.ends_with(".dat")));
    let has_bgm = by_name.contains_key("thbgm.dat")
        || (is_th06 && by_name.keys().any(|n| n.starts_with("th06_") && n.ends_with(".ogg")));
    let can_play = best.runtime == Runtime::Native && has_data && has_bgm;

    let message = if best.title == Title::Thmhj {
        format!(
            "已识别 {}（MonoGame/.NET）。当前版本完成检测与导入；Android 运行内核需要 MonoGame 兼容后端，尚未内置。",
            best.name_zh
        )
    } else if best.runtime == Runtime::Native {
        if can_play {
            format!(
                "已识别 {}。将使用 {} / {}（优先汉化数据），只在退出前使用会话缓存。",
                best.name_zh, data_name, bgm
            )
        } else if !has_data {
            if is_th06 {
                format!("已识别 {}，但缺少 th06_*.DAT，无法启动。", best.name_zh)
            } else {
                format!("已识别 {}，但缺少 {dat} / {dat_cn}，无法启动。", best.name_zh)
            }
        } else {
            format!("已识别 {}，但缺少 {bgm}，无法启动。", best.name_zh)
        }
    } else {
        format!(
            "已识别 {}。该作的原生运行内核尚未内置；当前版本可完成检测与导入。",
            best.name_zh
        )
    };

    Detection {
        best: Some(best),
        candidates,
        can_play,
        message,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, header: &[u8]) -> Entry {
        Entry::new(name, header.to_vec())
    }

    #[test]
    fn detects_th08_folder_with_chinese_patch_files() {
        let entries = vec![
            entry("th08.exe", b"MZ\x90\x00"),
            entry("th08.dat", b"PBGZ\x1b\x9a\x8b\x76"),
            entry("thbgm.dat", b"ZWAV\x01\x00\x00\x00"),
            entry("custom.exe", b"MZ"),
            entry("replayview.exe", b"MZ"),
            entry("汉化组的自述文档.txt", b""),
        ];
        let d = detect(&entries);
        let best = d.best.unwrap();
        assert_eq!(best.title, Title::Th08);
        assert_eq!(best.confidence, 95);
        assert!(d.can_play);
        assert!(d.message.contains("th08.dat"));
    }

    #[test]
    fn detects_windows_titles_by_dat_and_bgm() {
        let d = detect(&[entry("th12.dat", b"PBG3"), entry("thbgm.dat", b"ZWAV")]);
        assert_eq!(d.best.unwrap().title, Title::Th12);
        assert!(!d.can_play);
    }

    #[test]
    fn classifies_gen1_and_gen2_engines() {
        let d = detect(&[entry("th06.dat", b"PBG3"), entry("thbgm.dat", b"ZWAV")]);
        assert_eq!(d.best.unwrap().family, EngineFamily::Gen1);
        let d = detect(&[entry("th10.dat", b"PBG4"), entry("thbgm.dat", b"ZWAV")]);
        assert_eq!(d.best.unwrap().family, EngineFamily::Gen2);
        assert_eq!(Title::Th08.family(), EngineFamily::Gen1);
        assert_eq!(Title::Th11.family(), EngineFamily::Gen2);
        assert_eq!(Title::Th12.family(), EngineFamily::None);
    }

    #[test]
    fn marks_th07_and_th10_as_native_runtimes() {
        let th07 = detect(&[entry("th07.dat", b"PBGZ"), entry("thbgm.dat", b"ZWAV")]);
        assert!(th07.can_play);
        assert_eq!(th07.best.unwrap().runtime, Runtime::Native);
        let th10 = detect(&[entry("th10.dat", b"PBG4"), entry("thbgm.dat", b"ZWAV")]);
        assert!(th10.can_play);
        assert_eq!(th10.best.unwrap().runtime, Runtime::Native);
    }

    #[test]
    fn detects_th06_archives_and_ogg() {
        let d = detect(&[
            entry("th06.exe", b"MZ"),
            entry("th06_IN.DAT", b"PBG3"),
            entry("th06_ST.DAT", b"PBG3"),
            entry("BGM/th06_01.ogg", b"OggS"),
        ]);
        let best = d.best.unwrap();
        assert_eq!(best.title, Title::Th06);
        assert_eq!(best.runtime, Runtime::Native);
        assert!(d.can_play);
        assert!(d.message.contains("BGM/*.ogg"));
    }

    #[test]
    fn detects_th09_and_th11_chinese_archives() {
        for (name, title) in [("th09c.dat", Title::Th09), ("th11c.dat", Title::Th11)] {
            let d = detect(&[entry(name, b"PBG4"), entry("thbgm.dat", b"ZWAV")]);
            let best = d.best.unwrap();
            assert_eq!(best.title, title);
            assert_eq!(best.runtime, Runtime::Native);
            assert!(d.can_play);
            assert!(d.message.contains(name));
        }
    }

    #[test]
    fn detects_pc98_disk_images() {
        let d = detect(&[entry("th04.hdi", b"")]);
        let best = d.best.unwrap();
        assert_eq!(best.title, Title::Th04);
        assert_eq!(best.platform, Platform::Pc98);
    }

    #[test]
    fn strips_zip_root_folder() {
        let d = detect(&[
            entry("Touhou8/th08.dat", b"PBGZ"),
            entry("Touhou8/thbgm.dat", b"ZWAV"),
        ]);
        assert_eq!(d.best.unwrap().title, Title::Th08);
    }

    #[test]
    fn marks_non_pbgz_th08_as_lower_confidence() {
        let d = detect(&[entry("th08.dat", b"PBG4"), entry("thbgm.dat", b"ZWAV")]);
        let best = d.best.unwrap();
        assert_eq!(best.title, Title::Th08);
        assert!(best.confidence < 95);
        assert!(best.evidence.iter().any(|e| e.contains("not PBGZ")));
    }

    #[test]
    fn unknown_folder_is_reported() {
        let d = detect(&[entry("readme.txt", b"")]);
        assert!(d.best.is_none());
        assert!(!d.can_play);
    }

    #[test]
    fn shared_thbgm_alone_is_not_a_title() {
        let d = detect(&[entry("thbgm.dat", b"ZWAV")]);
        assert!(d.best.is_none());
        assert!(d.candidates.is_empty());
    }

    #[test]
    fn detects_thmhj_monogame_folder() {
        let d = detect(&[
            entry("THMHJ.exe", b"MZ"),
            entry("THMHJhp.exe", b"MZ"),
            entry("MonoGame.Framework.dll", b"MZ"),
            entry("custom.ini", b"[Sound]"),
            entry("Content", b""),
        ]);
        let best = d.best.unwrap();
        assert_eq!(best.title, Title::Thmhj);
        assert_eq!(best.title_id, "thmhj");
        assert!(!d.can_play);
        assert!(d.message.contains("MonoGame"));
    }
}
