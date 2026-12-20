// The game's NativeActivity (lib th08): immersive bars and Back through OnBackInvokedCallback into Rust (platform/back.rs).
package com.zun.th08

import android.app.NativeActivity
import android.content.res.Configuration
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.util.Log
import android.window.OnBackInvokedCallback
import android.window.OnBackInvokedDispatcher
import androidx.annotation.Keep
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import androidx.documentfile.provider.DocumentFile

class GameActivity : NativeActivity() {
    private var backCallback: Any? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        // Open SAF descriptors in this :game process before android_main starts.
        attachSource()
        super.onCreate(savedInstanceState)
        hideBars()
        // Same Esc/Fire/Bomb/Focus overlay as the SDL cores. NativeActivity
        // forwards the synthesized key events into the Rust game input queue.
        com.touhou.engine.GameControls.attach(this)
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            val cb = OnBackInvokedCallback { BackBridge.back() }
            onBackInvokedDispatcher.registerOnBackInvokedCallback(OnBackInvokedDispatcher.PRIORITY_DEFAULT, cb)
            backCallback = cb
        }
    }

    override fun onDestroy() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            (backCallback as? OnBackInvokedCallback)?.let { onBackInvokedDispatcher.unregisterOnBackInvokedCallback(it) }
        }
        super.onDestroy()
    }

    override fun onResume() {
        super.onResume()
        hideBars()
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) hideBars()
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        hideBars()
    }

    private fun attachSource() {
        val i = intent ?: return
        i.putExtra("session_dir", cacheDir.absolutePath)
        val uri = i.getStringExtra("source_uri")?.let(Uri::parse) ?: return
        when (i.getStringExtra("source_kind")) {
            "folder" -> {
                val root = DocumentFile.fromTreeUri(this, uri) ?: return
                fun child(name: String): DocumentFile? =
                    root.listFiles().firstOrNull { it.isFile && it.name.equals(name, ignoreCase = true) }
                val dat = child("th08.dat") ?: return
                val bgm = child("thbgm.dat") ?: return
                openFd(dat.uri)?.let { i.putExtra("dat_fd", it) }
                openFd(bgm.uri)?.let { i.putExtra("bgm_fd", it) }
                Log.i("th08", "SAF folder: ${dat.uri} / ${bgm.uri}")
            }
            "zip" -> openFd(uri)?.let {
                i.putExtra("zip_fd", it)
                Log.i("th08", "SAF ZIP: $uri")
            }
        }
    }

    private fun openFd(uri: Uri): Int? = runCatching {
        contentResolver.openFileDescriptor(uri, "r")?.detachFd()
    }.onFailure { Log.e("th08", "open $uri: $it") }.getOrNull()

    // Status and navigation bars hidden in the whole game (menus too); a swipe from an edge shows them for a moment.
    private fun hideBars() {
        val c = WindowCompat.getInsetsController(window, window.decorView)
        c.systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        c.hide(WindowInsetsCompat.Type.systemBars())
    }
}

// `nativeBack` is bound by Rust with RegisterNatives once the game loop runs; earlier presses are dropped.
@Keep
object BackBridge {
    @JvmStatic
    external fun nativeBack()

    fun back() {
        try {
            nativeBack()
        } catch (_: UnsatisfiedLinkError) {
        }
    }
}
