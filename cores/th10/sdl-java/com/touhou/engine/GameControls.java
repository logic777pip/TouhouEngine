package com.touhou.engine;

import android.app.Activity;
import android.content.pm.ActivityInfo;
import android.graphics.drawable.GradientDrawable;
import android.os.Build;
import android.os.Handler;
import android.os.Looper;
import android.os.SystemClock;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceView;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.widget.Button;
import android.widget.FrameLayout;
import android.widget.LinearLayout;

/**
 * One control overlay shared by every SDL core. Keeping the layout and key
 * codes in one class means TH06/07/09/10/11 all expose the same Esc, Fire,
 * Bomb and Focus buttons, independent of the native touch policy.
 */
public final class GameControls {
    private GameControls() {
    }

    public static void attach(Activity activity) {
        activity.setRequestedOrientation(ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE);

        // Do not add a full-screen transparent container: on Android it owns
        // the touch stream and the SDL surface underneath stops receiving
        // fingers. Each button is its own top-level view with wrap-content
        // bounds instead.
        LinearLayout actions = new LinearLayout(activity);
        actions.setOrientation(LinearLayout.VERTICAL);
        actions.setGravity(Gravity.END | Gravity.BOTTOM);
        actions.addView(holdButton(activity, "FIRE", KeyEvent.KEYCODE_Z));
        actions.addView(holdButton(activity, "BOMB", KeyEvent.KEYCODE_X));
        actions.addView(holdButton(activity, "FOCUS", KeyEvent.KEYCODE_SHIFT_LEFT));

        FrameLayout.LayoutParams actionsParams = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        actionsParams.gravity = Gravity.END | Gravity.BOTTOM;
        actionsParams.rightMargin = dp(activity, 18);
        actionsParams.bottomMargin = dp(activity, 18);
        activity.addContentView(actions, actionsParams);

        Button esc = holdButton(activity, "ESC", KeyEvent.KEYCODE_ESCAPE);
        FrameLayout.LayoutParams escParams = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        escParams.gravity = Gravity.START | Gravity.TOP;
        escParams.leftMargin = dp(activity, 18);
        escParams.topMargin = dp(activity, 18);
        activity.addContentView(esc, escParams);
        request60Hz(activity);
    }

    private static Button holdButton(Activity activity, String label, final int keyCode) {
        Button button = new Button(activity);
        button.setText(label);
        button.setAllCaps(false);
        button.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12f);
        button.setTextColor(0xE6FFFFFF);
        GradientDrawable background = new GradientDrawable();
        background.setShape(GradientDrawable.RECTANGLE);
        background.setCornerRadius(dp(activity, 10));
        background.setColor(0x40000000);
        background.setStroke(Math.max(1, dp(activity, 2)), 0xB3FFFFFF);
        button.setBackground(background);
        button.setAlpha(0.72f);
        button.setPadding(dp(activity, 10), 0, dp(activity, 10), 0);
        button.setMinWidth(0);
        button.setMinimumWidth(0);
        button.setMinHeight(0);
        button.setMinimumHeight(0);
        button.setFocusable(false);
        button.setLayoutParams(new LinearLayout.LayoutParams(dp(activity, 78), dp(activity, 46)));
        button.setOnTouchListener(new View.OnTouchListener() {
            @Override
            public boolean onTouch(View v, MotionEvent event) {
                switch (event.getActionMasked()) {
                    case MotionEvent.ACTION_DOWN:
                        v.setPressed(true);
                        sendKey(v, keyCode, true);
                        return true;
                    case MotionEvent.ACTION_UP:
                    case MotionEvent.ACTION_CANCEL:
                        v.setPressed(false);
                        sendKey(v, keyCode, false);
                        return true;
                    default:
                        return true;
                }
            }
        });
        return button;
    }

    private static void sendKey(View view, int keyCode, boolean down) {
        Activity activity = (Activity) view.getContext();
        // SDL activities expose a static onNativeKeyDown/Up JNI hook. Calling it
        // directly avoids depending on which view currently owns focus.
        if (injectSdlKey(activity, keyCode, down)) return;
        long now = SystemClock.uptimeMillis();
        KeyEvent event = new KeyEvent(now, now, down ? KeyEvent.ACTION_DOWN : KeyEvent.ACTION_UP, keyCode, 0);
        activity.dispatchKeyEvent(event);
    }

    private static boolean injectSdlKey(Activity activity, int keyCode, boolean down) {
        String name = down ? "onNativeKeyDown" : "onNativeKeyUp";
        Class<?> type = activity.getClass();
        while (type != null) {
            try {
                java.lang.reflect.Method method = type.getDeclaredMethod(name, int.class);
                method.setAccessible(true);
                method.invoke(null, keyCode);
                return true;
            } catch (NoSuchMethodException ignored) {
                type = type.getSuperclass();
            } catch (Throwable ignored) {
                return false;
            }
        }
        return false;
    }

    public static void request60Hz(final Activity activity) {
        try {
            android.view.Display display = activity.getWindowManager().getDefaultDisplay();
            android.view.Display.Mode best = null;
            for (android.view.Display.Mode mode : display.getSupportedModes()) {
                if (Math.abs(mode.getRefreshRate() - 60f) <= 1f) {
                    if (best == null || mode.getModeId() < best.getModeId()) best = mode;
                }
            }
            if (best != null) {
                WindowManager.LayoutParams params = activity.getWindow().getAttributes();
                if (params.preferredDisplayModeId != best.getModeId()) {
                    params.preferredDisplayModeId = best.getModeId();
                    activity.getWindow().setAttributes(params);
                }
            }
        } catch (Throwable ignored) {
        }
        if (Build.VERSION.SDK_INT < 30) return;
        final long[] delays = {600, 2000};
        for (final long delay : delays) {
            new Handler(Looper.getMainLooper()).postDelayed(new Runnable() {
                @Override
                public void run() {
                    try {
                        Surface surface = findSurface(activity.getWindow().getDecorView());
                        if (surface != null && surface.isValid()) {
                            if (Build.VERSION.SDK_INT >= 31) {
                                surface.setFrameRate(60f, Surface.FRAME_RATE_COMPATIBILITY_FIXED_SOURCE,
                                        Surface.CHANGE_FRAME_RATE_ALWAYS);
                            } else {
                                surface.setFrameRate(60f, Surface.FRAME_RATE_COMPATIBILITY_FIXED_SOURCE);
                            }
                        }
                    } catch (Throwable ignored) {
                    }
                }
            }, delay);
        }
    }

    private static Surface findSurface(View view) {
        if (view instanceof SurfaceView) return ((SurfaceView) view).getHolder().getSurface();
        if (view instanceof ViewGroup) {
            ViewGroup group = (ViewGroup) view;
            for (int i = 0; i < group.getChildCount(); i++) {
                Surface found = findSurface(group.getChildAt(i));
                if (found != null && found.isValid()) return found;
            }
        }
        return null;
    }

    private static int dp(Activity activity, int value) {
        return Math.round(value * activity.getResources().getDisplayMetrics().density);
    }
}
