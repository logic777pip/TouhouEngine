package com.zun.th06;

import android.os.Bundle;
import android.widget.Toast;

import com.zun.th08.CoreSession;

/** TH06 entry point: SDL2 glue (shared with TH10) and libth06main.so. */
public class GameActivity extends com.zun.th10.sdl.SDLActivity {
    @Override
    protected void onCreate(Bundle state) {
        try {
            CoreSession.prepare(this, getIntent(), "th06");
        } catch (Throwable e) {
            Toast.makeText(this, "TH06 数据准备失败: " + e.getMessage(), Toast.LENGTH_LONG).show();
            finish();
            return;
        }
        super.onCreate(state);
    }

    @Override
    protected String[] getLibraries() {
        return new String[]{"SDL2", "th06main"};
    }

    @Override
    protected String getMainSharedObject() {
        return "libth06main.so";
    }

    @Override
    protected void onDestroy() {
        if (isFinishing() && !isChangingConfigurations()) CoreSession.cleanup(this, "th06");
        super.onDestroy();
    }
}
