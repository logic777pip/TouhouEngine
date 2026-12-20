package com.zun.th11;

import android.os.Bundle;
import android.widget.Toast;

import com.zun.th08.CoreSession;

/** TH11 entry point: same SDL2 glue as TH10, own process and libth11main.so. */
public class GameActivity extends com.zun.th10.sdl.SDLActivity {
    @Override
    protected void onCreate(Bundle state) {
        try {
            CoreSession.prepare(this, getIntent(), "th11");
        } catch (Throwable e) {
            Toast.makeText(this, "TH11 数据准备失败: " + e.getMessage(), Toast.LENGTH_LONG).show();
            finish();
            return;
        }
        super.onCreate(state);
    }

    @Override
    protected String[] getLibraries() {
        return new String[]{"SDL2", "th11main"};
    }

    @Override
    protected String getMainSharedObject() {
        return "libth11main.so";
    }

    @Override
    protected void onDestroy() {
        if (isFinishing() && !isChangingConfigurations()) CoreSession.cleanup(this, "th11");
        super.onDestroy();
    }
}
