//! Concrete game data sources (game directory, Android APK assets, web-picked files) implementing `assets::DataSource`.

use anyhow::Result;
use th08_core::assets::{BoxFuture, DataSource, Source};

// Game directory as a `Source`.
#[cfg(not(target_arch = "wasm32"))]
pub fn native(dir: std::path::PathBuf) -> Source {
    Source::new(DirSource(dir))
}

// The web page's picked files as a `Source`.
#[cfg(target_arch = "wasm32")]
pub fn web(files: Vec<web_sys::File>) -> Source {
    PICKED.with_borrow_mut(|p| p.clone_from(&files));
    Source::new(WebFiles(files))
}

#[cfg(target_arch = "wasm32")]
thread_local! {
    static PICKED: std::cell::RefCell<Vec<web_sys::File>> = const { std::cell::RefCell::new(Vec::new()) };
}

// The picked content file (th08.pak first, then th08.dat), for the translation importer.
#[cfg(target_arch = "wasm32")]
pub fn web_content_file() -> Option<web_sys::File> {
    PICKED.with_borrow(|p| {
        th08_core::content::CONTENT_FILES
            .iter()
            .find_map(|c| p.iter().find(|f| f.name().eq_ignore_ascii_case(c)).cloned())
    })
}

// Desktop / Android external dir: loose files in one directory.
#[cfg(not(target_arch = "wasm32"))]
pub struct DirSource(pub std::path::PathBuf);

#[cfg(not(target_arch = "wasm32"))]
impl DataSource for DirSource {
    fn names(&self) -> Vec<String> {
        std::fs::read_dir(&self.0)
            .into_iter()
            .flatten()
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect()
    }

    fn fetch<'a>(
        &'a self,
        name: &'a str,
        range: Option<(u64, usize)>,
    ) -> BoxFuture<'a, Result<Vec<u8>>> {
        Box::pin(async move {
            use std::io::{Read, Seek, SeekFrom};
            let path = find_file(&self.0, name);
            Ok(match range {
                None => std::fs::read(path)?,
                Some((off, len)) => {
                    let mut f = std::fs::File::open(path)?;
                    f.seek(SeekFrom::Start(off))?;
                    let mut buf = vec![0; len];
                    f.read_exact(&mut buf)?;
                    buf
                }
            })
        })
    }
}

// Android: th08.dat / thbgm.dat (or the packs) bundled as stored (uncompressed) APK assets. Each entry is opened once
// as `(fd, start, len)` through `AAsset_openFileDescriptor64`; reads are `pread(fd, start + off)`, so the 450 MB
// thbgm.dat is never read whole.
#[cfg(target_os = "android")]
pub struct ApkAssetSource {
    mgr: winit::platform::android::activity::ndk::asset::AssetManager,
    names: Vec<String>,
    open: std::sync::Mutex<std::collections::HashMap<String, std::sync::Arc<ApkEntry>>>,
}

#[cfg(target_os = "android")]
struct ApkEntry {
    file: std::fs::File,
    start: u64,
    len: u64,
}

#[cfg(target_os = "android")]
impl ApkAssetSource {
    // The APK's root `assets/` as a source, or None when it holds neither th08.pak nor th08.dat (no bundled data);
    // `Content::load` / `BgmSource::resolve` then prefer the packs.
    pub fn new(mgr: winit::platform::android::activity::ndk::asset::AssetManager) -> Option<Self> {
        let names: Vec<String> = mgr
            .open_dir(c"")?
            .map(|n| n.to_string_lossy().into_owned())
            .collect();
        th08_core::content::has_content(&names).then(|| ApkAssetSource {
            mgr,
            names,
            open: std::sync::Mutex::default(),
        })
    }

    pub fn names_list(&self) -> &[String] {
        &self.names
    }

    fn entry(&self, name: &str) -> Result<std::sync::Arc<ApkEntry>> {
        let real = self
            .names
            .iter()
            .find(|n| n.eq_ignore_ascii_case(name))
            .ok_or_else(|| anyhow::anyhow!("{name} is not bundled in the APK"))?;
        let mut open = self.open.lock().unwrap();
        if let Some(e) = open.get(real) {
            return Ok(e.clone());
        }
        let c = std::ffi::CString::new(real.as_str())?;
        let asset = self
            .mgr
            .open(&c)
            .ok_or_else(|| anyhow::anyhow!("cannot open APK asset {real}"))?;
        // Fails for a compressed entry: Gradle stores .dat / .pak assets (`noCompress`).
        let fd = asset
            .open_file_descriptor()
            .map_err(|e| anyhow::anyhow!("APK asset {real} is not stored uncompressed: {e}"))?;
        let e = std::sync::Arc::new(ApkEntry {
            file: fd.fd.into(),
            start: fd.offset as u64,
            len: fd.size as u64,
        });
        log::info!("APK asset {real}: {} bytes at {}", e.len, e.start);
        open.insert(real.clone(), e.clone());
        Ok(e)
    }
}

