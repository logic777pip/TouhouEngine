// Universal Touhou integer-work launcher: folder/ZIP import, auto-detection and
// the copyright notice. The TH08 native core is the first runtime; other titles
// are detected now and get per-title cores without changing this screen.
package com.zun.th08

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.provider.OpenableColumns
import androidx.activity.ComponentActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.Card
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.res.painterResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.documentfile.provider.DocumentFile
import org.json.JSONArray
import org.json.JSONObject

class EngineLauncherActivity : ComponentActivity() {
    private var picked by mutableStateOf<Picked?>(null)
    private var detection by mutableStateOf<Detection?>(null)
    private var busy by mutableStateOf(false)
    private var error by mutableStateOf<String?>(null)
    private var showDisclaimer by mutableStateOf(false)

    private val prefs by lazy { getSharedPreferences("engine", MODE_PRIVATE) }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        CoreSession.sweep(this)
        showDisclaimer = !prefs.getBoolean("disclaimer_accepted", false)
        enableEdgeToEdge()
        setContent {
            MaterialTheme {
                Surface(modifier = Modifier.fillMaxSize()) {
                    EngineScreen(
                        picked = picked,
                        detection = detection,
                        busy = busy,
                        error = error,
                        onPickFolder = { folderPicker.launch(null) },
                        onPickZip = { zipPicker.launch(arrayOf("application/zip", "application/x-zip-compressed", "application/octet-stream")) },
                        onPlay = ::play,
                        onDisclaimer = { showDisclaimer = true },
                    )
                }
            }
            if (showDisclaimer) {
                DisclaimerDialog(
                    onAccept = {
                        prefs.edit().putBoolean("disclaimer_accepted", true).apply()
                        showDisclaimer = false
                    },
                )
            }
        }
    }

    private val folderPicker = registerForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        if (uri == null) return@registerForActivityResult
        runCatching {
            contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        inspectFolder(uri)
    }

    private val zipPicker = registerForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri == null) return@registerForActivityResult
        runCatching {
            contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION)
        }
        inspectZip(uri)
    }

    private fun inspectFolder(uri: Uri) {
        busy = true
        error = null
        detection = null
        picked = Picked(uri, zip = false, name = runCatching { displayName(uri) }.getOrDefault("游戏文件夹"))
        Thread {
            val result = runCatching {
                val root = DocumentFile.fromTreeUri(this, uri)
                    ?: error("无法读取所选文件夹")
                val names = mutableListOf<String>()
                val headers = JSONObject()
                fun scan(dir: DocumentFile, depth: Int) {
                    dir.listFiles().forEach { f ->
                        if (f.isDirectory) {
                            if (depth > 0) scan(f, depth - 1)
                            return@forEach
                        }
                        val name = f.name ?: return@forEach
                        names += name
                        val lower = name.lowercase()
                        val key = (lower.matches(Regex("th\\d\\dc?\\.(dat|exe)")) || lower == "thbgm.dat"
                            || lower == "thmhj.exe" || lower == "thmhjhp.exe")
                        if (key) {
                            val bytes = contentResolver.openInputStream(f.uri)?.use { input ->
                                val buf = ByteArray(64)
                                val n = input.read(buf)
                                if (n > 0) buf.copyOf(n) else ByteArray(0)
                            } ?: ByteArray(0)
                            headers.put(name, bytes.joinToString("") { "%02x".format(it.toInt() and 0xff) })
                        }
                    }
                }
                scan(root, 2)
                val json = EngineBridge.detectFolder(JSONArray(names).toString(), headers.toString())
                Detection.parse(json)
            }
            runOnUiThread {
                busy = false
                result.onSuccess { detection = it }
                    .onFailure { error = it.message ?: it.toString() }
            }
        }.start()
    }

    private fun inspectZip(uri: Uri) {
        busy = true
        error = null
        detection = null
        picked = Picked(uri, zip = true, name = runCatching { displayName(uri) }.getOrDefault("游戏 ZIP"))
        Thread {
            val result = runCatching {
                val pfd = contentResolver.openFileDescriptor(uri, "r")
                    ?: error("无法打开 ZIP")
                val fd = pfd.detachFd()
                Detection.parse(EngineBridge.detectZip(fd))
            }
            runOnUiThread {
                busy = false
                result.onSuccess { detection = it }
                    .onFailure { error = it.message ?: it.toString() }
            }
        }.start()
    }

    private fun play() {
        val p = picked ?: return
        val d = detection ?: return
        if (!d.canPlay) return
        val title = d.best?.titleId ?: return
        if (title == "th06" || title == "th07" || title == "th09" || title == "th10" || title == "th11") {
            busy = true
            error = null
            Thread {
                val result = runCatching {
                    if (p.zip) CoreSession.prepareZip(applicationContext, p.uri, title)
                    else CoreSession.prepareFolder(applicationContext, p.uri, title)
                }
                runOnUiThread {
                    busy = false
                    result.onSuccess { session ->
                        runCatching { startActivity(CoreSession.intentFor(this, title, p.uri, p.zip, session)) }
                            .onFailure { error = it.message ?: it.toString() }
                    }.onFailure { error = it.message ?: it.toString() }
                }
            }.start()
            return
        }
        val i = if (title == "th06" || title == "th07" || title == "th09" || title == "th10" || title == "th11") {
            CoreSession.intentFor(this, title, p.uri, false, null)
        } else {
            Intent(this, GameActivity::class.java).apply {
                putExtra("source_kind", if (p.zip) "zip" else "folder")
                putExtra("source_uri", p.uri.toString())
            }
        }
        startActivity(i)
    }

    private fun displayName(uri: Uri): String {
        contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use {
            if (it.moveToFirst()) return it.getString(0) ?: uri.lastPathSegment ?: "游戏数据"
        }
        return uri.lastPathSegment ?: "游戏数据"
    }

    data class Picked(val uri: Uri, val zip: Boolean, val name: String)
}

