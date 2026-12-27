package io.github.mobereal.keel;

import android.app.Activity;
import android.app.PendingIntent;
import android.content.BroadcastReceiver;
import android.content.Context;
import android.content.Intent;
import android.content.pm.ActivityInfo;
import android.content.pm.PackageInstaller;
import android.content.res.Configuration;
import android.graphics.Insets;
import android.opengl.EGL14;
import android.opengl.EGLConfig;
import android.opengl.EGLDisplay;
import android.os.Build;
import android.os.Bundle;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.system.ErrnoException;
import android.system.Os;
import android.util.Log;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.View;
import android.view.WindowInsets;
import android.widget.FrameLayout;
import java.io.ByteArrayOutputStream;
import java.io.FileNotFoundException;
import java.io.IOException;
import java.io.InputStream;
import java.io.OutputStream;
import java.net.HttpURLConnection;
import java.net.URL;
import java.security.GeneralSecurityException;
import java.security.MessageDigest;
import quad_native.QuadNative;

/**
 * The app around the game: it gives the game a surface to draw on, and passes on touches,
 * the Back button, and the app being put aside and picked up again. Most of it comes from
 * MoBe Capsize, and is based on the MainActivity that comes with miniquad (MIT or
 * Apache-2.0 licence).
 */
public class MainActivity extends Activity {
    static {
        System.loadLibrary("keel");
    }

    /** Whether the Back button has something to do in the game (src/android.rs). */
    static native boolean canGoBack();

    /** Whether the game is being used. It pauses, and stops drawing, when it isn't. */
    static native void setInFront(boolean yes);

    /** How many of the pixels drawn make one of Android's units. */
    static native void setDensity(float density);

    /** How many samples a pixel can have, for smooth edges. The game can't start with more. */
    static native void setSamples(int samples);

    /** What the file about the latest release says: empty if there is none, null if offline. */
    static native void updateChecked(byte[] answer);

    /** How an update goes: one of the numbers below (src/update_android.rs has them too). */
    static native void updateStatus(int status);

    private static final int UPDATE_ASKING = 0, UPDATE_CANCELLED = 1, UPDATE_NOT_DOWNLOADED = 2;
    private static final int UPDATE_DAMAGED = 3, UPDATE_NOT_INSTALLED = 4;

    /** With light graphics, the shorter side of the picture has this many pixels at most. */
    private static final int COARSE = 720;

    /** The game on screen, for UpdateNews to find. */
    private static MainActivity current;

    private GameSurface game;

    /** Android's question whether to update, while the game isn't in front to show it. */
    private Intent question;
    private boolean inFront;