#[cfg(target_os = "android")]
impl DataSource for ApkAssetSource {
    fn names(&self) -> Vec<String> {
        self.names.clone()
    }

    fn fetch<'a>(
        &'a self,
        name: &'a str,
        range: Option<(u64, usize)>,
    ) -> BoxFuture<'a, Result<Vec<u8>>> {
        Box::pin(async move {
            use std::os::unix::fs::FileExt;
            let e = self.entry(name)?;
            let (off, len) = range.unwrap_or((0, e.len as usize));
            anyhow::ensure!(
                off + len as u64 <= e.len,
                "{name}: read {len} bytes at {off} past its end ({})",
                e.len
            );
            let mut buf = vec![0; len];
            e.file.read_exact_at(&mut buf, e.start + off)?;
            Ok(buf)
        })
    }
}

// Web: the files picked in the page (OPFS cache, index.html), read with `File.slice`.
#[cfg(target_arch = "wasm32")]
pub struct WebFiles(pub Vec<web_sys::File>);

#[cfg(target_arch = "wasm32")]
impl DataSource for WebFiles {
    fn names(&self) -> Vec<String> {
        self.0.iter().map(web_sys::File::name).collect()
    }

    fn fetch<'a>(
        &'a self,
        name: &'a str,
        range: Option<(u64, usize)>,
    ) -> BoxFuture<'a, Result<Vec<u8>>> {
        Box::pin(async move {
            use wasm_bindgen_futures::JsFuture;
            let err = |e: wasm_bindgen::JsValue| anyhow::anyhow!("{e:?}");
            let file = self
                .0
                .iter()
                // Web: files are matched by name only, case-insensitively.
                .find(|f| f.name().eq_ignore_ascii_case(name))
                .ok_or_else(|| anyhow::anyhow!("{name} was not provided"))?;
            let blob = match range {
                None => file.slice().map_err(err)?,
                Some((off, len)) => file
                    .slice_with_f64_and_f64(off as f64, (off + len as u64) as f64)
                    .map_err(err)?,
            };
            let buf = JsFuture::from(blob.array_buffer()).await.map_err(err)?;
            Ok(js_sys::Uint8Array::new(&buf).to_vec())
        })
    }
}

// Android: game data opened from Storage Access Framework descriptors. Nothing is copied for a folder;
// a ZIP is unpacked only into `cache/session`, which is wiped on the next start and when the game exits.
#[cfg(target_os = "android")]
pub mod android {
    use super::*;
    use std::collections::BTreeMap;
    use std::fs::File;
    use std::os::fd::FromRawFd;
    use std::path::{Path, PathBuf};
    use std::sync::{Arc, Mutex};

    pub const SESSION_DIR: &str = "session";

    /// Removes a previous run's session files. Called before the event loop starts.
    pub fn sweep_session(base: &Path) {
        let p = base.join(SESSION_DIR);
        if p.exists() {
            if let Err(e) = std::fs::remove_dir_all(&p) {
                log::warn!("session cache cleanup {}: {e}", p.display());
            }
        }
        if let Err(e) = std::fs::create_dir_all(&p) {
            log::warn!("session cache create {}: {e}", p.display());
        }
    }

    pub struct SessionDir {
        path: PathBuf,
    }

    impl SessionDir {
        pub fn create(base: &Path) -> anyhow::Result<Arc<Self>> {
            let path = base.join(SESSION_DIR);
            if path.exists() {
                std::fs::remove_dir_all(&path)?;
            }
            std::fs::create_dir_all(&path)?;
            Ok(Arc::new(Self { path }))
        }

