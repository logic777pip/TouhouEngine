package com.zun.th07;

import android.os.Bundle;
import android.widget.Toast;

import com.zun.th08.CoreSession;

import org.libsdl.app.SDLActivity;

/**
 * TH07 SDL3 entry point. The universal launcher hands us a folder or a cache
 * session; the data directory is exported through TOUHOU_DATA_DIR before SDL
 * starts the game thread.
 */
public class PerfectCherryBlossom extends SDLActivity {
    @Override
    protected void onCreate(Bundle state) {
        try {
            CoreSession.prepare(this, getIntent(), "th07");
        } catch (Throwable e) {
            Toast.makeText(this, "TH07 数据准备失败: " + e.getMessage(), Toast.LENGTH_LONG).show();
            finish();
            return;
        }
        super.onCreate(state);
        com.touhou.engine.GameControls.attach(this);
    }

    @Override
    protected String[] getLibraries() {
        return new String[]{"SDL3", "SDL3_image", "SDL3_ttf", "th07main"};
    }

    @Override
    protected void onDestroy() {
        if (isFinishing() && !isChangingConfigurations()) CoreSession.cleanup(this, "th07");
        super.onDestroy();
    }
}
