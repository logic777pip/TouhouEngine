package com.zun.th09;

import android.os.Bundle;
import android.widget.Toast;

import com.zun.th08.CoreSession;

/**
 * TH09 entry point. It reuses the renamed SDL2 Java glue from the TH10 core
 * (the SDL2 JNI symbols are patched to com.zun.th10.sdl), but runs in its own
 * process and loads libth09main.so.
 */
public class GameActivity extends com.zun.th10.sdl.SDLActivity {
    @Override
    protected void onCreate(Bundle state) {
        try {
            CoreSession.prepare(this, getIntent(), "th09");
        } catch (Throwable e) {
            Toast.makeText(this, "TH09 数据准备失败: " + e.getMessage(), Toast.LENGTH_LONG).show();
            finish();
            return;
        }
        super.onCreate(state);
    }

    @Override
    protected String[] getLibraries() {
        return new String[]{"SDL2", "th09main"};
    }

    @Override
    protected String getMainSharedObject() {
        return "libth09main.so";
    }

    @Override
    protected void onDestroy() {
        if (isFinishing() && !isChangingConfigurations()) CoreSession.cleanup(this, "th09");
        super.onDestroy();
    }
}