        pub fn path(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for SessionDir {
        fn drop(&mut self) {
            if let Err(e) = std::fs::remove_dir_all(&self.path) {
                log::warn!("session cache drop {}: {e}", self.path.display());
            }
        }
    }

    /// Direct read-only view over two SAF descriptors (`th08.dat`, `thbgm.dat`).
    pub struct FdSource {
        dat: File,
        bgm: File,
        dat_len: u64,
        bgm_len: u64,
    }

    impl FdSource {
        pub fn from_fds(dat_fd: i32, bgm_fd: i32) -> anyhow::Result<Self> {
            anyhow::ensure!(dat_fd >= 0 && bgm_fd >= 0, "missing game file descriptor");
            // SAFETY: the Kotlin GameActivity detached both descriptors and transfers ownership.
            let dat = unsafe { File::from_raw_fd(dat_fd) };
            let bgm = unsafe { File::from_raw_fd(bgm_fd) };
            let dat_len = dat.metadata()?.len();
            let bgm_len = bgm.metadata()?.len();
            Ok(Self {
                dat,
                bgm,
                dat_len,
                bgm_len,
            })
        }

        fn read(f: &File, len: u64, range: Option<(u64, usize)>, name: &str) -> anyhow::Result<Vec<u8>> {
            use std::os::unix::fs::FileExt;
            let (off, n) = range.unwrap_or((0, len as usize));
            anyhow::ensure!(
                off.checked_add(n as u64).is_some_and(|end| end <= len),
                "{name}: read {n} bytes at {off} past its end ({len})"
            );
            let mut buf = vec![0; n];
            f.read_exact_at(&mut buf, off)?;
            Ok(buf)
        }
    }

    impl DataSource for FdSource {
        fn names(&self) -> Vec<String> {
            vec!["th08.dat".into(), "thbgm.dat".into()]
        }

        fn fetch<'a>(
            &'a self,
            name: &'a str,
            range: Option<(u64, usize)>,
        ) -> BoxFuture<'a, Result<Vec<u8>>> {
            Box::pin(async move {
                if name.eq_ignore_ascii_case("th08.dat") {
                    Self::read(&self.dat, self.dat_len, range, "th08.dat")
                } else if name.eq_ignore_ascii_case("thbgm.dat") {
                    Self::read(&self.bgm, self.bgm_len, range, "thbgm.dat")
                } else {
                    anyhow::bail!("{name} is not part of the selected TH08 data")
                }
            })
        }
    }

    /// ZIP source. `th08.dat` and `thbgm.dat` are unpacked only to the session
    /// directory (never to the app's persistent files) and removed when the game
    /// closes.
    pub struct ZipSource {
        file: File,
        entries: BTreeMap<String, String>,
        session: Arc<SessionDir>,
        extracted: Mutex<BTreeMap<String, PathBuf>>,
    }

    impl ZipSource {
        pub fn from_fd(fd: i32, session: Arc<SessionDir>) -> anyhow::Result<Self> {
            anyhow::ensure!(fd >= 0, "missing ZIP descriptor");
            // SAFETY: the Kotlin caller detached the descriptor and transfers ownership.
            let file = unsafe { File::from_raw_fd(fd) };
            let mut zip = zip::ZipArchive::new(file.try_clone()?)?;
            let mut entries: BTreeMap<String, String> = BTreeMap::new();
            for i in 0..zip.len() {
                let f = zip.by_index(i)?;
                let actual: String = f.name().map(|s| s.into_owned())?;
                let base = actual
                    .replace('\\', "/")
                    .rsplit('/')
                    .next()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                if !base.is_empty() {
                    entries.entry(base).or_insert(actual);
                }
            }
            Ok(Self {
                file,
                entries,
                session,
                extracted: Mutex::new(BTreeMap::new()),
            })
        }

        fn path_for(&self, name: &str) -> anyhow::Result<PathBuf> {
            let key = name.to_ascii_lowercase();
            if let Some(p) = self.extracted.lock().unwrap().get(&key).cloned() {
                return Ok(p);
            }
            let actual = self
                .entries
                .get(&key)
                .ok_or_else(|| anyhow::anyhow!("{name} is not in the selected ZIP"))?;
            let dest = self.session.path().join(&key);
            if !dest.exists() {
                log::info!("ZIP: unpacking {actual} to session cache");
                let mut zip = zip::ZipArchive::new(self.file.try_clone()?)?;
                let mut entry = zip.by_name(actual)?;
                let mut out = File::create(&dest)?;
                std::io::copy(&mut entry, &mut out)?;
            }
            self.extracted
                .lock()
                .unwrap()
                .insert(key, dest.clone());
            Ok(dest)
        }

        fn read_file(path: &Path, range: Option<(u64, usize)>, name: &str) -> anyhow::Result<Vec<u8>> {
            use std::io::{Read, Seek, SeekFrom};
            let mut f = File::open(path)?;
            let len = f.metadata()?.len();
            let (off, n) = range.unwrap_or((0, len as usize));
            anyhow::ensure!(
                off.checked_add(n as u64).is_some_and(|end| end <= len),
                "{name}: read {n} bytes at {off} past its end ({len})"
            );
            f.seek(SeekFrom::Start(off))?;
            let mut buf = vec![0; n];
            f.read_exact(&mut buf)?;
            Ok(buf)
        }
    }