data class Candidate(
    val titleId: String,
    val nameZh: String,
    val nameEn: String,
    val platform: String,
    val family: String,
    val confidence: Int,
    val runtime: String,
    val evidence: List<String>,
)

data class Detection(
    val best: Candidate?,
    val candidates: List<Candidate>,
    val canPlay: Boolean,
    val message: String,
) {
    companion object {
        fun parse(s: String): Detection {
            val o = JSONObject(s)
            fun cand(x: JSONObject): Candidate {
                val ev = x.optJSONArray("evidence") ?: JSONArray()
                return Candidate(
                    x.optString("title_id"),
                    x.optString("name_zh"),
                    x.optString("name_en"),
                    x.optString("platform"),
                    x.optString("family"),
                    x.optInt("confidence"),
                    x.optString("runtime"),
                    (0 until ev.length()).map(ev::optString),
                )
            }
            val c = o.optJSONArray("candidates") ?: JSONArray()
            return Detection(
                o.optJSONObject("best")?.let(::cand),
                (0 until c.length()).map { cand(c.getJSONObject(it)) },
                o.optBoolean("can_play"),
                o.optString("message"),
            )
        }
    }
}

@Composable
private fun EngineScreen(
    picked: EngineLauncherActivity.Picked?,
    detection: Detection?,
    busy: Boolean,
    error: String?,
    onPickFolder: () -> Unit,
    onPickZip: () -> Unit,
    onPlay: () -> Unit,
    onDisclaimer: () -> Unit,
) {
    Box(Modifier.fillMaxSize()) {
        Image(
            painter = painterResource(R.drawable.launcher_background),
            contentDescription = null,
            modifier = Modifier.fillMaxSize(),
            contentScale = ContentScale.Crop,
        )
        Box(Modifier.fillMaxSize().background(Color(0x33000000)))
        Column(
            modifier = Modifier.fillMaxSize().padding(12.dp)
                .clip(RoundedCornerShape(22.dp))
                .background(Color(0xE6FFF8EC))
                .verticalScroll(rememberScrollState())
                .padding(20.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp),
        ) {
        Text("东方引擎 / Touhou Engine", style = MaterialTheme.typography.headlineSmall, fontWeight = FontWeight.Bold)
        Text("Rust 原生 Android 引擎 · 自动识别 TH01–TH19", style = MaterialTheme.typography.bodyMedium)
        Text(
            "公开安装包不包含任何游戏数据。请选择你自己合法持有的游戏文件夹或 ZIP。",
            style = MaterialTheme.typography.bodySmall,
        )

        Row(horizontalArrangement = Arrangement.spacedBy(10.dp)) {
            Button(onClick = onPickFolder, enabled = !busy) { Text("选择文件夹") }
            Button(onClick = onPickZip, enabled = !busy) { Text("选择 ZIP") }
        }

        if (busy) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                CircularProgressIndicator(modifier = Modifier.width(22.dp))
                Spacer(Modifier.width(12.dp))
                Text("正在识别…")
            }
        }

        picked?.let {
            Card(modifier = Modifier.fillMaxWidth()) {
                Column(Modifier.padding(14.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                    Text(if (it.zip) "ZIP" else "文件夹", style = MaterialTheme.typography.labelMedium)
                    Text(it.name, style = MaterialTheme.typography.bodyLarge)
                }
            }
        }

        error?.let {
            Text("错误：$it", color = MaterialTheme.colorScheme.error)
        }

        detection?.let { d ->
            d.best?.let { b ->
                Card(modifier = Modifier.fillMaxWidth()) {
                    Column(Modifier.padding(16.dp), verticalArrangement = Arrangement.spacedBy(6.dp)) {
                        Text(b.nameZh, style = MaterialTheme.typography.titleLarge, fontWeight = FontWeight.Bold)
                        Text(b.nameEn, style = MaterialTheme.typography.bodyMedium)
                        val family = when (b.family) {
                            "gen1" -> "第一代引擎"
                            "gen2" -> "第二代引擎"
                            else -> null
                        }
                        Text(
                            listOfNotNull(
                                b.titleId.uppercase(),
                                family,
                                if (b.platform == "windows") "Windows" else "PC-98",
                                "置信度 ${b.confidence}%",
                            ).joinToString(" · "),
                        )
                        Text(
                            if (b.runtime == "native") "运行内核：原生内核（已内置）"
                            else "运行内核：待加入（当前版本先完成检测与导入）",
                            style = MaterialTheme.typography.bodyMedium,
                        )
                        if (b.evidence.isNotEmpty()) {
                            Text("识别依据：", style = MaterialTheme.typography.labelMedium)
                            b.evidence.take(6).forEach { Text("· $it", style = MaterialTheme.typography.bodySmall) }
                        }
                    }
                }
            }
            Text(d.message, style = MaterialTheme.typography.bodyMedium)
            Button(onClick = onPlay, enabled = d.canPlay && !busy) {
                Text(if (d.canPlay) "开始游戏" else "该作内核尚未内置")
            }
        }

        if (detection == null && !busy && error == null && picked != null) {
            Text("未识别到整数作。请确认压缩包内包含 thNN.dat / thNN.exe 或 PC-98 磁盘镜像。")
        }

        Spacer(Modifier.height(8.dp))
        OutlinedButton(onClick = onDisclaimer) { Text("免责声明") }
        Text(
            "支持路线：TH06–TH11 原生可玩；TH01–TH19 自动检测。其余作品需要逐作原生内核，后续版本加入。",
            style = MaterialTheme.typography.bodySmall,
        )
        }
    }
}

@Composable
private fun DisclaimerDialog(onAccept: () -> Unit) {
    AlertDialog(
        onDismissRequest = {},
        title = { Text("免责声明与版权说明") },
        text = {
            Column(Modifier.verticalScroll(rememberScrollState()), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Text("1. 本应用是非官方、非盈利的技术项目，与上海爱丽丝幻乐团、ZUN 无任何关联。")
                Text("2. 应用不包含、不下载、不分发任何东方 Project 游戏数据、图像、音乐或可执行文件。")
                Text("3. 你必须自行合法持有原作，并仅将本应用用于个人、非商业用途。")
                Text("4. 文件夹数据通过 Android SAF 只读访问，仅为运行所需文件复制到应用缓存，退出时删除。")
                Text("5. ZIP 仅在运行期间解包到应用缓存，退出或下次启动时删除；不会写入长期存储。")
                Text("6. 请勿分享、上传或销售包含游戏数据的安装包或缓存。")
                Text("7. 代码按 GPL-3.0-or-later 提供；游戏及角色版权归 Team Shanghai Alice / ZUN 所有。")
                Text("点击“同意”表示你已阅读并遵守以上说明。")
            }
        },
        confirmButton = { TextButton(onClick = onAccept) { Text("同意") } },
    )
}