    @Override
    protected void onCreate(Bundle saved) {
        super.onCreate(saved);
        try {
            // Where the game keeps its settings, statistics and the ship being loaded.
            Os.setenv("KEEL_DIR", getFilesDir().getPath(), true);
        } catch (ErrnoException e) {
            // The game still plays, but can't remember anything.
        }
        holdUpright();
        game = new GameSurface(this);
        FrameLayout frame = new FrameLayout(this);
        frame.setBackgroundResource(R.color.dark_sea);
        frame.addView(game);
        // Keep the game clear of the clock, the camera and the navigation bar.
        frame.setOnApplyWindowInsetsListener((view, insets) -> {
            if (Build.VERSION.SDK_INT >= 30) {
                Insets bars = insets.getInsets(
                        WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                view.setPadding(bars.left, bars.top, bars.right, bars.bottom);
            }
            return insets;
        });
        setContentView(frame);
        game.requestFocus();
        setSamples(hasSamples(4) ? 4 : hasSamples(2) ? 2 : 0);
        QuadNative.activityOnCreate(this);
        current = this;
    }

    /** Whether this phone can draw what miniquad will ask for with so many samples. */
    private static boolean hasSamples(int samples) {
        EGLDisplay display = EGL14.eglGetDisplay(EGL14.EGL_DEFAULT_DISPLAY);
        int[] version = new int[2];
        if (!EGL14.eglInitialize(display, version, 0, version, 1)) {
            return false;
        }
        int[] wanted = {
            EGL14.EGL_SURFACE_TYPE, EGL14.EGL_WINDOW_BIT,
            EGL14.EGL_RED_SIZE, 8, EGL14.EGL_GREEN_SIZE, 8, EGL14.EGL_BLUE_SIZE, 8,
            EGL14.EGL_DEPTH_SIZE, 16, EGL14.EGL_SAMPLES, samples, EGL14.EGL_NONE,
        };
        EGLConfig[] found = new EGLConfig[1];
        int[] count = new int[1];
        return EGL14.eglChooseConfig(display, wanted, 0, found, 0, 1, count, 0) && count[0] > 0;
    }

    /** The hold is high and narrow, so a phone is held upright. A tablet turns freely. */
    private void holdUpright() {
        boolean phone = getResources().getConfiguration().smallestScreenWidthDp < 600;
        setRequestedOrientation(phone
                ? ActivityInfo.SCREEN_ORIENTATION_USER_PORTRAIT
                : ActivityInfo.SCREEN_ORIENTATION_FULL_USER);
    }

    @Override
    public void onConfigurationChanged(Configuration now) {
        super.onConfigurationChanged(now);
        // A foldable's two screens can differ, and the size of everything is a phone setting.
        holdUpright();
        game.measurePixels();
    }

    @Override
    protected void onResume() {
        super.onResume();
        setInFront(true);
        QuadNative.activityOnResume();
        inFront = true;
        askToInstall();
    }

    @Override
    protected void onPause() {
        super.onPause();
        inFront = false;
        setInFront(false);
        QuadNative.activityOnPause(); // this also silences the music
    }

    @Override
    protected void onDestroy() {
        super.onDestroy();
        QuadNative.activityOnDestroy();
        // The ship is saved after every crate, and the game's library can't be started twice
        // in one process, so end the process as well.
        System.exit(0);
    }

    // miniquad looks these up by name. The game never uses the keyboard or full screen.
    public void setFullScreen(boolean on) {}

    public void showKeyboard(boolean show) {}

    // The game calls the public methods below (src/android.rs), from its own thread.

    /** Shake the phone: strength from 1 to 255. */
    public void vibrate(int strength, int milliseconds) {
        Vibrator vibrator = (Vibrator) getSystemService(VIBRATOR_SERVICE);
        if (vibrator != null && vibrator.hasVibrator()) {
            vibrator.vibrate(VibrationEffect.createOneShot(milliseconds, strength));
        }
    }

    /** Draw fewer pixels than the screen has, for light graphics. Android enlarges them. */
    public void drawCoarsely(boolean yes) {
        runOnUiThread(() -> {
            game.coarse = yes;
            game.measurePixels();
        });
    }

    /** Read the file about the latest release. */
    public void checkForUpdate(String url) {
        new Thread(() -> {
            byte[] answer = null;
            try (InputStream in = open(url)) {
                ByteArrayOutputStream all = new ByteArrayOutputStream();
                copy(in, all, null, 65536);
                answer = all.toByteArray();
            } catch (FileNotFoundException e) {
                answer = new byte[0];
            } catch (IOException | RuntimeException e) {
                // Most likely, there's no internet.
            }
            updateChecked(answer);
        }).start();
    }

    /** Download a new version of the app and hand it to Android, which asks the player. */
    public void installUpdate(String url, long size, String checksum) {
        new Thread(() -> {
            PackageInstaller installer = getPackageManager().getPackageInstaller();
            int id = -1;
            int problem = UPDATE_NOT_INSTALLED;
            try {
                for (PackageInstaller.SessionInfo left : installer.getMySessions()) {
                    installer.abandonSession(left.getSessionId()); // from an earlier try
                }
                PackageInstaller.SessionParams params = new PackageInstaller.SessionParams(
                        PackageInstaller.SessionParams.MODE_FULL_INSTALL);
                params.setAppPackageName(getPackageName());
                params.setSize(size);
                id = installer.createSession(params);
                try (PackageInstaller.Session session = installer.openSession(id)) {
                    problem = UPDATE_NOT_DOWNLOADED;
                    MessageDigest digest = MessageDigest.getInstance("SHA-256");
                    try (InputStream in = open(url);
                            OutputStream out = session.openWrite("game", 0, size)) {
                        if (copy(in, out, digest, size) != size) {
                            throw new IOException("The download has another size.");
                        }
                        session.fsync(out);
                    }
                    problem = UPDATE_DAMAGED;
                    StringBuilder sum = new StringBuilder();
                    for (byte b : digest.digest()) {
                        sum.append(String.format("%02x", b));
                    }
                    if (!checksum.contentEquals(sum)) {
                        throw new IOException("The download has another checksum.");
                    }
                    problem = UPDATE_NOT_INSTALLED;
                    // Android adds its answer to this message, so it has to be changeable.
                    int flags = PendingIntent.FLAG_UPDATE_CURRENT
                            | (Build.VERSION.SDK_INT >= 31 ? PendingIntent.FLAG_MUTABLE : 0);
                    Intent news = new Intent(this, UpdateNews.class);
                    session.commit(PendingIntent.getBroadcast(this, 0, news, flags).getIntentSender());
                }
            } catch (IOException | GeneralSecurityException | RuntimeException e) {
                Log.w("Keel", "The update failed", e);
                if (id != -1) {
                    try {
                        installer.abandonSession(id);
                    } catch (RuntimeException gone) {
                        // It has ended already.
                    }
                }
                updateStatus(problem);
            }
        }).start();
    }

    private static InputStream open(String url) throws IOException {
        HttpURLConnection connection = (HttpURLConnection) new URL(url).openConnection();
        connection.setConnectTimeout(15000);
        connection.setReadTimeout(30000);
        connection.setRequestProperty("User-Agent", "mobe-keel");
        return connection.getInputStream(); // this fails if the answer isn't OK
    }

    /** Copy everything, but not much more than `most` bytes. */
    private static long copy(InputStream in, OutputStream out, MessageDigest digest, long most)
            throws IOException {
        byte[] part = new byte[65536];
        long done = 0;
        for (int n; done <= most && (n = in.read(part)) > 0; ) {
            out.write(part, 0, n);
            if (digest != null) {
                digest.update(part, 0, n);
            }
            done += n;
        }
        return done;
    }

    /**
     * What Android says about installing an update. Only Android can send it: the manifest
     * doesn't let other apps.
     */
    public static class UpdateNews extends BroadcastReceiver {
        @Override
        public void onReceive(Context context, Intent news) {
            MainActivity activity = current;
            if (activity == null) {
                return; // the game was closed in the meantime
            }
            int status = news.getIntExtra(
                    PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE);
            if (status == PackageInstaller.STATUS_PENDING_USER_ACTION) {
                activity.question = news.getParcelableExtra(Intent.EXTRA_INTENT);
                updateStatus(UPDATE_ASKING);
                activity.askToInstall();
            } else if (status == PackageInstaller.STATUS_FAILURE_ABORTED) {
                updateStatus(UPDATE_CANCELLED);
            } else if (status != PackageInstaller.STATUS_SUCCESS) {
                Log.w("Keel", "Not installed: "
                        + news.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE));
                updateStatus(UPDATE_NOT_INSTALLED);
            }
        }
    }

