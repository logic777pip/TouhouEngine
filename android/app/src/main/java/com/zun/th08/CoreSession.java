package com.zun.th08;

import android.app.Activity;
import android.content.ContentResolver;
import android.content.Context;
import android.content.Intent;
import android.net.Uri;
import android.os.ParcelFileDescriptor;
import android.system.Os;
import android.widget.Toast;

import androidx.documentfile.provider.DocumentFile;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.util.ArrayList;
import java.util.HashMap;
import java.util.List;
import java.util.Locale;
import java.util.Map;

/**
 * Opens one user-selected game folder or ZIP for a native core without copying
 * the game archive into the app sandbox.
 *
 * Folder sources are copied into a per-session cache because the native cores
 * open files by path; ZIP sources are unpacked into the same cache by Rust
 * through the ZIP central directory. The cache is deleted when the game
 * Activity finishes (and stale sessions are swept on the next launch).
 */
public final class CoreSession {
    private static final String[] SYSTEM_FONTS = {
            "/system/fonts/NotoSansCJK-Regular.ttc",
            "/system/fonts/NotoSansCJKsc-Regular.otf",
            "/system/fonts/DroidSansFallback.ttf",
    };

    private static final List<ParcelFileDescriptor> KEEP = new ArrayList<>();
    private static File currentDir;

    private CoreSession() {
    }

    public static Intent intentFor(Context context, String titleId, Uri uri, boolean zip, File session) {
        Class<?> cls;
        switch (titleId) {
            case "th06":
                cls = com.zun.th06.GameActivity.class;
                break;
            case "th07":
                cls = com.zun.th07.PerfectCherryBlossom.class;
                break;
            case "th09":
                cls = com.zun.th09.GameActivity.class;
                break;
            case "th10":
                cls = com.zun.th10.GameActivity.class;
                break;
            case "th11":
                cls = com.zun.th11.GameActivity.class;
                break;
            default:
                cls = GameActivity.class;
                break;
        }
        Intent intent = new Intent(context, cls);
        intent.putExtra("source_kind", session != null ? "session" : "folder");
        intent.putExtra("source_uri", uri.toString());
        intent.putExtra("source_zip", zip);
        if (session != null) intent.putExtra("session_dir", session.getAbsolutePath());
        return intent;
    }

    /** Extract the files a core reads into a cache directory. Runs off the UI thread. */
    public static File prepareZip(Context context, Uri uri, String core) throws IOException {
        File dir = new File(context.getCacheDir(), "session/" + core);
        deleteRecursive(dir);
        if (!dir.mkdirs() && !dir.isDirectory()) throw new IOException("无法创建会话目录");
        ParcelFileDescriptor pfd = context.getContentResolver().openFileDescriptor(uri, "r");
        if (pfd == null) throw new IOException("无法打开 ZIP");
        String error;
        try {
            // The Rust reader follows the central directory, which handles ZIP64
            // archives and data descriptors that Android's ZipInputStream reports
            // as "malformed[N]". detachFd transfers the descriptor to native code.
            error = EngineBridge.extractZip(pfd.detachFd(), dir.getAbsolutePath(), core);
        } catch (Throwable e) {
            error = e.getMessage() == null ? e.toString() : e.getMessage();
        }
        ensureFont(dir);
        if (error != null && !error.isEmpty()) throw new IOException("ZIP 解包失败: " + error);
        if ("th06".equals(core)) {
            if (!hasTh06Data(dir)) throw new IOException("ZIP 中没有 th06_*.DAT / th06c_*.DAT");
            if (!hasTh06Bgm(dir)) throw new IOException("ZIP 中没有 BGM/*.ogg");
            return dir;
        }
        String dat = core + ".dat";
        if (!new File(dir, dat).isFile()) throw new IOException("ZIP 中没有 " + dat + " / " + core + "c.dat");
        if (!new File(dir, "thbgm.dat").isFile()) throw new IOException("ZIP 中没有 thbgm.dat");
        return dir;
    }