    impl DataSource for ZipSource {
        fn names(&self) -> Vec<String> {
            self.entries.keys().cloned().collect()
        }

        fn fetch<'a>(
            &'a self,
            name: &'a str,
            range: Option<(u64, usize)>,
        ) -> BoxFuture<'a, Result<Vec<u8>>> {
            Box::pin(async move {
                let p = self.path_for(name)?;
                Self::read_file(&p, range, name)
            })
        }
    }

    fn get_extra(env: &mut jni::Env, intent: &jni::objects::JObject, key: &str) -> Option<i32> {
        use jni::{JValue, jni_sig, jni_str};
        let k = env.new_string(key).ok()?;
        let v = env
            .call_method(
                intent,
                jni_str!("getIntExtra"),
                jni_sig!("(Ljava/lang/String;I)I"),
                &[JValue::Object(&k), JValue::Int(-1)],
            )
            .ok()?
            .i()
            .ok()?;
        (v >= 0).then_some(v)
    }

    fn get_string(env: &mut jni::Env, intent: &jni::objects::JObject, key: &str) -> Option<String> {
        use jni::{JValue, jni_sig, jni_str};
        let k = env.new_string(key).ok()?;
        let v = env
            .call_method(
                intent,
                jni_str!("getStringExtra"),
                jni_sig!("(Ljava/lang/String;)Ljava/lang/String;"),
                &[JValue::Object(&k)],
            )
            .ok()?
            .l()
            .ok()?;
        if v.is_null() {
            return None;
        }
        jni::objects::JString::cast_local(env, v)
            .ok()?
            .try_to_string(env)
            .ok()
    }

    /// Reads the Intent set by `GameActivity` in the `:game` process.
    pub fn source_from_intent(app: &winit::platform::android::activity::AndroidApp) -> Option<Source> {
        use jni::{JavaVM, jni_sig, jni_str};
        let vm_ptr = ndk_context::android_context().vm();
        let act_ptr = app.activity_as_ptr();
        if vm_ptr.is_null() || act_ptr.is_null() {
            return None;
        }
        // SAFETY: process JavaVM and android-activity's global activity reference are valid here.
        let vm = unsafe { JavaVM::from_raw(vm_ptr.cast()) };
        vm.attach_current_thread(|env| -> jni::errors::Result<Option<Source>> {
            let act = unsafe { jni::objects::JObject::from_raw(env, act_ptr.cast()) };
            let intent = env
                .call_method(&act, jni_str!("getIntent"), jni_sig!("()Landroid/content/Intent;"), &[])?
                .l()?;
            let kind = get_string(env, &intent, "source_kind");
            let source = match kind.as_deref() {
                Some("folder") => {
                    let dat = get_extra(env, &intent, "dat_fd");
                    let bgm = get_extra(env, &intent, "bgm_fd");
                    match (dat, bgm) {
                        (Some(dat), Some(bgm)) => FdSource::from_fds(dat, bgm)
                            .map(Source::new)
                            .map_err(|e| log::error!("SAF source: {e}"))
                            .ok(),
                        _ => None,
                    }
                }
                Some("zip") => {
                    let fd = get_extra(env, &intent, "zip_fd");
                    let base = get_string(env, &intent, "session_dir")
                        .map(PathBuf::from)
                        .or_else(|| app.internal_data_path())
                        .unwrap_or_else(std::env::temp_dir);
                    fd.and_then(|fd| {
                        SessionDir::create(&base)
                            .and_then(|s| ZipSource::from_fd(fd, s))
                            .map(Source::new)
                            .map_err(|e| log::error!("ZIP source: {e}"))
                            .ok()
                    })
                }
                _ => None,
            };
            if env.exception_check() {
                env.exception_clear();
            }
            Ok(source)
        })
        .ok()
        .flatten()
    }
}

// Game file lookup: exact name first, else a case-insensitive match in `dir` (as on Windows and the web);
// a missing file gives `dir/name` so the read error names it.
#[cfg(not(target_arch = "wasm32"))]
pub fn find_file(dir: &std::path::Path, name: &str) -> std::path::PathBuf {
    let exact = dir.join(name);
    if exact.exists() {
        return exact;
    }
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .find(|e| e.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .map_or(exact, |e| e.path())
}