    /** Show Android's question. That only works while the game is in front. */
    private void askToInstall() {
        if (inFront && question != null) {
            Intent ask = question;
            question = null;
            startActivity(ask);
        }
    }

    /** Where the game is drawn, and where touches arrive. */
    static class GameSurface extends SurfaceView implements SurfaceHolder.Callback {
        private static final int MOVED = 0, ENDED = 1, STARTED = 2, CANCELLED = 3;

        private final Activity activity;

        /** Whether fewer pixels are drawn than the screen has, and how many of them. */
        boolean coarse;
        private float part = 1;

        GameSurface(Context context) {
            super(context);
            activity = (Activity) context;
            getHolder().addCallback(this);
            setFocusable(true);
            setFocusableInTouchMode(true);
            measurePixels();
        }

        /** Work out how many pixels to draw, and tell the game how large they are. */
        void measurePixels() {
            int shorter = Math.min(getWidth(), getHeight());
            float wanted = coarse && shorter > COARSE ? (float) COARSE / shorter : 1;
            if (wanted < 1) {
                getHolder().setFixedSize(
                        Math.round(getWidth() * wanted), Math.round(getHeight() * wanted));
            } else if (part < 1) {
                getHolder().setSizeFromLayout();
            }
            part = wanted;
            setDensity(getResources().getDisplayMetrics().density * part);
        }

