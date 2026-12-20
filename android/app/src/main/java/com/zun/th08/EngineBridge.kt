// Title detection from SAF metadata / ZIP. Rust never receives game bytes for a
// folder scan; a ZIP descriptor is opened read-only and closed before returning.
package com.zun.th08

import androidx.annotation.Keep

@Keep
object EngineBridge {
    init {
        System.loadLibrary("th08")
    }

    @JvmStatic
    external fun detectFolder(namesJson: String, headersJson: String): String

    @JvmStatic
    external fun detectZip(fd: Int): String

    /** Extract only the core's data files; returns "" on success or an error message. */
    @JvmStatic
    external fun extractZip(fd: Int, destDir: String, core: String): String

    /** Expose TH06 PBG3 startup assets as loose files for folder imports. */
    @JvmStatic
    external fun extractPbg3(dir: String): String
}