    /** Copy a folder into the per-process cache. Used for cores that read by path. */
    public static File prepareFolder(Context context, Uri uri, String core) throws IOException {
        DocumentFile tree = DocumentFile.fromTreeUri(context, uri);
        if (tree == null) throw new IOException("无法读取所选文件夹");
        File dir = new File(context.getCacheDir(), "session/" + core);
        deleteRecursive(dir);
        if (!dir.mkdirs() && !dir.isDirectory()) throw new IOException("无法创建会话目录");
        if ("th06".equals(core)) {
            prepareTh06Folder(context, tree, dir);
            ensureFont(dir);
            return dir;
        }
        if (!copyFirst(context, tree, datCandidates(core), new File(dir, core + ".dat"))) {
            throw new IOException("文件夹中没有 " + core + ".dat / " + core + "c.dat");
        }
        if (!copyFirst(context, tree, new String[]{"thbgm.dat"}, new File(dir, "thbgm.dat"))) {
            throw new IOException("文件夹中没有 thbgm.dat");
        }
        if (!copyFirst(context, tree, new String[]{"msgothic.ttc"}, new File(dir, "msgothic.ttc"))) {
            ensureFont(dir);
        }
        return dir;
    }

    private static void prepareTh06Folder(Context context, DocumentFile root, File dir) throws IOException {
        Map<String, DocumentFile> dats = new HashMap<>();
        Map<String, DocumentFile> japanese = new HashMap<>();
        List<DocumentFile> bgm = new ArrayList<>();
        walkTh06(root, dats, japanese, bgm, 0);
        if (dats.isEmpty() && japanese.isEmpty()) {
            throw new IOException("文件夹中没有 th06_*.DAT / th06c_*.DAT");
        }
        Map<String, DocumentFile> chosen = new HashMap<>(japanese);
        chosen.putAll(dats);
        for (Map.Entry<String, DocumentFile> e : chosen.entrySet()) {
            copyDocument(context, e.getValue(), new File(dir, e.getKey()));
        }
        if (bgm.isEmpty()) throw new IOException("文件夹中没有 BGM/*.ogg");
        File bgmDir = new File(dir, "BGM");
        if (!bgmDir.isDirectory() && !bgmDir.mkdirs()) throw new IOException("无法创建 BGM 目录");
        for (DocumentFile f : bgm) {
            String name = f.getName();
            if (name == null) continue;
            File target = new File(bgmDir, name);
            if (!target.exists()) copyDocument(context, f, target);
        }
        try {
            EngineBridge.extractPbg3(dir.getAbsolutePath());
        } catch (Throwable ignored) {
            // The native archive loader remains the primary path.
        }
    }

    private static void walkTh06(DocumentFile dir, Map<String, DocumentFile> chinese,
                                 Map<String, DocumentFile> japanese, List<DocumentFile> bgm, int depth) {
        try {
            for (DocumentFile f : dir.listFiles()) {
                if (f.isDirectory()) {
                    if (depth < 3) walkTh06(f, chinese, japanese, bgm, depth + 1);
                    continue;
                }
                String name = f.getName();
                if (name == null) continue;
                String lower = name.toLowerCase(Locale.ROOT);
                if (lower.startsWith("th06c_") && lower.endsWith(".dat")) {
                    chinese.putIfAbsent("th06" + name.substring(5), f);
                } else if (lower.startsWith("th06_") && lower.endsWith(".dat")) {
                    japanese.putIfAbsent(name, f);
                } else if (lower.endsWith(".ogg")) {
                    bgm.add(f);
                }
            }
        } catch (Exception ignored) {
        }
    }

    private static void copyDocument(Context context, DocumentFile source, File target) throws IOException {
        try (InputStream in = context.getContentResolver().openInputStream(source.getUri());
             FileOutputStream out = new FileOutputStream(target)) {
            if (in == null) throw new IOException("无法打开 " + source.getName());
            copy(in, out);
        }
    }

