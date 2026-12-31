package io.github.headtr1ck.game3;

import android.os.Bundle;
import android.os.Process;
import android.view.WindowInsets;
import android.view.WindowInsetsController;

import com.google.androidgamesdk.GameActivity;

/**
 * The game itself. Its process ends with it: the engine keeps a handle to the activity it was started
 * with, so a second start in the same process would crash.
 */
public class PlayActivity extends GameActivity {
    static {
        System.loadLibrary("game3");
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        hideSystemBars();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        if (hasFocus) {
            hideSystemBars();
        }
    }

    /** Also called by the engine when the game has ended. */
    @Override
    public void finish() {
        super.finish();
        Process.killProcess(Process.myPid());
    }

    @Override
    protected void onDestroy() {
        // before the engine is asked to end, for which it would let us wait
        Process.killProcess(Process.myPid());
        super.onDestroy();
    }

    private void hideSystemBars() {
        WindowInsetsController bars = getWindow().getDecorView().getWindowInsetsController();
        if (bars != null) {
            bars.setSystemBarsBehavior(
                    WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            bars.hide(WindowInsets.Type.systemBars());
        }
    }
}