        @Override
        protected void onSizeChanged(int width, int height, int oldWidth, int oldHeight) {
            super.onSizeChanged(width, height, oldWidth, oldHeight);
            // Not while the layout is being worked out.
            post(this::measurePixels);
        }

        @Override
        public void surfaceCreated(SurfaceHolder holder) {
            Surface surface = holder.getSurface();
            if (Build.VERSION.SDK_INT >= 30) {
                // 60 pictures a second are plenty, and spare the battery.
                surface.setFrameRate(60f, Surface.FRAME_RATE_COMPATIBILITY_DEFAULT);
            }
            QuadNative.surfaceOnSurfaceCreated(surface);
        }

        @Override
        public void surfaceChanged(SurfaceHolder holder, int format, int width, int height) {
            QuadNative.surfaceOnSurfaceChanged(holder.getSurface(), width, height);
        }

        @Override
        public void surfaceDestroyed(SurfaceHolder holder) {
            QuadNative.surfaceOnSurfaceDestroyed(holder.getSurface());
        }

        @Override
        public boolean onTouchEvent(MotionEvent event) {
            switch (event.getActionMasked()) {
                case MotionEvent.ACTION_DOWN:
                case MotionEvent.ACTION_POINTER_DOWN:
                    send(event, event.getActionIndex(), STARTED);
                    break;
                case MotionEvent.ACTION_UP:
                case MotionEvent.ACTION_POINTER_UP:
                    send(event, event.getActionIndex(), ENDED);
                    break;
                case MotionEvent.ACTION_MOVE:
                    for (int i = 0; i < event.getPointerCount(); i++) {
                        send(event, i, MOVED);
                    }
                    break;
                case MotionEvent.ACTION_CANCEL:
                    for (int i = 0; i < event.getPointerCount(); i++) {
                        send(event, i, CANCELLED);
                    }
                    break;
                default:
                    break;
            }
            return true;
        }

        private void send(MotionEvent event, int index, int phase) {
            QuadNative.surfaceOnTouch(event.getPointerId(index), phase,
                    event.getX(index) * part, event.getY(index) * part);
        }

        /** The keys of a keyboard that the game may use. The rest is Android's. */
        private static boolean forGame(int key, KeyEvent event) {
            switch (key) {
                case KeyEvent.KEYCODE_DPAD_LEFT:
                case KeyEvent.KEYCODE_DPAD_RIGHT:
                case KeyEvent.KEYCODE_DPAD_UP:
                case KeyEvent.KEYCODE_DPAD_DOWN:
                case KeyEvent.KEYCODE_ENTER:
                case KeyEvent.KEYCODE_SPACE:
                case KeyEvent.KEYCODE_ESCAPE:
                    return true;
                default:
                    return event.isPrintingKey();
            }
        }

        @Override
        public boolean onKeyDown(int key, KeyEvent event) {
            if (forGame(key, event)) {
                if (event.getRepeatCount() == 0) {
                    QuadNative.surfaceOnKeyDown(key);
                }
                return true;
            }
            return key == KeyEvent.KEYCODE_BACK || super.onKeyDown(key, event);
        }

        @Override
        public boolean onKeyUp(int key, KeyEvent event) {
            if (forGame(key, event)) {
                QuadNative.surfaceOnKeyUp(key);
                return true;
            }
            if (key != KeyEvent.KEYCODE_BACK) {
                return super.onKeyUp(key, event);
            }
            if (canGoBack()) {
                QuadNative.surfaceOnKeyDown(key);
                QuadNative.surfaceOnKeyUp(key);
            } else {
                activity.moveTaskToBack(true);
            }
            return true;
        }
    }
}