    private static boolean hasTh06Data(File dir) {
        File[] files = dir.listFiles();
        if (files == null) return false;
        for (File f : files) {
            String n = f.getName().toLowerCase(Locale.ROOT);
            if (n.startsWith("th06_") && n.endsWith(".dat")) return true;
        }
        return false;
    }

    private static boolean hasTh06Bgm(File dir) {
        File[] files = new File(dir, "BGM").listFiles();
        if (files == null) return false;
        for (File f : files) if (f.getName().toLowerCase(Locale.ROOT).endsWith(".ogg")) return true;
        return false;
    }

    private static String[] datCandidates(String core) {
        // Chinese patches use thXXc.dat (and th07.dat/th08.dat stay unchanged);
        // the native cores always open thXX.dat, so the copy is renamed.
        return new String[]{core + "c.dat", core + ".dat"};
    }

    private static boolean copyFirst(Context context, DocumentFile tree, String[] names, File target) throws IOException {
        for (String name : names) {
            DocumentFile found = find(tree, name, 3);
            if (found == null) continue;
            try (InputStream in = context.getContentResolver().openInputStream(found.getUri());
                 FileOutputStream out = new FileOutputStream(target)) {
                if (in == null) continue;
                copy(in, out);
                return true;
            }
        }
        return false;
    }

    /** Build the env-visible data directory for one game Activity. */
    public static File prepare(Activity activity, Intent intent, String core) throws Exception {
        String kind = intent.getStringExtra("source_kind");
        String session = intent.getStringExtra("session_dir");
        File dir;
        if ("folder".equals(kind)) {
            String uriString = intent.getStringExtra("source_uri");
            if (uriString == null) throw new IOException("缺少游戏来源");
            dir = prepareFolder(activity, Uri.parse(uriString), core);
        } else {
            dir = session != null ? new File(session) : new File(activity.getCacheDir(), "session/" + core);
            String uriString = intent.getStringExtra("source_uri");
            if ((!dir.isDirectory()) && uriString != null) {
                Uri uri = Uri.parse(uriString);
                dir = intent.getBooleanExtra("source_zip", false)
                        ? prepareZip(activity, uri, core)
                        : prepareFolder(activity, uri, core);
            }
            if ("th06".equals(core)) {
                if (!hasTh06Data(dir)) throw new IOException("会话目录中没有 th06_*.DAT");
                if (!hasTh06Bgm(dir)) throw new IOException("会话目录中没有 BGM/*.ogg");
            } else if (!new File(dir, core + ".dat").isFile()) {
                throw new IOException("会话目录中没有 " + core + ".dat");
            }
        }
        currentDir = dir;
        applyEnv(activity, dir, core);
        return dir;
    }

    private static void applyEnv(Activity activity, File dir, String core) throws Exception {
        File save = new File(activity.getFilesDir(), "saves/" + core);
        if (!save.isDirectory() && !save.mkdirs()) throw new IOException("无法创建存档目录");
        Os.setenv("TOUHOU_DATA_DIR", dir.getAbsolutePath(), true);
        Os.setenv("TOUHOU_SAVE_DIR", save.getAbsolutePath(), true);
    }

    private static File linkFolder(Activity activity, Uri uri, String core) throws Exception {
        DocumentFile tree = DocumentFile.fromTreeUri(activity, uri);
        if (tree == null) throw new IOException("无法读取所选文件夹");
        File dir = new File(activity.getCacheDir(), "session/" + core);
        deleteRecursive(dir);
        if (!dir.mkdirs() && !dir.isDirectory()) throw new IOException("无法创建会话目录");

        String dat = core + ".dat";
        DocumentFile datFile = find(tree, dat, 3);
        if (datFile == null && "th10".equals(core)) datFile = find(tree, "th10c.dat", 3);
        if (datFile == null) throw new IOException("文件夹中没有 " + dat);
        link(activity.getContentResolver(), datFile, new File(dir, dat));

        DocumentFile bgm = find(tree, "thbgm.dat", 3);
        if (bgm == null) throw new IOException("文件夹中没有 thbgm.dat");
        link(activity.getContentResolver(), bgm, new File(dir, "thbgm.dat"));

        DocumentFile font = find(tree, "msgothic.ttc", 3);
        if (font != null) link(activity.getContentResolver(), font, new File(dir, "msgothic.ttc"));
        else ensureFont(dir);
        return dir;
    }

    private static void link(ContentResolver resolver, DocumentFile source, File target) throws Exception {
        ParcelFileDescriptor pfd = resolver.openFileDescriptor(source.getUri(), "r");
        if (pfd == null) throw new IOException("无法打开 " + source.getName());
        KEEP.add(pfd);
        try {
            target.delete();
            Os.symlink("/proc/self/fd/" + pfd.getFd(), target.getAbsolutePath());
        } catch (Exception e) {
            // Some providers hand out pipes; fall back to a private cache copy.
            try (InputStream in = resolver.openInputStream(source.getUri());
                 FileOutputStream out = new FileOutputStream(target)) {
                if (in == null) throw e;
                copy(in, out);
            }
        }
    }

    private static DocumentFile find(DocumentFile dir, String name, int depth) {
        DocumentFile caseInsensitive = null;
        try {
            for (DocumentFile f : dir.listFiles()) {
                if (!f.isFile()) continue;
                if (name.equals(f.getName())) return f;
                if (caseInsensitive == null && name.equalsIgnoreCase(f.getName())) caseInsensitive = f;
            }
            if (depth > 0) {
                for (DocumentFile f : dir.listFiles()) {
                    if (!f.isDirectory()) continue;
                    DocumentFile hit = find(f, name, depth - 1);
                    if (hit != null && name.equals(hit.getName())) return hit;
                    if (caseInsensitive == null && hit != null) caseInsensitive = hit;
                }
            }
        } catch (Exception ignored) {
        }
        return caseInsensitive;
    }

    private static void ensureFont(File dir) {
        File font = new File(dir, "msgothic.ttc");
        if (font.exists()) return;
        for (String path : SYSTEM_FONTS) {
            if (!new File(path).isFile()) continue;
            try {
                Os.symlink(path, font.getAbsolutePath());
                return;
            } catch (Exception ignored) {
            }
        }
    }

    private static void copy(InputStream in, java.io.OutputStream out) throws IOException {
        byte[] buf = new byte[1 << 20];
        int n;
        while ((n = in.read(buf)) > 0) out.write(buf, 0, n);
    }

    public static void cleanup(Activity activity, String core) {
        if (!activity.isFinishing()) return;
        for (ParcelFileDescriptor p : KEEP) {
            try {
                p.close();
            } catch (Exception ignored) {
            }
        }
        KEEP.clear();
        if (currentDir != null) {
            deleteRecursive(currentDir);
            currentDir = null;
        }
    }

    /** Remove session data left behind by a killed process; never touch recent data. */
    public static void sweep(Context context) {
        File root = new File(context.getCacheDir(), "session");
        File[] children = root.listFiles();
        if (children == null) return;
        long cutoff = System.currentTimeMillis() - 10L * 60 * 1000;
        for (File child : children) {
            if (child.lastModified() < cutoff) deleteRecursive(child);
        }
    }

    static void toast(Activity activity, String message) {
        Toast.makeText(activity, message, Toast.LENGTH_LONG).show();
    }

    private static void deleteRecursive(File file) {
        if (!file.exists()) return;
        File[] children = file.listFiles();
        if (children != null) for (File child : children) deleteRecursive(child);
        //noinspection ResultOfMethodCallIgnored
        file.delete();
    }
}
