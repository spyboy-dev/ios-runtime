package dev.spyboy.iosruntime;

import android.content.Intent;
import android.content.SharedPreferences;
import android.content.pm.PackageInfo;
import android.graphics.Bitmap;
import android.graphics.Color;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Handler;
import android.os.Looper;
import android.os.ParcelFileDescriptor;
import android.view.Gravity;
import android.view.MotionEvent;
import android.view.View;
import android.view.ViewGroup;
import android.view.WindowManager;
import android.widget.FrameLayout;
import android.widget.ImageView;
import android.widget.LinearLayout;
import android.widget.ProgressBar;
import android.widget.TextView;

import androidx.activity.OnBackPressedCallback;
import androidx.appcompat.app.AlertDialog;
import androidx.appcompat.app.AppCompatActivity;
import androidx.core.graphics.Insets;
import androidx.core.view.ViewCompat;
import androidx.core.view.WindowCompat;
import androidx.core.view.WindowInsetsCompat;
import androidx.core.view.WindowInsetsControllerCompat;

import java.io.ByteArrayOutputStream;
import java.io.File;
import java.io.FileInputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.file.Files;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/**
 * Launcher UI in the silike home-screen shape, rebuilt in our
 * own code. Three screens in one activity:
 *
 * Preparation: staged startup ("Checking guest system",
 * "Preparing runtime", "Installing apps") with a progress bar
 * and a Retry button on failure. The stages map to the real
 * startup steps; no download is faked.
 *
 * Home: wallpaper, status row, paged icon grid, page dots and
 * a glass dock with the Install icon (see HomeView). Tapping
 * an icon launches the app; long press edits (remove, drag,
 * dock). Installing an IPA shows a blank tile with a progress
 * pie, then an "App installed." notice.
 *
 * Runner: the loaded app's window centered on black with a
 * "Leave app" pill. Touches are hit-tested against the
 * runtime window's view tree; only a real button press
 * updates the tap chip. Back also leaves the app.
 *
 * All bridge calls run on one worker thread. With no app
 * loaded the runner is never shown and no window exists.
 */
public class MainActivity extends AppCompatActivity {
    private static final int PICK_IPA = 1;
    /** The runtime window is 200x200 points; render at 3x. */
    private static final int FRAME_SIZE = 600;
    private static final float WINDOW_POINTS = 200f;
    /** Guest render canvas: a 390x844 phone window at 3x.
     * At 2x the canvas upscales to panel width and shape
     * edges (the fixture star) stair-step; 3x downscales
     * slightly on a 1080-wide panel, which smooths them. */
    private static final int GUEST_CANVAS_W = 1170;
    private static final int GUEST_CANVAS_H = 2532;
    /** True while the runner shows a guest app's own window. */
    private boolean guestFrameMode;
    /** Guest content bounds in canvas pixels, or null. */
    private int[] guestBounds;

    // Immersive guest mode: both Android bars hidden with
    // transient-by-swipe behavior, side-edge gesture
    // exclusions held while the guest window shows. The
    // rehide is delayed and rechecked so a transient peek or
    // a keyboard opening in the meantime is never fought.
    private static final long REHIDE_DELAY_MS = 700;
    private final Handler rehideHandler = new Handler(Looper.getMainLooper());
    private final Runnable rehideRunnable = this::rehideBarsIfStillDue;
    private boolean rehidePending;
    // Keep-screen-on: the guest's idleTimerDisabled request,
    // polled from the bridge on the worker thread and applied
    // as FLAG_KEEP_SCREEN_ON only while the runner shows the
    // guest and the activity is resumed. Pause, leaving the
    // runner, and destroy clear the flag regardless of the
    // request; resume re-applies a still-standing request.
    private volatile boolean keepScreenOnRequested;
    private boolean keepScreenOnApplied;
    private boolean activityResumed;
    private boolean lastBarsVisible;
    private boolean lastImeVisible;
    private boolean windowFocused;
    // Last applied exclusion key; a refresh with the same
    // (width, height, density, showing) is a no-op.
    private int exclWidth = -1;
    private int exclHeight = -1;
    private float exclDensity = -1f;
    private boolean exclShowing;
    private static final String PREFS = "home-order";

    // The worker runs every guest load, tick, and touch on
    // this one thread. Guest dispatch nesting is deep, and
    // under ARM translation each guest call costs several
    // host frames, so the default ~1 MB thread stack
    // overflows during SwiftUI session load on emulator
    // (SIGSEGV pc=0 on the load thread, v0.158.0 tester).
    // 16 MB of stack keeps load/tick nesting inside bounds.
    private final ExecutorService worker = Executors.newSingleThreadExecutor(
            runnable -> new Thread(null, runnable, "ios-runtime-worker", 16L * 1024 * 1024));
    private final RuntimeBridge bridge = new RuntimeBridge();
    private final AudioOutput audio = new AudioOutput(bridge, this);
    private HapticPlayer haptics;

    private AppLibrary library;
    private FrameLayout rootView;
    private HomeView homeView;
    private android.graphics.Rect lastIconBounds;
    private Bitmap lastIconBitmap;
    private View preparationScreen;
    private View runnerScreen;
    private View preparationBottom;
    private TextView stageText;
    private TextView stageDetail;
    private ProgressBar stageBar;
    private TextView retryButton;
    private View diagnosticsCard;
    private TextView diagnosticsTitle;
    private TextView diagnosticsText;
    private TextView safeModeButton;
    private TextView continueButton;
    private TextView shareLogButton;
    /** Previous launch outcome from the startup trail. */
    private StartupTrail.PreviousLaunch previousLaunch;
    /** True when safe mode engaged automatically this launch. */
    private boolean autoSafeMode;
    private ImageView frameView;
    private TextView runnerTitle;
    private TextView tapChip;
    private TextView placeholderCaption;
    private View homeIndicator;

    private volatile boolean ipaLoaded;
    private volatile boolean runnerVisible;
    /** True once prepare() reached the home screen. */
    private volatile boolean prepared;
    /** Bundle id from a home-screen shortcut tapped before prepare finished. */
    private volatile String pendingShortcutBundleId;
    private volatile String runtimeStatus = "Runtime starting";
    /** Entry behind the current runner, for placeholder retry. */
    private volatile AppLibrary.Entry currentEntry;
    /**
     * Launch generation: bumped per tile tap and when the
     * user leaves the runner, so a load that returns late
     * (guest launch can block the single worker for a long
     * time, v0.221.0 SwiftUI) never resurrects a runner the
     * user already left.
     */
    private volatile int launchGeneration;
    /** True while a tile-tap load has not returned yet. */
    private volatile boolean launchPending;
    /** Exact native launch diagnostics for the last load. */
    private volatile String lastLaunchDiagnostics = "";
    private volatile String lastLaunchName = "";
    private volatile GpuCheck.Result gpuResult = GpuCheck.parse(null);

    // Frame loop state. The worker renders into
    // pendingFrame when the runtime pacer fires; the
    // Choreographer callback swaps it into frameView at
    // vsync, so the bitmap swap composites in the same
    // refresh instead of queueing behind UI work.
    private volatile Bitmap pendingFrame;
    // Orders staged vs direct frames by render generation
    // so a frame staged before a direct render (touch
    // down, frame-loop poll) cannot swap over the direct
    // frame (touch up) at vsync and revert the screen to
    // the pre-tap state. See FrameGate.
    private final FrameGate frameGate = new FrameGate();
    private final Object frameLock = new Object();
    private final java.util.concurrent.atomic.AtomicBoolean presentQueued =
            new java.util.concurrent.atomic.AtomicBoolean(false);
    // Touch tasks queued/running on the worker. The vsync
    // present poll must not queue a render ahead of a
    // queued touch-up: on a slow translator one guest
    // render can take longer than the tap itself, and the
    // screenshot then shows the pre-tap frame with the
    // touch still starved behind presents.
    private final java.util.concurrent.atomic.AtomicInteger touchPending =
            new java.util.concurrent.atomic.AtomicInteger(0);

    /** Permanent touch/frame diagnostics: logcat + trail. */
    private volatile long lastTouchDiagMs;

    private void tapDiag(String line) {
        android.util.Log.i("IosRuntimeTap", "TAPDIAG " + line);
        StartupTrail.note("TAPDIAG " + line);
    }
    private boolean frameLoopRunning;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        haptics = new HapticPlayer(this, bridge);
        haptics.start();
        haptics.setAudioDelaySource(audio::presentationDelayMillis);
        previousLaunch = StartupTrail.begin(this, bridge);
        try {
            bridge.nativeTrailInit(StartupTrail.file(this).getAbsolutePath());
        } catch (UnsatisfiedLinkError | RuntimeException ignored) {
            // The trail file still records stages; only the
            // native signal line is unavailable.
        }
        StartupTrail.mark(StartupTrail.STAGE_LIBRARY_LOADED);
        // A previous launch that died before "home shown"
        // engages safe mode automatically: this launch skips
        // the Vulkan query and the proof launch and reaches
        // the home screen without user action. The card
        // offers "Retry normal launch" to clear it.
        autoSafeMode = StartupTrail.autoEngageSafeMode(this, previousLaunch);
        library = new AppLibrary(this);

        FrameLayout root = new FrameLayout(this);
        rootView = root;
        root.setBackgroundColor(Color.BLACK);
        preparationScreen = buildPreparationScreen();
        homeView = new HomeView(this, homeListener);
        homeView.setVisibility(View.GONE);
        runnerScreen = buildRunnerScreen();
        runnerScreen.setVisibility(View.GONE);
        root.addView(homeView);
        root.addView(runnerScreen);
        root.addView(preparationScreen);

        // The guest window draws edge to edge around the
        // camera cutout, the way the guest status bar expects.
        WindowManager.LayoutParams windowAttrs = getWindow().getAttributes();
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            windowAttrs.layoutInDisplayCutoutMode =
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS;
        } else if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            windowAttrs.layoutInDisplayCutoutMode =
                    WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
        }
        getWindow().setAttributes(windowAttrs);

        WindowCompat.setDecorFitsSystemWindows(getWindow(), false);
        ViewCompat.setOnApplyWindowInsetsListener(root, (view, insets) -> {
            Insets cutout = insets.getInsets(
                    WindowInsetsCompat.Type.displayCutout());
            Insets ime = insets.getInsets(WindowInsetsCompat.Type.ime());
            // Home and guest draw their own status row and home
            // indicator edge to edge; system-bar insets must not
            // pad content into a black band under a duplicate bar.
            view.setPadding(cutout.left, 0, cutout.right, ime.bottom);
            lastBarsVisible = insets.isVisible(WindowInsetsCompat.Type.statusBars())
                    || insets.isVisible(WindowInsetsCompat.Type.navigationBars());
            lastImeVisible = insets.isVisible(WindowInsetsCompat.Type.ime());
            updateRehide();
            return insets;
        });
        runnerScreen.addOnLayoutChangeListener(
                (v, left, top, right, bottom, oLeft, oTop, oRight, oBottom) ->
                        refreshGestureExclusions());
        setContentView(root);
        setRunnerBars(false);

        getOnBackPressedDispatcher().addCallback(this, new OnBackPressedCallback(true) {
            @Override
            public void handleOnBackPressed() {
                if (runnerVisible) {
                    leaveApp();
                } else if (homeView.isEditing()) {
                    homeView.setEditing(false);
                } else {
                    setEnabled(false);
                    getOnBackPressedDispatcher().onBackPressed();
                }
            }
        });

        GpuCheck.Result cachedGpu = GpuCheck.cached(this);
        if (cachedGpu != null) {
            gpuResult = cachedGpu;
            homeView.setGpuResult(cachedGpu);
        }
        worker.execute(() -> {
            StartupTrail.mark(StartupTrail.STAGE_GPU_START);
            GpuCheck.Result result = GpuCheck.run(this, false);
            StartupTrail.mark(StartupTrail.STAGE_GPU_DONE);
            gpuResult = result;
            runOnUiThread(() -> homeView.setGpuResult(result));
        });
        worker.execute(this::prepare);
        handleIntent(getIntent());
    }

    @Override
    protected void onNewIntent(Intent intent) {
        super.onNewIntent(intent);
        handleIntent(intent);
    }

    /**
     * An IPA opened from another app (Files, a share sheet)
     * installs here; a home-screen shortcut launches its app.
     */
    private void handleIntent(Intent intent) {
        if (intent == null) {
            return;
        }
        if (AppShortcuts.ACTION_LAUNCH_APP.equals(intent.getAction())) {
            String bundleId = intent.getStringExtra(AppShortcuts.EXTRA_BUNDLE_ID);
            if (bundleId != null && !bundleId.isEmpty()) {
                worker.execute(() -> launchShortcut(bundleId));
            }
            return;
        }
        Uri uri = null;
        if (Intent.ACTION_VIEW.equals(intent.getAction())) {
            uri = intent.getData();
        } else if (Intent.ACTION_SEND.equals(intent.getAction())) {
            uri = intent.getParcelableExtra(Intent.EXTRA_STREAM, Uri.class);
        }
        if (uri != null) {
            Uri picked = uri;
            worker.execute(() -> importIpa(picked));
        }
    }

    /**
     * Home-screen shortcut tap, worker thread. A cold start
     * queues this behind prepare() on the single worker; if
     * prepare failed, the launch waits for the retry instead
     * of loading into an unprepared runtime.
     */
    private void launchShortcut(String bundleId) {
        if (!prepared) {
            pendingShortcutBundleId = bundleId;
            return;
        }
        AppLibrary.Entry entry = library.find(bundleId);
        if (entry == null) {
            AppShortcuts.remove(this, bundleId);
            runOnUiThread(() -> homeView.showNotice("App removed."));
            return;
        }
        AppShortcuts.reportUsed(this, bundleId);
        runOnUiThread(() -> {
            if (runnerVisible) {
                showHome();
            }
            if (entry.usesMetal() && !gpuResult.gpuUsable()) {
                homeView.showNotice("Metal app: CPU rendering on this GPU");
            }
        });
        launchEntry(entry);
    }

    // ------------------------------------------------------------ Preparation

    private View buildPreparationScreen() {
        // Preparation: near-black with a soft center light, the
        // app mark breathing gently, stage text and meter near
        // the bottom. Calm, and honest about what is running.
        FrameLayout screen = new FrameLayout(this);
        screen.setBackground(new android.graphics.drawable.Drawable() {
            @Override
            public void draw(android.graphics.Canvas canvas) {
                android.graphics.Paint paint = new android.graphics.Paint();
                int w = getBounds().width();
                int h = getBounds().height();
                paint.setShader(new android.graphics.RadialGradient(
                        w / 2f, h * 0.42f, Math.max(w, h) * 0.85f,
                        0xFF10141F, 0xFF050607,
                        android.graphics.Shader.TileMode.CLAMP));
                canvas.drawRect(getBounds(), paint);
            }

            @Override
            public void setAlpha(int alpha) {
            }

            @Override
            public void setColorFilter(android.graphics.ColorFilter colorFilter) {
            }

            @Override
            public int getOpacity() {
                return android.graphics.PixelFormat.OPAQUE;
            }
        });

        LinearLayout center = new LinearLayout(this);
        center.setOrientation(LinearLayout.VERTICAL);
        center.setGravity(Gravity.CENTER);
        ImageView mark = new ImageView(this);
        mark.setImageBitmap(IconFactory.appIcon(dp(84) * 2));
        center.addView(mark, new LinearLayout.LayoutParams(dp(84), dp(84)));
        if (!Design.reducedMotion(this)) {
            android.animation.ObjectAnimator breathe =
                    android.animation.ObjectAnimator.ofFloat(mark, "scaleX", 1f, 1.035f);
            breathe.setDuration(2400);
            breathe.setRepeatMode(android.animation.ValueAnimator.REVERSE);
            breathe.setRepeatCount(android.animation.ValueAnimator.INFINITE);
            breathe.setInterpolator(new android.view.animation.AccelerateDecelerateInterpolator());
            breathe.start();
            android.animation.ObjectAnimator breatheY =
                    android.animation.ObjectAnimator.ofFloat(mark, "scaleY", 1f, 1.035f);
            breatheY.setDuration(2400);
            breatheY.setRepeatMode(android.animation.ValueAnimator.REVERSE);
            breatheY.setRepeatCount(android.animation.ValueAnimator.INFINITE);
            breatheY.setInterpolator(new android.view.animation.AccelerateDecelerateInterpolator());
            breatheY.start();
        }
        TextView title = new TextView(this);
        title.setText("iOS Runtime");
        Design.text(title, 22, Design.TEXT_ON_DARK, true);
        title.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams titleParams = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        titleParams.topMargin = dp(20);
        center.addView(title, titleParams);
        TextView subtitle = new TextView(this);
        subtitle.setText("by Spyboy · " + appVersion());
        Design.text(subtitle, 13, Design.TEXT_ON_DARK_SECONDARY, false);
        subtitle.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams subtitleParams = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        subtitleParams.topMargin = dp(4);
        center.addView(subtitle, subtitleParams);
        FrameLayout.LayoutParams centerParams = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        centerParams.gravity = Gravity.CENTER;
        centerParams.bottomMargin = dp(48);
        screen.addView(center, centerParams);

        LinearLayout bottom = new LinearLayout(this);
        bottom.setOrientation(LinearLayout.VERTICAL);
        bottom.setGravity(Gravity.CENTER_HORIZONTAL);
        stageText = new TextView(this);
        Design.text(stageText, 15, Design.TEXT_ON_DARK, true);
        stageText.setGravity(Gravity.CENTER);
        bottom.addView(stageText);

        stageBar = new ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal);
        stageBar.setIndeterminate(true);
        android.graphics.drawable.GradientDrawable track =
                new android.graphics.drawable.GradientDrawable();
        track.setColor(0x29FFFFFF);
        track.setCornerRadius(dp(2));
        android.graphics.drawable.GradientDrawable fill =
                new android.graphics.drawable.GradientDrawable();
        fill.setColor(0xEBF2F2F7);
        fill.setCornerRadius(dp(2));
        android.graphics.drawable.LayerDrawable layers = new android.graphics.drawable.LayerDrawable(
                new android.graphics.drawable.Drawable[]{
                        track,
                        new android.graphics.drawable.ClipDrawable(
                                fill, Gravity.LEFT,
                                android.graphics.drawable.ClipDrawable.HORIZONTAL)});
        layers.setId(0, android.R.id.background);
        layers.setId(1, android.R.id.progress);
        stageBar.setProgressDrawable(layers);
        LinearLayout.LayoutParams barParams = new LinearLayout.LayoutParams(dp(176), dp(4));
        barParams.topMargin = dp(12);
        bottom.addView(stageBar, barParams);

        stageDetail = new TextView(this);
        Design.text(stageDetail, 12, Design.TEXT_ON_DARK_SECONDARY, false);
        stageDetail.setGravity(Gravity.CENTER);
        Design.tabular(stageDetail);
        LinearLayout.LayoutParams detailParams = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        detailParams.topMargin = dp(8);
        bottom.addView(stageDetail, detailParams);

        retryButton = new TextView(this);
        retryButton.setText("Retry");
        Design.text(retryButton, 16, Color.WHITE, true);
        retryButton.setGravity(Gravity.CENTER);
        retryButton.setPadding(dp(32), dp(12), dp(32), dp(12));
        retryButton.setMinHeight(dp(48));
        android.graphics.drawable.GradientDrawable retryBg =
                new android.graphics.drawable.GradientDrawable();
        retryBg.setColor(Design.ACCENT);
        retryBg.setCornerRadius(dp(Design.RADIUS_PILL));
        retryButton.setBackground(retryBg);
        if (!Design.reducedMotion(this)) {
            Design.addPressFeedback(retryButton, Design.PRESS_SCALE_SOFT);
        }
        retryButton.setVisibility(View.GONE);
        retryButton.setOnClickListener(v -> worker.execute(this::prepare));
        LinearLayout.LayoutParams retryParams = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        retryParams.topMargin = dp(16);
        bottom.addView(retryButton, retryParams);

        diagnosticsCard = buildDiagnosticsCard();
        diagnosticsCard.setVisibility(View.GONE);
        LinearLayout.LayoutParams cardParams = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        cardParams.topMargin = dp(20);
        cardParams.leftMargin = dp(24);
        cardParams.rightMargin = dp(24);
        bottom.addView(diagnosticsCard, cardParams);

        FrameLayout.LayoutParams bottomParams = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        bottomParams.gravity = Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL;
        bottomParams.bottomMargin = dp(56);
        screen.addView(bottom, bottomParams);
        preparationBottom = bottom;
        // Cached case: bars only, no text. The stage block
        // appears only when preparation actually takes time.
        bottom.setVisibility(View.INVISIBLE);
        return screen;
    }

    private void setStage(String stage, String detail) {
        runOnUiThread(() -> {
            stageText.setText(stage);
            stageDetail.setText(detail == null ? "" : detail);
            retryButton.setVisibility(View.GONE);
        });
    }

    /**
     * The card shown when the previous launch crashed (or
     * safe mode is on): names the stage the last launch
     * reached and offers safe mode, which skips the GPU
     * check and the guest proof launch.
     */
    private View buildDiagnosticsCard() {
        LinearLayout card = new LinearLayout(this);
        card.setOrientation(LinearLayout.VERTICAL);
        card.setGravity(Gravity.CENTER_HORIZONTAL);
        card.setPadding(dp(20), dp(16), dp(20), dp(16));
        android.graphics.drawable.GradientDrawable cardBg =
                new android.graphics.drawable.GradientDrawable();
        cardBg.setColor(0x1FFFFFFF);
        cardBg.setCornerRadius(dp(Design.RADIUS_ALERT));
        card.setBackground(cardBg);

        diagnosticsTitle = new TextView(this);
        diagnosticsTitle.setText("Previous launch did not finish");
        Design.text(diagnosticsTitle, 15, Design.TEXT_ON_DARK, true);
        diagnosticsTitle.setGravity(Gravity.CENTER);
        card.addView(diagnosticsTitle);

        diagnosticsText = new TextView(this);
        Design.text(diagnosticsText, 12, Design.TEXT_ON_DARK_SECONDARY, false);
        diagnosticsText.setGravity(Gravity.CENTER);
        LinearLayout.LayoutParams textParams = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        textParams.topMargin = dp(8);
        card.addView(diagnosticsText, textParams);

        safeModeButton = diagnosticsButton(true);
        LinearLayout.LayoutParams safeParams = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        safeParams.topMargin = dp(14);
        card.addView(safeModeButton, safeParams);

        continueButton = diagnosticsButton(false);
        LinearLayout.LayoutParams continueParams = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        continueParams.topMargin = dp(8);
        card.addView(continueButton, continueParams);

        shareLogButton = diagnosticsButton(false);
        shareLogButton.setText("Share crash log");
        LinearLayout.LayoutParams shareParams = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        shareParams.topMargin = dp(8);
        card.addView(shareLogButton, shareParams);
        return card;
    }

    private TextView diagnosticsButton(boolean primary) {
        TextView button = new TextView(this);
        Design.text(button, 15, Color.WHITE, true);
        button.setGravity(Gravity.CENTER);
        button.setPadding(dp(28), dp(11), dp(28), dp(11));
        button.setMinHeight(dp(48));
        android.graphics.drawable.GradientDrawable bg =
                new android.graphics.drawable.GradientDrawable();
        bg.setColor(primary ? Design.ACCENT : 0x33FFFFFF);
        bg.setCornerRadius(dp(Design.RADIUS_PILL));
        button.setBackground(bg);
        if (!Design.reducedMotion(this)) {
            Design.addPressFeedback(button, Design.PRESS_SCALE_SOFT);
        }
        return button;
    }

    /**
     * Shows the diagnostics card. Safe mode has already
     * engaged automatically when the previous launch
     * crashed, so startup proceeds without waiting; the
     * card explains what happened and offers a normal-launch
     * retry. UI thread.
     */
    private void showDiagnostics() {
        diagnosticsTitle.setText(previousLaunch != null && previousLaunch.crashed
                ? "Previous launch did not finish"
                : "Safe mode is on");
        StringBuilder text = new StringBuilder();
        if (previousLaunch != null && previousLaunch.crashed) {
            text.append(previousLaunch.describe()).append("\n");
        }
        String crashSummary = CrashRecords.latestSummary(this, bridge);
        if (crashSummary != null) {
            text.append(crashSummary).append("\n");
        }
        text.append("Safe mode is on: the GPU check and the guest proof are skipped.");
        try {
            String audioPlayed = bridge.nativeAudioPlayedSummary();
            if (audioPlayed != null && !audioPlayed.isEmpty()) {
                text.append("\n").append(audioPlayed);
            }
        } catch (UnsatisfiedLinkError ignored) {
            // Native summary unavailable; the card still shows.
        }
        diagnosticsText.setText(text.toString());
        safeModeButton.setText("Retry normal launch");
        safeModeButton.setOnClickListener(v -> {
            StartupTrail.setSafeMode(this, false);
            autoSafeMode = false;
            diagnosticsCard.setVisibility(View.GONE);
            // Re-run preparation normally (GPU query + proof).
            // The single-thread worker serializes this behind
            // any preparation already in flight.
            worker.execute(() -> {
                StartupTrail.mark(StartupTrail.STAGE_GPU_START);
                GpuCheck.Result result = GpuCheck.run(this, true);
                StartupTrail.mark(StartupTrail.STAGE_GPU_DONE);
                gpuResult = result;
                runOnUiThread(() -> homeView.setGpuResult(result));
            });
            worker.execute(this::prepare);
        });
        continueButton.setText("Continue in safe mode");
        continueButton.setOnClickListener(v -> diagnosticsCard.setVisibility(View.GONE));
        shareLogButton.setVisibility(
                CrashRecords.hasEvidence(this) ? View.VISIBLE : View.GONE);
        shareLogButton.setOnClickListener(v -> {
            Intent share = new Intent(Intent.ACTION_SEND);
            share.setType("text/plain");
            share.putExtra(Intent.EXTRA_SUBJECT, "iOS Runtime crash log");
            share.putExtra(Intent.EXTRA_TEXT, CrashRecords.exportText(this, bridge));
            startActivity(Intent.createChooser(share, "Share crash log"));
        });
        preparationBottom.setVisibility(View.VISIBLE);
        preparationBottom.setAlpha(1f);
        diagnosticsCard.setVisibility(View.VISIBLE);
    }

    private void prepare() {
        if (previousLaunch != null && (previousLaunch.crashed || StartupTrail.safeMode(this))) {
            // Safe mode engaged automatically (previous crash)
            // or was already on: show what happened, but keep
            // startup moving — no user action needed to reach
            // the home screen.
            runOnUiThread(this::showDiagnostics);
        }
        runOnUiThread(() -> {
            preparationScreen.setVisibility(View.VISIBLE);
            homeView.setVisibility(View.GONE);
            stageBar.setIndeterminate(true);
            preparationBottom.setVisibility(View.INVISIBLE);
            preparationBottom.postDelayed(() -> {
                if (preparationScreen.getVisibility() == View.VISIBLE) {
                    preparationBottom.setAlpha(0f);
                    preparationBottom.setVisibility(View.VISIBLE);
                    preparationBottom.animate().alpha(1f)
                            .setDuration(250).setInterpolator(Design.EASE_OUT).start();
                }
            }, 700);
        });

        // Stage 1: install the guest system image packaged in
        // the APK, then point the runtime at it so guest
        // dylibs execute on device. A failure stops here with
        // the reason shown; there is no silent host-only mode.
        setStage("Installing guest system", "");
        GuestSystemImage.AssetSource assets = new GuestSystemImage.AssetSource() {
            @Override
            public String[] list(String path) throws IOException {
                return getAssets().list(path);
            }

            @Override
            public InputStream open(String path) throws IOException {
                return getAssets().open(path);
            }
        };
        GuestSystemImage.Result image = GuestSystemImage.install(
                getFilesDir(),
                assets,
                (done, total) -> setStage("Installing guest system",
                        done + " of " + total + " files"));
        if (!image.ok) {
            runtimeStatus = image.error;
            runOnUiThread(() -> {
                stageText.setText("Guest system failed");
                stageDetail.setText(image.error);
                stageBar.setIndeterminate(false);
                stageBar.setProgress(0);
                retryButton.setVisibility(View.VISIBLE);
            });
            return;
        }
        bridge.nativeSetGuestSystemDir(
                GuestSystemImage.installedDir(getFilesDir()).getAbsolutePath());
        setStage("Guest system ready",
                String.format("%,d bytes on device", image.bytes));

        // Stage 1b: overlay the packaged guest components
        // (SwiftUI, swift-foundation, Swift runtime, ICU)
        // onto the installed system root, so the runtime
        // resolves them from the same directory. Builds
        // without a staged components image report absent
        // and skip. A failed overlay leaves the system
        // image usable, so it warns here and continues.
        setStage("Installing guest components", "");
        GuestComponentsImage.Result components = GuestComponentsImage.install(
                GuestSystemImage.installedDir(getFilesDir()),
                assets,
                (done, total) -> setStage("Installing guest components",
                        done + " of " + total + " files"));
        if (!components.ok) {
            setStage("Guest components skipped", components.error);
        } else if (components.extracted) {
            setStage("Guest components ready",
                    String.format("%,d bytes on device", components.bytes));
        }

        // Stage 2: the runtime itself.
        setStage("Preparing runtime", "");
        int init = bridge.nativeInit();
        if (init != 0) {
            runtimeStatus = "Runtime failed to start, code: " + init;
            runOnUiThread(() -> {
                stageText.setText("Runtime failed to start");
                stageDetail.setText("The runtime returned code " + init + ".");
                stageBar.setIndeterminate(false);
                stageBar.setProgress(0);
                retryButton.setVisibility(View.VISIBLE);
            });
            return;
        }
        StartupTrail.mark(StartupTrail.STAGE_INIT_DONE);
        if (StartupTrail.safeMode(this)) {
            runtimeStatus = "Safe mode: guest proof skipped.";
        } else {
            int proof = bridge.nativeLaunch();
            runtimeStatus = proof == 42
                    ? "Runtime ready. Guest proof program returned 42."
                    : "Runtime started. Guest proof returned: " + proof;
        }
        StartupTrail.mark(StartupTrail.STAGE_PROOF_DONE);

        // Stage 3: the app library, including the legacy migration.
        setStage("Installing apps", "");
        boolean migrated = migrateLegacyIpa();
        List<AppLibrary.Entry> entries = library.list();
        runOnUiThread(() -> {
            stageBar.setIndeterminate(false);
            stageBar.setMax(Math.max(1, entries.size()));
            stageBar.setProgress(entries.size());
        });
        refreshHome();
        StartupTrail.mark(StartupTrail.STAGE_PREPARE_DONE);
        prepared = true;
        runOnUiThread(() -> {
            preparationScreen.setVisibility(View.GONE);
            homeView.setVisibility(View.VISIBLE);
            StartupTrail.markHomeShown();
            if (migrated) {
                homeView.showNotice("App installed.");
            }
        });
        String pending = pendingShortcutBundleId;
        if (pending != null) {
            pendingShortcutBundleId = null;
            launchShortcut(pending);
        }
    }

    private long directoryBytes(File dir) {
        long total = 0;
        File[] files = dir.listFiles();
        if (files == null) {
            return 0;
        }
        for (File file : files) {
            total += file.isDirectory() ? directoryBytes(file) : file.length();
        }
        return total;
    }

    /** Older builds kept one test-app.ipa in the files dir. Returns true when it migrated. */
    private boolean migrateLegacyIpa() {
        if (!library.list().isEmpty()) {
            return false;
        }
        File legacy = findLegacyIpa();
        if (legacy == null) {
            return false;
        }
        try {
            bridge.nativeSetSandboxDir(importSandboxDir().getAbsolutePath());
            if (bridge.nativeInspectIpaFile(legacy.getAbsolutePath()) == 0) {
                String[] info = parseAppInfo(bridge.nativeLastAppInfo());
                library.add(legacy, info[0], info[1], info[2]);
                return true;
            }
        } catch (IOException ignored) {
            // The legacy file stays where it is; the library starts empty.
        }
        return false;
    }

    private File findLegacyIpa() {
        File internal = new File(getFilesDir(), "test-app.ipa");
        if (internal.isFile()) {
            return internal;
        }
        File externalDir = getExternalFilesDir(null);
        if (externalDir != null) {
            File external = new File(externalDir, "test-app.ipa");
            if (external.isFile()) {
                return external;
            }
        }
        return null;
    }

    // ------------------------------------------------------------ Home

    private final HomeView.Listener homeListener = new HomeView.Listener() {
        @Override
        public void onLaunch(HomeView.Item item, android.graphics.Rect iconBounds) {
            if (item.entry != null) {
                lastIconBounds = iconBounds;
                lastIconBitmap = item.iconSource;
                if (item.entry.usesMetal() && !gpuResult.gpuUsable()) {
                    homeView.showNotice("Metal app: CPU rendering on this GPU");
                }
                launchEntry(item.entry);
            }
        }

        @Override
        public void onGpuRecheck() {
            worker.execute(() -> {
                GpuCheck.Result result = GpuCheck.run(MainActivity.this, true);
                gpuResult = result;
                runOnUiThread(() -> homeView.setGpuResult(result));
            });
        }

        @Override
        public void onInstall() {
            Intent intent = new Intent(Intent.ACTION_OPEN_DOCUMENT);
            intent.addCategory(Intent.CATEGORY_OPENABLE);
            intent.setType("*/*");
            startActivityForResult(intent, PICK_IPA);
        }

        @Override
        public void onSettings() {
            showAbout();
        }

        @Override
        public void onRemove(HomeView.Item item) {
            if (item.entry != null) {
                confirmRemove(item.entry);
            }
        }

        @Override
        public void onSnapshots(HomeView.Item item) {
            if (item.entry != null) {
                showSnapshots(item.entry);
            }
        }

        @Override
        public void onPinShortcut(HomeView.Item item) {
            if (item.entry == null) {
                return;
            }
            homeView.setEditing(false);
            switch (AppShortcuts.pin(MainActivity.this, item.entry)) {
                case REQUESTED:
                    homeView.showNotice("Adding " + item.entry.name
                            + " to home screen.");
                    break;
                case UPDATED:
                    homeView.showNotice(item.entry.name
                            + " shortcut updated.");
                    break;
                default:
                    homeView.showNotice(
                            "Home screen shortcuts are not supported here.");
                    break;
            }
        }

        @Override
        public void onOrderChanged(List<String> gridIds, List<String> dockIds) {
            SharedPreferences prefs = getSharedPreferences(PREFS, MODE_PRIVATE);
            prefs.edit()
                    .putString("grid", String.join(",", gridIds))
                    .putString("dock", String.join(",", dockIds))
                    .apply();
        }
    };

    private void refreshHome() {
        List<AppLibrary.Entry> entries = library.list();
        AppShortcuts.sync(this, entries);
        List<HomeView.Item> apps = new ArrayList<>();
        for (AppLibrary.Entry entry : entries) {
            HomeView.Item item = new HomeView.Item(
                    entry.bundleId, entry.name, HomeView.Kind.APP, entry);
            File iconFile = entry.iconFile();
            if (iconFile.isFile()) {
                item.iconSource = android.graphics.BitmapFactory.decodeFile(iconFile.getPath());
            }
            apps.add(item);
        }
        SharedPreferences prefs = getSharedPreferences(PREFS, MODE_PRIVATE);
        List<String> gridOrder = splitOrder(prefs.getString("grid", ""));
        List<String> dockOrder = splitOrder(prefs.getString("dock", ""));
        runOnUiThread(() -> homeView.setItems(apps, gridOrder, dockOrder));
    }

    private List<String> splitOrder(String joined) {
        if (joined == null || joined.isEmpty()) {
            return new ArrayList<>();
        }
        return new ArrayList<>(Arrays.asList(joined.split(",")));
    }

    private void confirmRemove(AppLibrary.Entry entry) {
        showGlassAlert("Remove " + entry.name + "?",
                "The app and its imported IPA are deleted from this device.",
                new String[]{"Cancel", "Remove"},
                new boolean[]{false, true},
                new Runnable[]{null, () -> worker.execute(() -> {
                    library.remove(entry);
                    AppShortcuts.remove(this, entry.bundleId);
                    refreshHome();
                    runOnUiThread(() -> homeView.showNotice("App removed."));
                })});
    }

    /**
     * iOS 26-style glass alert: a light pane, radius 36, title
     * 17 semibold, body 15, pill buttons 48 high. The default
     * action (last button) and destructive actions are
     * semibold; Cancel stays regular. Destructive is red.
     */
    private void showGlassAlert(String title, String body, String[] buttons,
                                boolean[] destructive, Runnable[] actions) {
        runOnUiThread(() -> {
            LinearLayout pane = new LinearLayout(this);
            pane.setOrientation(LinearLayout.VERTICAL);
            pane.setBackground(Design.alertBackground(dp(Design.RADIUS_ALERT)));
            pane.setPadding(dp(24), dp(24), dp(24), dp(16));
            pane.setElevation(0);
            pane.setClipToOutline(true);

            TextView titleText = new TextView(this);
            titleText.setText(title);
            Design.text(titleText, 17, Design.TEXT_ON_LIGHT, true);
            titleText.setGravity(Gravity.CENTER);
            pane.addView(titleText);

            TextView bodyText = new TextView(this);
            bodyText.setText(body);
            Design.text(bodyText, 15, Design.TEXT_ON_LIGHT_SECONDARY, false);
            bodyText.setGravity(Gravity.CENTER);
            bodyText.setLineSpacing(0, 1.25f);
            LinearLayout.LayoutParams bodyParams = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
            bodyParams.topMargin = dp(8);
            bodyParams.bottomMargin = dp(16);
            pane.addView(bodyText, bodyParams);

            pane.addView(alertButtonRow(buttons, destructive, actions));
            presentAlertPane(pane);
        });
    }

    /** Builds the alert's button row; presentAlertPane wires the dialog. */
    private View alertButtonRow(String[] buttons, boolean[] destructive,
                                Runnable[] actions) {
        LinearLayout row = new LinearLayout(this);
        // More than three actions (snapshot restore/delete
        // lists) stack full-width; side by side they squeeze
        // each label into a narrow column that clips.
        boolean stacked = buttons.length > 3;
        row.setOrientation(stacked
                ? LinearLayout.VERTICAL : LinearLayout.HORIZONTAL);
        AlertDialog[] holder = new AlertDialog[1];
        for (int i = 0; i < buttons.length; i++) {
            TextView button = new TextView(this);
            button.setText(buttons[i]);
            boolean emphasized = destructive[i] || i == buttons.length - 1;
            Design.text(button, 17,
                    destructive[i] ? Design.DESTRUCTIVE : 0xFF0A84FF, emphasized);
            button.setGravity(Gravity.CENTER);
            button.setSingleLine(true);
            button.setEllipsize(android.text.TextUtils.TruncateAt.END);
            button.setPadding(dp(12), 0, dp(12), 0);
            android.graphics.drawable.GradientDrawable normal =
                    new android.graphics.drawable.GradientDrawable();
            normal.setColor(0x29787880);
            normal.setCornerRadius(dp(Design.RADIUS_PILL));
            android.graphics.drawable.GradientDrawable pressed =
                    new android.graphics.drawable.GradientDrawable();
            pressed.setColor(0x52787880);
            pressed.setCornerRadius(dp(Design.RADIUS_PILL));
            android.graphics.drawable.StateListDrawable states =
                    new android.graphics.drawable.StateListDrawable();
            states.addState(new int[]{android.R.attr.state_pressed}, pressed);
            states.addState(new int[]{}, normal);
            button.setBackground(states);
            int index = i;
            button.setOnClickListener(v -> {
                if (holder[0] != null) {
                    holder[0].dismiss();
                }
                if (actions[index] != null) {
                    actions[index].run();
                }
            });
            LinearLayout.LayoutParams buttonParams = stacked
                    ? new LinearLayout.LayoutParams(
                            ViewGroup.LayoutParams.MATCH_PARENT, dp(48))
                    : new LinearLayout.LayoutParams(0, dp(48), 1f);
            if (i > 0) {
                if (stacked) {
                    buttonParams.topMargin = dp(10);
                } else {
                    buttonParams.leftMargin = dp(10);
                }
            }
            row.addView(button, buttonParams);
        }
        // The dialog is created by the caller after the pane is
        // complete; stash the holder on the row for wiring.
        row.setTag(holder);
        return row;
    }

    /** Shows a finished alert pane in a transparent-window dialog. */
    private void presentAlertPane(LinearLayout pane) {
        // Scrollable so a tall pane caps inside the window
        // instead of covering the GPU card and icon labels.
        android.widget.ScrollView scroll = new android.widget.ScrollView(this);
        scroll.setVerticalScrollBarEnabled(false);
        scroll.addView(pane, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT,
                ViewGroup.LayoutParams.WRAP_CONTENT));
        AlertDialog dialog = new AlertDialog.Builder(this)
                .setView(scroll)
                .create();
        for (int i = 0; i < pane.getChildCount(); i++) {
            Object tag = pane.getChildAt(i).getTag();
            if (tag instanceof AlertDialog[]) {
                ((AlertDialog[]) tag)[0] = dialog;
            }
        }
        if (dialog.getWindow() != null) {
            dialog.getWindow().setBackgroundDrawable(
                    new android.graphics.drawable.ColorDrawable(Color.TRANSPARENT));
        }
        homeView.setGpuCardSuppressed(true);
        dialog.setOnDismissListener(d -> homeView.setGpuCardSuppressed(false));
        dialog.show();
        if (dialog.getWindow() != null) {
            android.view.Window window = dialog.getWindow();
            window.addFlags(WindowManager.LayoutParams.FLAG_DIM_BEHIND);
            window.setDimAmount(0.65f);
            int width = Math.min(dp(340),
                    (int) (getResources().getDisplayMetrics().widthPixels * 0.88f));
            int maxHeight = (int) (getResources().getDisplayMetrics().heightPixels * 0.78f);
            window.setLayout(width, ViewGroup.LayoutParams.WRAP_CONTENT);
            pane.measure(View.MeasureSpec.makeMeasureSpec(width, View.MeasureSpec.EXACTLY),
                    View.MeasureSpec.makeMeasureSpec(0, View.MeasureSpec.UNSPECIFIED));
            if (pane.getMeasuredHeight() > maxHeight) {
                window.setLayout(width, maxHeight);
            }
        }
    }

    /** About: the app mark, grouped facts, and one hint. */
    private void showAbout() {
        File guestSystem = new File(getFilesDir(), "guest-system");
        String guestValue = guestSystem.isDirectory()
                ? String.format("%.1f MB",
                        directoryBytes(guestSystem) / (1024.0 * 1024.0))
                : "Not installed";
        runOnUiThread(() -> {
            LinearLayout pane = new LinearLayout(this);
            pane.setOrientation(LinearLayout.VERTICAL);
            pane.setBackground(Design.alertBackground(dp(Design.RADIUS_ALERT)));
            pane.setPadding(dp(24), dp(24), dp(24), dp(16));
            pane.setElevation(dp(12));

            ImageView mark = new ImageView(this);
            mark.setImageBitmap(IconFactory.appIcon(dp(64) * 2));
            LinearLayout.LayoutParams markParams = new LinearLayout.LayoutParams(dp(64), dp(64));
            markParams.gravity = Gravity.CENTER_HORIZONTAL;
            pane.addView(mark, markParams);

            TextView title = new TextView(this);
            title.setText("iOS Runtime");
            Design.text(title, 20, Design.TEXT_ON_LIGHT, true);
            title.setGravity(Gravity.CENTER);
            LinearLayout.LayoutParams titleParams = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
            titleParams.topMargin = dp(12);
            pane.addView(title, titleParams);

            TextView subtitle = new TextView(this);
            subtitle.setText("Run iOS apps on this Android phone.\nby Spyboy");
            Design.text(subtitle, 13, Design.TEXT_ON_LIGHT_SECONDARY, false);
            subtitle.setGravity(Gravity.CENTER);
            subtitle.setLineSpacing(0, 1.25f);
            LinearLayout.LayoutParams subtitleParams = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
            subtitleParams.topMargin = dp(4);
            subtitleParams.bottomMargin = dp(16);
            pane.addView(subtitle, subtitleParams);

            pane.addView(aboutRow("Version", appVersion(), true));
            String shortStatus = shortStatus(runtimeStatus);
            pane.addView(aboutRow("Status", shortStatus, false));
            if (!shortStatus.equals(runtimeStatus)) {
                TextView detail = new TextView(this);
                detail.setText(runtimeStatus);
                Design.text(detail, 12, Design.TEXT_ON_LIGHT_SECONDARY, false);
                detail.setLineSpacing(0, 1.3f);
                LinearLayout.LayoutParams detailParams = new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT,
                        ViewGroup.LayoutParams.WRAP_CONTENT);
                detailParams.topMargin = dp(8);
                detailParams.bottomMargin = dp(9);
                pane.addView(detail, detailParams);
            }
            pane.addView(aboutRow("Guest system", guestValue, false));
            pane.addView(aboutRow("Apps installed",
                    String.valueOf(library.list().size()), false));
            // Short value beside the label; the full GPU
            // detail wraps full-width below the row instead
            // of squeezing tight against the label.
            pane.addView(aboutRow("GPU", gpuResult.shortVerdict(), false));
            String gpuDetail = gpuResult.detailLine();
            if (!gpuDetail.isEmpty()) {
                TextView detail = new TextView(this);
                detail.setText(gpuDetail);
                Design.text(detail, 12, Design.TEXT_ON_LIGHT_SECONDARY, false);
                detail.setLineSpacing(0, 1.3f);
                LinearLayout.LayoutParams detailParams = new LinearLayout.LayoutParams(
                        ViewGroup.LayoutParams.MATCH_PARENT,
                        ViewGroup.LayoutParams.WRAP_CONTENT);
                detailParams.topMargin = dp(8);
                pane.addView(detail, detailParams);
            }

            TextView hint = new TextView(this);
            hint.setText("Tap Install to add an .ipa file. Long-press an icon to "
                    + "remove it or drag it into the dock.");
            Design.text(hint, 13, Design.TEXT_ON_LIGHT_SECONDARY, false);
            hint.setGravity(Gravity.CENTER);
            hint.setLineSpacing(0, 1.25f);
            LinearLayout.LayoutParams hintParams = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT);
            hintParams.topMargin = dp(16);
            hintParams.bottomMargin = dp(16);
            pane.addView(hint, hintParams);

            // Share logs is always visible in Settings: the
            // export carries startup trail, TAPDIAG, crash
            // record, and the exact placeholder reason.
            if (LaunchDiagnostics.isPlaceholder(lastLaunchDiagnostics)
                    && currentEntry != null) {
                pane.addView(alertButtonRow(
                        new String[]{"Retry launch", "Share logs"},
                        new boolean[]{false, false},
                        new Runnable[]{this::retryLaunch, this::shareLaunchDiagnostics}));
            } else {
                pane.addView(alertButtonRow(
                        new String[]{"Share logs"},
                        new boolean[]{false},
                        new Runnable[]{this::shareLaunchDiagnostics}));
            }
            View doneRow = alertButtonRow(new String[]{"Done"},
                    new boolean[]{false}, new Runnable[]{null});
            LinearLayout.LayoutParams doneParams = new LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT,
                    ViewGroup.LayoutParams.WRAP_CONTENT);
            doneParams.topMargin = dp(10);
            pane.addView(doneRow, doneParams);
            presentAlertPane(pane);
        });
    }

    /** Short status for the About row; full text goes below it. */
    private static String shortStatus(String status) {
        if (status.contains("failed")) {
            return "Launch failed";
        }
        if (status.contains("is running")) {
            return "Running";
        }
        if (status.contains("placeholder")) {
            return "Placeholder";
        }
        if (status.contains("loaded")) {
            return "Loaded";
        }
        if (status.contains("ready")) {
            return "Ready";
        }
        return status.length() <= 48 ? status : status.substring(0, 48) + "…";
    }

    /** One label-value row in About, hairline-separated. */
    private View aboutRow(String label, String value, boolean first) {
        LinearLayout row = new LinearLayout(this);
        row.setOrientation(LinearLayout.HORIZONTAL);
        row.setGravity(Gravity.CENTER_VERTICAL);
        row.setPadding(0, dp(9), 0, dp(9));
        if (!first) {
            row.setBackground(new android.graphics.drawable.Drawable() {
                @Override
                public void draw(android.graphics.Canvas canvas) {
                    android.graphics.Paint paint = new android.graphics.Paint();
                    paint.setColor(0x1F3C3C43);
                    canvas.drawRect(0, 0, getBounds().width(),
                            Math.max(1f, getResources().getDisplayMetrics().density * 0.5f),
                            paint);
                }

                @Override
                public void setAlpha(int alpha) {
                }

                @Override
                public void setColorFilter(android.graphics.ColorFilter colorFilter) {
                }

                @Override
                public int getOpacity() {
                    return android.graphics.PixelFormat.TRANSLUCENT;
                }
            });
        }
        TextView labelText = new TextView(this);
        labelText.setText(label);
        labelText.setSingleLine(true);
        Design.text(labelText, 14, Design.TEXT_ON_LIGHT_SECONDARY, false);
        row.addView(labelText, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT));
        TextView valueText = new TextView(this);
        valueText.setText(value);
        Design.text(valueText, 14, Design.TEXT_ON_LIGHT, true);
        Design.tabular(valueText);
        valueText.setGravity(Gravity.RIGHT);
        // One line, middle-ellipsized: a long GPU device
        // name wrapped the bold value onto a second line
        // and broke the row rhythm.
        valueText.setSingleLine(true);
        valueText.setEllipsize(android.text.TextUtils.TruncateAt.MIDDLE);
        LinearLayout.LayoutParams valueParams = new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        valueParams.leftMargin = dp(24);
        row.addView(valueText, valueParams);
        return row;
    }

    // ------------------------------------------------------------ Runner

    private View buildRunnerScreen() {
        FrameLayout screen = new FrameLayout(this);
        // Page background behind the phone frame: deep radial.
        screen.setBackground(new android.graphics.drawable.Drawable() {
            @Override
            public void draw(android.graphics.Canvas canvas) {
                android.graphics.Paint paint = new android.graphics.Paint();
                int w = getBounds().width();
                int h = getBounds().height();
                paint.setShader(new android.graphics.RadialGradient(
                        w / 2f, h * 0.35f, Math.max(w, h) * 0.9f,
                        0xFF1B2030, 0xFF08090C,
                        android.graphics.Shader.TileMode.CLAMP));
                canvas.drawRect(getBounds(), paint);
            }

            @Override
            public void setAlpha(int alpha) {
            }

            @Override
            public void setColorFilter(android.graphics.ColorFilter colorFilter) {
            }

            @Override
            public int getOpacity() {
                return android.graphics.PixelFormat.OPAQUE;
            }
        });

        frameView = new ImageView(this) {
            @Override
            protected void onMeasure(int widthMeasureSpec, int heightMeasureSpec) {
                // Full bleed: the guest frame owns the whole
                // screen. Aspect is preserved in onDraw by
                // fitting the guest content rect whole, so
                // no guest pixel is cropped at the edges.
                setMeasuredDimension(MeasureSpec.getSize(widthMeasureSpec),
                        MeasureSpec.getSize(heightMeasureSpec));
            }

            private final android.graphics.Paint framePaint =
                    new android.graphics.Paint(android.graphics.Paint.FILTER_BITMAP_FLAG
                            | android.graphics.Paint.ANTI_ALIAS_FLAG);

            @Override
            protected void onDraw(android.graphics.Canvas canvas) {
                if (getDrawable() instanceof android.graphics.drawable.BitmapDrawable) {
                    Bitmap bitmap = ((android.graphics.drawable.BitmapDrawable)
                            getDrawable()).getBitmap();
                    if (bitmap != null) {
                        // Live guest: draw only the guest
                        // content rect, fitted whole into the
                        // view. Cover-cropping the canvas cut
                        // edge buttons off wide guest windows
                        // whenever the panel aspect differed
                        // from the canvas; fitting keeps every
                        // pixel and only letterboxes the short
                        // axis. The placeholder fits whole too.
                        int[] bounds = guestFrameMode ? guestBounds : null;
                        boolean boundsFit = bounds != null
                                && bounds[2] <= bitmap.getWidth()
                                && bounds[3] <= bitmap.getHeight()
                                && bounds[2] > bounds[0]
                                && bounds[3] > bounds[1];
                        float[] rect = boundsFit
                                ? GuestFrameTransform.contentFitRect(
                                        getWidth(), getHeight(), bounds)
                                : GuestFrameTransform.fitRect(
                                        getWidth(), getHeight(),
                                        bitmap.getWidth(), bitmap.getHeight());
                        android.graphics.Rect src = boundsFit
                                ? new android.graphics.Rect(
                                        bounds[0], bounds[1], bounds[2], bounds[3])
                                : new android.graphics.Rect(0, 0,
                                        bitmap.getWidth(), bitmap.getHeight());
                        // Paint the fit band with the guest
                        // content's own edge color. Fitting
                        // whole leaves a band on the short
                        // axis whenever panel and guest
                        // aspects differ (390x844 on
                        // 1080x2400: ~31px top and bottom);
                        // left unpainted it showed the dark
                        // runner background as black bars
                        // around a white guest window.
                        paintEdgeBands(canvas, bitmap, src, rect);
                        canvas.drawBitmap(bitmap, src,
                                new android.graphics.RectF(rect[0], rect[1],
                                        rect[0] + rect[2], rect[1] + rect[3]),
                                framePaint);
                        return;
                    }
                }
                super.onDraw(canvas);
            }

            private final android.graphics.Paint bandPaint =
                    new android.graphics.Paint();

            /** Fill each fit band with its guest edge color. */
            private void paintEdgeBands(android.graphics.Canvas canvas,
                                        Bitmap bitmap,
                                        android.graphics.Rect src,
                                        float[] rect) {
                float viewW = getWidth();
                float viewH = getHeight();
                if (rect[1] > 0.5f) {
                    bandPaint.setColor(edgeColor(bitmap, src, true, true));
                    canvas.drawRect(0, 0, viewW, rect[1] + 1, bandPaint);
                }
                if (rect[1] + rect[3] < viewH - 0.5f) {
                    bandPaint.setColor(edgeColor(bitmap, src, true, false));
                    canvas.drawRect(0, rect[1] + rect[3] - 1,
                            viewW, viewH, bandPaint);
                }
                if (rect[0] > 0.5f) {
                    bandPaint.setColor(edgeColor(bitmap, src, false, true));
                    canvas.drawRect(0, 0, rect[0] + 1, viewH, bandPaint);
                }
                if (rect[0] + rect[2] < viewW - 0.5f) {
                    bandPaint.setColor(edgeColor(bitmap, src, false, false));
                    canvas.drawRect(rect[0] + rect[2] - 1, 0,
                            viewW, viewH, bandPaint);
                }
            }

            /**
             * Dominant color along one edge of the guest
             * content rect, sampled at five points a couple
             * of pixels inside the edge so a border stroke
             * does not win the vote.
             */
            private int edgeColor(Bitmap bitmap, android.graphics.Rect src,
                                  boolean horizontal, boolean first) {
                int[] samples = new int[5];
                for (int i = 0; i < samples.length; i++) {
                    float f = 0.1f + 0.2f * i;
                    int x;
                    int y;
                    if (horizontal) {
                        x = src.left + Math.round(f * (src.width() - 1));
                        y = first ? Math.min(src.top + 2, src.bottom - 1)
                                : Math.max(src.bottom - 3, src.top);
                    } else {
                        x = first ? Math.min(src.left + 2, src.right - 1)
                                : Math.max(src.right - 3, src.left);
                        y = src.top + Math.round(f * (src.height() - 1));
                    }
                    samples[i] = bitmap.getPixel(
                            Math.max(0, Math.min(bitmap.getWidth() - 1, x)),
                            Math.max(0, Math.min(bitmap.getHeight() - 1, y)));
                }
                return GuestFrameTransform.dominantColor(samples);
            }
        };
        frameView.setScaleType(ImageView.ScaleType.FIT_XY);
        // Guest canvas is below panel resolution; bilinear
        // filtering keeps shapes smooth instead of pixelated.
        frameView.setLayerType(View.LAYER_TYPE_HARDWARE, null);
        frameView.setOnTouchListener(this::onFrameTouch);
        // No rounded clip: a live guest window is the screen,
        // not a card floating on black.
        FrameLayout.LayoutParams frameParams = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        frameParams.gravity = Gravity.CENTER;
        screen.addView(frameView, frameParams);

        // App name in a glass chip: the app's own UI is the
        // content layer, so the name floats briefly, then fades.
        runnerTitle = new TextView(this);
        Design.text(runnerTitle, 14, Color.WHITE, true);
        runnerTitle.setGravity(Gravity.CENTER);
        runnerTitle.setBackground(new Design.GlassDrawable(dp(Design.RADIUS_CHIP), true));
        runnerTitle.setPadding(dp(16), dp(7), dp(16), dp(7));
        FrameLayout.LayoutParams titleParams = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        titleParams.gravity = Gravity.TOP | Gravity.CENTER_HORIZONTAL;
        titleParams.topMargin = dp(12);
        screen.addView(runnerTitle, titleParams);

        placeholderCaption = new TextView(this);
        placeholderCaption.setText("App UI not running yet");
        Design.text(placeholderCaption, 13, 0xE6FFFFFF, false);
        placeholderCaption.setGravity(Gravity.CENTER);
        placeholderCaption.setLineSpacing(0, 1.25f);
        placeholderCaption.setBackground(new Design.GlassDrawable(dp(Design.RADIUS_CHIP), true));
        placeholderCaption.setPadding(dp(16), dp(10), dp(16), dp(10));
        FrameLayout.LayoutParams captionParams = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        captionParams.gravity = Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL;
        captionParams.bottomMargin = dp(24);
        captionParams.leftMargin = dp(24);
        captionParams.rightMargin = dp(24);
        placeholderCaption.setOnClickListener(v -> retryLaunch());
        screen.addView(placeholderCaption, captionParams);

        tapChip = new TextView(this);
        Design.text(tapChip, 14, Color.WHITE, true);
        Design.tabular(tapChip);
        tapChip.setBackground(new Design.GlassDrawable(dp(Design.RADIUS_CHIP), true));
        tapChip.setPadding(dp(18), dp(9), dp(18), dp(9));
        tapChip.setVisibility(View.GONE);
        FrameLayout.LayoutParams chipParams = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        chipParams.gravity = Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL;
        chipParams.bottomMargin = dp(64);
        screen.addView(tapChip, chipParams);

        // Home indicator: 134x5 pill, 8 from the bottom. Tap it,
        // swipe up from the bottom edge, or press Back to leave.
        // Grabbing it stretches it slightly, the iOS affordance.
        View indicator = new View(this);
        homeIndicator = indicator;
        setIndicatorColor(0xFFFFFFFF);
        indicator.setOnClickListener(v -> leaveApp());
        FrameLayout.LayoutParams indicatorParams = new FrameLayout.LayoutParams(dp(134), dp(5));
        indicatorParams.gravity = Gravity.BOTTOM | Gravity.CENTER_HORIZONTAL;
        indicatorParams.bottomMargin = dp(8);
        screen.addView(indicator, indicatorParams);

        // Swipe-up zone over the bottom edge.
        View swipeZone = new View(this);
        swipeZone.setOnTouchListener(new View.OnTouchListener() {
            private float downY;

            @Override
            public boolean onTouch(View v, MotionEvent event) {
                switch (event.getActionMasked()) {
                    case MotionEvent.ACTION_DOWN:
                        downY = event.getY();
                        if (!Design.reducedMotion(MainActivity.this)) {
                            homeIndicator.animate().scaleX(1.12f).scaleY(1.4f)
                                    .setDuration(120).setInterpolator(Design.EASE_OUT).start();
                        }
                        return true;
                    case MotionEvent.ACTION_UP:
                        homeIndicator.animate().scaleX(1f).scaleY(1f)
                                .setDuration(150).setInterpolator(Design.EASE_OUT).start();
                        if (downY - event.getY() > dp(40)
                                || Math.abs(downY - event.getY()) < dp(10)) {
                            leaveApp();
                        }
                        return true;
                    case MotionEvent.ACTION_CANCEL:
                        homeIndicator.animate().scaleX(1f).scaleY(1f)
                                .setDuration(150).setInterpolator(Design.EASE_OUT).start();
                        return true;
                    default:
                        return true;
                }
            }
        });
        FrameLayout.LayoutParams swipeParams = new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, dp(36));
        swipeParams.gravity = Gravity.BOTTOM;
        screen.addView(swipeZone, swipeParams);
        return screen;
    }

    private void leaveApp() {
        // Leaving while a load is still blocked on the
        // worker invalidates that launch: when it finally
        // returns it must not reopen the runner.
        launchGeneration++;
        launchPending = false;
        animateClose(() -> {
            runnerVisible = false;
            runnerScreen.setVisibility(View.GONE);
            homeView.setVisibility(View.VISIBLE);
            setRunnerBars(false);
            applyKeepScreenOn();
        });
    }

    private void showHome() {
        runnerVisible = false;
        runnerScreen.setVisibility(View.GONE);
        homeView.setVisibility(View.VISIBLE);
        setRunnerBars(false);
        applyKeepScreenOn();
    }

    /**
     * Polls the guest keep-screen-on request. Worker thread
     * only, like every bridge call; posts to the UI thread
     * only when the request changed, so the per-vsync poll
     * in the frame loop stays off the UI thread.
     */
    private void pollKeepScreenOn() {
        boolean requested = bridge.nativeKeepScreenOn() != 0;
        if (requested != keepScreenOnRequested) {
            keepScreenOnRequested = requested;
            runOnUiThread(this::applyKeepScreenOn);
        }
    }

    /**
     * Applies FLAG_KEEP_SCREEN_ON for the current request,
     * runner, and resumed state. UI thread only. Idempotent:
     * an unchanged desired state touches no window flags.
     * Backgrounding (onPause), leaving the runner, and a
     * guest that exited (request polls 0) all land here as
     * desired=false and clear the flag.
     */
    private void applyKeepScreenOn() {
        boolean desired = keepScreenOnRequested && runnerVisible
                && guestFrameMode && activityResumed;
        if (desired == keepScreenOnApplied) {
            return;
        }
        keepScreenOnApplied = desired;
        if (desired) {
            getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        } else {
            getWindow().clearFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        }
    }

    /**
     * Runner bar state. A guest window runs immersive: both
     * bars hide with transient-by-swipe behavior (an edge
     * swipe peeks, the rehide puts them back) and the side
     * edges carry gesture exclusions. The placeholder window
     * keeps the older status-bar-only hide. Leaving the
     * runner restores both bars and clears the exclusions,
     * so Android Back owns the edges again.
     */
    private void setRunnerBars(boolean runnerShowing) {
        WindowInsetsControllerCompat controller =
                new WindowInsetsControllerCompat(getWindow(), rootView);
        if (runnerShowing && guestFrameMode) {
            controller.setSystemBarsBehavior(
                    WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            controller.hide(WindowInsetsCompat.Type.systemBars());
        } else {
            // Home and placeholder carry their own iOS-style
            // status row and indicator; Android bars stay hidden
            // so neither duplicates.
            controller.setSystemBarsBehavior(
                    WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
            controller.hide(WindowInsetsCompat.Type.systemBars());
        }
        refreshGestureExclusions();
    }

    /** True while the guest window owns the screen and its edges. */
    private boolean guestShowing() {
        return runnerVisible && guestFrameMode;
    }

    /**
     * Applies the exclusion rects for the runner's current
     * size, or clears them when no guest window shows.
     * Deduped by (width, height, density, showing).
     */
    private void refreshGestureExclusions() {
        if (runnerScreen == null || Build.VERSION.SDK_INT < Build.VERSION_CODES.Q) {
            return;
        }
        int width = runnerScreen.getWidth();
        int height = runnerScreen.getHeight();
        float density = getResources().getDisplayMetrics().density;
        boolean showing = guestShowing();
        if (width == exclWidth && height == exclHeight
                && density == exclDensity && showing == exclShowing) {
            return;
        }
        exclWidth = width;
        exclHeight = height;
        exclDensity = density;
        exclShowing = showing;
        List<android.graphics.Rect> rects = new ArrayList<>();
        for (int[] r : GestureExclusion.rects(width, height, density, showing)) {
            rects.add(new android.graphics.Rect(r[0], r[1], r[2], r[3]));
        }
        runnerScreen.setSystemGestureExclusionRects(rects);
    }

    /** Conditions under which visible bars should be put back. */
    private boolean rehideDue() {
        return lastBarsVisible && !lastImeVisible
                && windowFocused && !isInMultiWindowMode();
    }

    /** Schedules the delayed rehide, or drops it when conditions clear. */
    private void updateRehide() {
        if (rehideDue()) {
            if (!rehidePending) {
                rehidePending = true;
                rehideHandler.postDelayed(rehideRunnable, REHIDE_DELAY_MS);
            }
        } else {
            cancelRehide();
        }
    }

    private void cancelRehide() {
        if (rehidePending) {
            rehidePending = false;
            rehideHandler.removeCallbacks(rehideRunnable);
        }
    }

    /** Fires 2 s after bars reappeared; rechecks before hiding. */
    private void rehideBarsIfStillDue() {
        rehidePending = false;
        if (rehideDue()) {
            new WindowInsetsControllerCompat(getWindow(), rootView)
                    .hide(WindowInsetsCompat.Type.systemBars());
        }
    }

    @Override
    protected void onResume() {
        super.onResume();
        activityResumed = true;
        // A request that stood through the pause re-applies;
        // the poll refreshes it in case the guest changed or
        // exited while backgrounded.
        applyKeepScreenOn();
        worker.execute(this::pollKeepScreenOn);
        setRunnerBars(runnerVisible);
    }

    @Override
    protected void onPause() {
        cancelRehide();
        activityResumed = false;
        applyKeepScreenOn();
        super.onPause();
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        windowFocused = hasFocus;
        if (hasFocus) {
            setRunnerBars(runnerVisible);
            updateRehide();
        } else {
            cancelRehide();
        }
    }

    /** Home indicator: dark on light apps, white on dark, from the frame's foot. */
    private void adaptIndicator(Bitmap frame) {
        if (frame == null || homeIndicator == null) {
            return;
        }
        int w = frame.getWidth();
        int h = frame.getHeight();
        long sum = 0;
        int count = 0;
        for (int x = w / 3; x < 2 * w / 3; x += 8) {
            for (int y = Math.max(0, h - 24); y < h; y += 6) {
                int pixel = frame.getPixel(x, y);
                sum += (Color.red(pixel) * 299 + Color.green(pixel) * 587
                        + Color.blue(pixel) * 114) / 1000;
                count++;
            }
        }
        boolean lightFoot = count > 0 && sum / count > 140;
        int target = lightFoot ? 0xCC000000 : 0xFFFFFFFF;
        if (target == indicatorColor) {
            indicatorAdapted = true;
            return;
        }
        if (Design.reducedMotion(this) || !indicatorAdapted) {
            // First frame of a session: land on the right color
            // at once; later changes ease.
            indicatorAdapted = true;
            setIndicatorColor(target);
            return;
        }
        // Ease between the two states instead of snapping.
        final int from = indicatorColor;
        android.animation.ValueAnimator fade = android.animation.ValueAnimator.ofFloat(0f, 1f);
        fade.setDuration(200);
        fade.setInterpolator(Design.EASE_OUT);
        fade.addUpdateListener(anim -> {
            float t = (float) anim.getAnimatedValue();
            int blended = blendColors(from, target, t);
            setIndicatorColor(blended);
        });
        fade.start();
    }

    private static int blendColors(int from, int to, float t) {
        int a = Math.round(Color.alpha(from) + t * (Color.alpha(to) - Color.alpha(from)));
        int r = Math.round(Color.red(from) + t * (Color.red(to) - Color.red(from)));
        int g = Math.round(Color.green(from) + t * (Color.green(to) - Color.green(from)));
        int b = Math.round(Color.blue(from) + t * (Color.blue(to) - Color.blue(from)));
        return Color.argb(a, r, g, b);
    }

    private int indicatorColor = 0xFFFFFFFF;
    private boolean indicatorAdapted;

    private void setIndicatorColor(int color) {
        indicatorColor = color;
        android.graphics.drawable.GradientDrawable bg =
                new android.graphics.drawable.GradientDrawable();
        bg.setColor(color);
        bg.setCornerRadius(dp(3));
        homeIndicator.setBackground(bg);
    }

    private void showRunner(String appName) {
        // The activity is in the foreground here, the one
        // moment a foreground-service start is allowed.
        GuestForegroundService.start(this, appName);
        runnerVisible = true;
        applyKeepScreenOn();
        indicatorAdapted = false;
        runnerTitle.setText(appName);
        runnerTitle.animate().cancel();
        runnerTitle.setAlpha(1f);
        // Live guest content owns the screen; the name chip
        // only labels the placeholder window.
        runnerTitle.setVisibility(guestFrameMode ? View.GONE : View.VISIBLE);
        tapChip.setVisibility(View.GONE);
        animateOpen(() -> {
            homeView.setVisibility(View.GONE);
            runnerScreen.setVisibility(View.VISIBLE);
            setRunnerBars(true);
            if (guestFrameMode && !Design.reducedMotion(this)) {
                // The guest app owns the screen; the name chip
                // steps aside once it has been read.
                runnerTitle.animate().alpha(0f).setStartDelay(1400)
                        .setDuration(300).setInterpolator(Design.EASE_OUT)
                        .withEndAction(() -> runnerTitle.setVisibility(View.GONE))
                        .start();
            }
        });
    }

    // ------------------------------------------------------------ Open/close springs

    /** Critically damped spring: x'' = -w^2 (x - target) - 2w x'. */
    private static class Spring {
        private final double w;
        double value;
        private double velocity;
        double target;

        Spring(double w, double start, double target) {
            this.w = w;
            this.value = start;
            this.target = target;
        }

        void step(double dt) {
            double accel = -w * w * (value - target) - 2 * w * velocity;
            velocity += accel * dt;
            value += velocity * dt;
        }

        boolean settled() {
            return Math.abs(value - target) < 0.5 && Math.abs(velocity) < 2;
        }
    }

    /**
     * The tapped icon grows into the full app card with silike's
     * springs (w=24 width, 21.5 height), then the runner shows.
     * The card's corners morph from the icon's squircle radius
     * to square, and a scrim dims the home behind it.
     */
    private void animateOpen(Runnable onDone) {
        if (lastIconBounds == null || rootView.getWidth() == 0
                || Design.reducedMotion(this)) {
            onDone.run();
            return;
        }
        final ImageView card = new ImageView(this);
        Bitmap icon = lastIconBitmap != null
                ? IconFactory.squircle(lastIconBitmap, 360)
                : IconFactory.generatedIcon("app", runnerTitle.getText().toString(), 360);
        card.setImageBitmap(icon);
        card.setScaleType(ImageView.ScaleType.CENTER_CROP);
        card.setBackgroundColor(0xFF1C1C1E);
        card.setClipToOutline(true);
        final View scrim = new View(this);
        scrim.setBackgroundColor(0xFF000000);
        scrim.setAlpha(0f);
        rootView.addView(scrim, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        rootView.addView(card);
        int[] rootLocation = new int[2];
        rootView.getLocationInWindow(rootLocation);
        final float startCx = lastIconBounds.centerX() - rootLocation[0];
        final float startCy = lastIconBounds.centerY() - rootLocation[1];
        final float startW = lastIconBounds.width();
        final float startH = lastIconBounds.height();
        final float endW = rootView.getWidth();
        final float endH = rootView.getHeight();
        final Spring springW = new Spring(24, startW, endW);
        final Spring springH = new Spring(21.5, startH, endH);
        final Spring springCx = new Spring(24, startCx, endW / 2f);
        final Spring springCy = new Spring(21.5, startCy, endH / 2f);
        final long[] lastFrame = {0};
        android.view.Choreographer.getInstance().postFrameCallback(new android.view.Choreographer.FrameCallback() {
            @Override
            public void doFrame(long frameTimeNanos) {
                double dt = lastFrame[0] == 0 ? 1.0 / 60 : Math.min(0.05, (frameTimeNanos - lastFrame[0]) / 1e9);
                lastFrame[0] = frameTimeNanos;
                springW.step(dt);
                springH.step(dt);
                springCx.step(dt);
                springCy.step(dt);
                float progress = (float) ((springW.value - startW) / Math.max(1f, endW - startW));
                setCardCorner(card, progress);
                scrim.setAlpha(0.25f * Math.max(0f, Math.min(1f, progress)));
                FrameLayout.LayoutParams params = new FrameLayout.LayoutParams(
                        Math.round((float) springW.value), Math.round((float) springH.value));
                params.leftMargin = Math.round((float) (springCx.value - springW.value / 2));
                params.topMargin = Math.round((float) (springCy.value - springH.value / 2));
                card.setLayoutParams(params);
                if (springW.settled() && springH.settled()) {
                    rootView.removeView(card);
                    rootView.removeView(scrim);
                    onDone.run();
                } else {
                    android.view.Choreographer.getInstance().postFrameCallback(this);
                }
            }
        });
    }

    /** The app card shrinks back into its icon (w=21.8 width, 26.2 height). */
    private void animateClose(Runnable onDone) {
        if (lastIconBounds == null || rootView.getWidth() == 0
                || Design.reducedMotion(this)) {
            onDone.run();
            return;
        }
        final ImageView card = new ImageView(this);
        Bitmap icon = lastIconBitmap != null
                ? IconFactory.squircle(lastIconBitmap, 360)
                : IconFactory.generatedIcon("app", runnerTitle.getText().toString(), 360);
        card.setImageBitmap(icon);
        card.setScaleType(ImageView.ScaleType.CENTER_CROP);
        card.setBackgroundColor(0xFF1C1C1E);
        card.setClipToOutline(true);
        final View scrim = new View(this);
        scrim.setBackgroundColor(0xFF000000);
        scrim.setAlpha(0.25f);
        rootView.addView(scrim, new FrameLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT));
        rootView.addView(card);
        int[] rootLocation = new int[2];
        rootView.getLocationInWindow(rootLocation);
        final float endCx = lastIconBounds.centerX() - rootLocation[0];
        final float endCy = lastIconBounds.centerY() - rootLocation[1];
        final float startW = rootView.getWidth();
        final float endW = lastIconBounds.width();
        final Spring springW = new Spring(21.8, startW, endW);
        final Spring springH = new Spring(26.2, rootView.getHeight(), lastIconBounds.height());
        final Spring springCx = new Spring(21.8, rootView.getWidth() / 2f, endCx);
        final Spring springCy = new Spring(26.2, rootView.getHeight() / 2f, endCy);
        final long[] lastFrame = {0};
        android.view.Choreographer.getInstance().postFrameCallback(new android.view.Choreographer.FrameCallback() {
            @Override
            public void doFrame(long frameTimeNanos) {
                double dt = lastFrame[0] == 0 ? 1.0 / 60 : Math.min(0.05, (frameTimeNanos - lastFrame[0]) / 1e9);
                lastFrame[0] = frameTimeNanos;
                springW.step(dt);
                springH.step(dt);
                springCx.step(dt);
                springCy.step(dt);
                float progress = (float) ((springW.value - endW) / Math.max(1f, startW - endW));
                setCardCorner(card, progress);
                scrim.setAlpha(0.25f * Math.max(0f, Math.min(1f, progress)));
                FrameLayout.LayoutParams params = new FrameLayout.LayoutParams(
                        Math.max(1, Math.round((float) springW.value)),
                        Math.max(1, Math.round((float) springH.value)));
                params.leftMargin = Math.round((float) (springCx.value - springW.value / 2));
                params.topMargin = Math.round((float) (springCy.value - springH.value / 2));
                card.setLayoutParams(params);
                if (springW.settled() && springH.settled()) {
                    rootView.removeView(card);
                    rootView.removeView(scrim);
                    onDone.run();
                } else {
                    android.view.Choreographer.getInstance().postFrameCallback(this);
                }
            }
        });
    }

    /** Card corners: the icon's squircle radius at rest, square at full size. */
    private void setCardCorner(ImageView card, float progress) {
        final float radius = Math.max(0f, 1f - Math.max(0f, Math.min(1f, progress)))
                * card.getWidth() * 0.2237f;
        card.setOutlineProvider(new android.view.ViewOutlineProvider() {
            @Override
            public void getOutline(View view, android.graphics.Outline outline) {
                outline.setRoundRect(0, 0, view.getWidth(), view.getHeight(), radius);
            }
        });
        card.invalidateOutline();
    }

    // ------------------------------------------------------------ Runtime flow

    private void launchEntry(AppLibrary.Entry entry) {
        currentEntry = entry;
        int generation = ++launchGeneration;
        launchPending = true;
        // Show the runner immediately. The native load runs
        // the guest synchronously on the single worker and
        // only returns once the guest launch finishes; a
        // guest that blocks inside launch (v0.221.0 SwiftUI
        // tile tap) otherwise leaves the launcher home on
        // screen with no sign the tap registered. The
        // starting caption names the state, and a late
        // return is generation-guarded in loadAndShow.
        runOnUiThread(() -> showStarting(entry.name, generation));
        worker.execute(() -> {
            if (!entry.ipaFile().isFile()) {
                launchPending = false;
                showError("Could not read " + entry.name,
                        "The stored IPA file is missing.");
                return;
            }
            bridge.nativeSetSandboxDir(entry.sandboxDir().getAbsolutePath());
            bridge.nativeSetTimeZone(java.util.TimeZone.getDefault().getID());
            loadAndShow(entry.ipaFile(), entry.name, generation);
        });
    }

    /** Optimistic runner while the guest load is blocked. */
    private void showStarting(String appName, int generation) {
        if (generation != launchGeneration) {
            return;
        }
        guestFrameMode = false;
        showRunner(appName);
        placeholderCaption.setText("Starting " + appName + "\u2026");
        placeholderCaption.setVisibility(View.VISIBLE);
        placeholderCaption.postDelayed(() -> {
            if (generation == launchGeneration && launchPending
                    && placeholderCaption.getVisibility() == View.VISIBLE) {
                placeholderCaption.setText("Still starting " + appName
                        + "\u2026\nGuest launch has not returned yet."
                        + "\nBack leaves; diagnostics are in Share logs.");
            }
        }, 20000);
    }

    /** App-owned sandbox for import-time loads, before an entry exists. */
    private File importSandboxDir() {
        File dir = new File(getFilesDir(), "import-sandbox");
        //noinspection ResultOfMethodCallIgnored
        dir.mkdirs();
        return dir;
    }

    private void showSnapshots(AppLibrary.Entry entry) {
        worker.execute(() -> {
            String listed = bridge.nativeSnapshotList(
                    entry.bundleId, entry.snapshotsDir().getAbsolutePath());
            runOnUiThread(() -> showSnapshotSheet(entry, listed));
        });
    }

    private void showSnapshotSheet(AppLibrary.Entry entry, String listed) {
        java.util.List<String[]> rows = new java.util.ArrayList<>();
        if (listed != null && !listed.isEmpty()) {
            for (String line : listed.split("\n")) {
                String[] parts = line.split("\t");
                if (parts.length == 3) {
                    rows.add(parts);
                }
            }
        }
        String[] buttons = new String[rows.size() * 2 + 2];
        boolean[] destructive = new boolean[buttons.length];
        Runnable[] actions = new Runnable[buttons.length];
        buttons[0] = "Save snapshot";
        actions[0] = () -> worker.execute(() -> {
            String name = "snapshot-" + new java.text.SimpleDateFormat(
                    "yyyyMMdd-HHmmss", java.util.Locale.US).format(new java.util.Date());
            int code = bridge.nativeSnapshotCreate(entry.bundleId, name,
                    entry.snapshotsDir().getAbsolutePath());
            runOnUiThread(() -> homeView.showNotice(
                    code == 0 ? "Snapshot saved." : "Snapshot failed (" + code + ")."));
        });
        for (int i = 0; i < rows.size(); i++) {
            String[] row = rows.get(i);
            String when = new java.text.SimpleDateFormat("MMM d, HH:mm", java.util.Locale.US)
                    .format(new java.util.Date(Long.parseLong(row[1]) * 1000L));
            buttons[1 + i * 2] = "Restore " + row[0] + " · " + when;
            actions[1 + i * 2] = () -> worker.execute(() -> {
                int code = bridge.nativeSnapshotRestore(entry.bundleId, row[0],
                        entry.snapshotsDir().getAbsolutePath());
                runOnUiThread(() -> homeView.showNotice(
                        code == 0 ? "Snapshot restored." : "Restore failed (" + code + ")."));
            });
            buttons[2 + i * 2] = "Delete " + row[0];
            destructive[2 + i * 2] = true;
            actions[2 + i * 2] = () -> worker.execute(() -> {
                int code = bridge.nativeSnapshotDelete(entry.bundleId, row[0],
                        entry.snapshotsDir().getAbsolutePath());
                runOnUiThread(() -> homeView.showNotice(
                        code == 0 ? "Snapshot deleted." : "Delete failed (" + code + ")."));
            });
        }
        buttons[buttons.length - 1] = "Cancel";
        showGlassAlert(entry.name + " snapshots",
                rows.isEmpty() ? "No snapshots yet." : rows.size() + " saved.",
                buttons, destructive, actions);
    }


    /** Relaunch the current app from the placeholder/settings. */
    private void retryLaunch() {
        AppLibrary.Entry entry = currentEntry;
        if (entry == null) {
            homeView.showNotice("Open the app again to retry its launch.");
            return;
        }
        homeView.showNotice("Retrying " + entry.name + " launch.");
        launchEntry(entry);
    }

    /** Share the exact launch diagnostics plus crash evidence. */
    private void shareLaunchDiagnostics() {
        String diagnostics = lastLaunchDiagnostics;
        try {
            String nativeDiagnostics = bridge.nativeLoadFailure();
            if (nativeDiagnostics != null && !nativeDiagnostics.isEmpty()) {
                diagnostics = nativeDiagnostics;
            }
        } catch (UnsatisfiedLinkError | RuntimeException ignored) {
            // Last recorded diagnostics still share.
        }
        String importReport = "";
        try {
            importReport = LaunchDiagnostics.importReportSection(
                    bridge.nativeImportReport());
        } catch (UnsatisfiedLinkError | RuntimeException ignored) {
            // Older native library: diagnostics still share.
        }
        Intent share = new Intent(Intent.ACTION_SEND);
        share.setType("text/plain");
        share.putExtra(Intent.EXTRA_SUBJECT, "iOS Runtime logs");
        share.putExtra(Intent.EXTRA_TEXT,
                LaunchDiagnostics.shareText(lastLaunchName, runtimeStatus, diagnostics)
                        + importReport
                        + "\n" + CrashRecords.exportText(this, bridge));
        startActivity(Intent.createChooser(share, "Share logs"));
    }

    private void loadAndShow(File ipaFile, String fallbackName, int generation) {
        int loaded = bridge.nativeLoadIpaFile(ipaFile.getAbsolutePath());
        if (generation == launchGeneration) {
            launchPending = false;
        }
        if (loaded != 0) {
            if (generation == launchGeneration) {
                showError("IPA load failed",
                        IpaImport.loadErrorMessage(bridge.nativeLoadError(), loaded));
            }
            return;
        }
        ipaLoaded = true;
        // A guest that disabled the idle timer during launch
        // has its request standing before the runner shows.
        pollKeepScreenOn();
        audio.start();
        String[] info = parseAppInfo(bridge.nativeLastAppInfo());
        String name = info[0].isEmpty() ? fallbackName : info[0];
        boolean guestWindow = bridge.nativeWindowIsGuest() != 0;
        guestFrameMode = guestWindow;
        guestBounds = null;
        String failure = bridge.nativeLoadFailure();
        lastLaunchDiagnostics = failure == null ? "" : failure;
        lastLaunchName = name;
        StartupTrail.note("LAUNCHDIAG guestWindow=" + guestWindow + " " + lastLaunchDiagnostics);
        if (generation != launchGeneration) {
            // The user left while this load was blocked; the
            // session stays loaded for Settings/status, but
            // the runner must not reopen over the home.
            runtimeStatus = name + " loaded after leaving its runner.";
            return;
        }
        runOnUiThread(() -> {
            frameView.requestLayout();
            showRunner(name);
            placeholderCaption.setText(LaunchDiagnostics.caption(lastLaunchDiagnostics));
            placeholderCaption.setVisibility(guestWindow ? View.GONE : View.VISIBLE);
            if (guestWindow) {
                startFrameLoop();
            } else {
                // Placeholder is a fallback, not a verdict:
                // give the guest a grace period first, then
                // name the exact launch reason on the caption.
                placeholderCaption.setText("Starting app\u2026");
                String reason = failure == null ? "" : failure;
                placeholderCaption.postDelayed(() -> {
                    if (placeholderCaption.getVisibility() == View.VISIBLE) {
                        placeholderCaption.setText(reason.isEmpty()
                                ? "App UI not running yet"
                                : "App UI not running yet\n" + reason);
                    }
                }, 8000);
            }
        });
        renderAndShow();
        runtimeStatus = guestWindow
                ? name + " is running. Its own UI is live."
                : name + " is loaded. The frame shows a runtime placeholder window. "
                        + (failure == null ? "" : failure);
    }

    private String[] parseAppInfo(String raw) {
        String[] parts = raw == null ? new String[0] : raw.split("\n", -1);
        String name = parts.length > 0 ? parts[0] : "";
        String version = parts.length > 1 ? parts[1] : "";
        String bundleId = parts.length > 2 ? parts[2] : "";
        return new String[]{name, version, bundleId};
    }

    private void renderAndShow() {
        int width = guestFrameMode ? GUEST_CANVAS_W
                : (frameView.getWidth() > 0 ? frameView.getWidth() : FRAME_SIZE);
        int height = guestFrameMode ? GUEST_CANVAS_H : width;
        if (bridge.nativeRenderFrame(width, height) != 0) {
            return;
        }
        Bitmap bitmap = pullFrameBitmap(width, height);
        if (bitmap == null) {
            return;
        }
        long generation = frameGate.nextGeneration();
        runOnUiThread(() -> {
            synchronized (frameLock) {
                if (!frameGate.showDirect(generation)) {
                    return;
                }
                if (!frameGate.hasPending()) {
                    pendingFrame = null;
                }
            }
            frameView.setImageBitmap(bitmap);
            adaptIndicator(bitmap);
            if (System.currentTimeMillis() - lastTouchDiagMs < 5000) {
                tapDiag("frame shown direct generation=" + generation);
            }
        });
    }

    /** Pulls the latest delivered frame into a Bitmap. Worker thread only. */
    private Bitmap pullFrameBitmap(int width, int height) {
        ByteBuffer buffer = ByteBuffer.allocateDirect(width * height * 4);
        int copied = bridge.nativePullFrame(buffer);
        if (copied <= 0) {
            return null;
        }
        Bitmap bitmap = Bitmap.createBitmap(width, height, Bitmap.Config.ARGB_8888);
        buffer.rewind();
        bitmap.copyPixelsFromBuffer(buffer);
        if (guestFrameMode && guestBounds == null) {
            // The guest rect inside the canvas drives touch
            // mapping. A degenerate scan (all-black frame)
            // keeps the last good rect.
            int[] pixels = new int[width * height];
            bitmap.getPixels(pixels, 0, width, 0, 0, width, height);
            int[] bounds = GuestFrameTransform.contentBounds(pixels, width, height);
            if (bounds != null && bounds[2] - bounds[0] >= 8 && bounds[3] - bounds[1] >= 8) {
                guestBounds = bounds;
            }
        }
        return bitmap;
    }

    /**
     * Asks the runtime pacer for a frame and stages it for
     * the next vsync swap. Worker thread only. The pacer
     * fires on guest commits (touch delivery and layer
     * mutations post them), so renders start at commit
     * time; when nothing is due this returns at once.
     * Coalescing is the pacer's: a staged bitmap replaced
     * before the swap never reaches the screen.
     */
    private void presentAttempt() {
        // The guest may set or clear idleTimerDisabled from
        // any dispatch (launch, touch, display link); the
        // per-vsync poll picks it up even when no frame is
        // due, and a guest exit polls 0 and clears the flag.
        pollKeepScreenOn();
        if (!guestFrameMode) {
            return;
        }
        if (haptics != null) {
            haptics.poll();
        }
        if (touchPending.get() > 0) {
            tapDiag("presentAttempt skipped: touch pending=" + touchPending.get());
            return;
        }
        if (bridge.nativePresentIfDue(GUEST_CANVAS_W, GUEST_CANVAS_H) != 1) {
            return;
        }
        Bitmap bitmap = pullFrameBitmap(GUEST_CANVAS_W, GUEST_CANVAS_H);
        if (bitmap != null) {
            long generation;
            synchronized (frameLock) {
                generation = frameGate.nextGeneration();
                frameGate.stage(generation);
                pendingFrame = bitmap;
            }
            if (System.currentTimeMillis() - lastTouchDiagMs < 5000) {
                tapDiag("frame staged generation=" + generation);
            }
        }
    }

    /** Starts the vsync frame loop. UI thread only. */
    private void startFrameLoop() {
        if (frameLoopRunning) {
            return;
        }
        frameLoopRunning = true;
        android.view.Choreographer.getInstance().postFrameCallback(new android.view.Choreographer.FrameCallback() {
            @Override
            public void doFrame(long frameTimeNanos) {
                if (!runnerVisible || !guestFrameMode) {
                    frameLoopRunning = false;
                    return;
                }
                Bitmap frame = null;
                long generation = -1;
                synchronized (frameLock) {
                    generation = frameGate.takePending();
                    if (generation >= 0) {
                        frame = pendingFrame;
                    }
                    pendingFrame = null;
                }
                if (frame != null) {
                    frameView.setImageBitmap(frame);
                    adaptIndicator(frame);
                    if (System.currentTimeMillis() - lastTouchDiagMs < 5000) {
                        tapDiag("frame shown vsync generation=" + generation);
                    }
                }
                if (presentQueued.compareAndSet(false, true)) {
                    worker.execute(() -> {
                        try {
                            presentAttempt();
                        } finally {
                            presentQueued.set(false);
                        }
                    });
                }
                android.view.Choreographer.getInstance().postFrameCallback(this);
            }
        });
    }

    private boolean onFrameTouch(View view, MotionEvent event) {
        if (!ipaLoaded || !runnerVisible) {
            return false;
        }
        int width = view.getWidth();
        int height = view.getHeight();
        if (width <= 0 || height <= 0) {
            return false;
        }
        float x;
        float y;
        int[] bounds = guestBounds;
        if (guestFrameMode && bounds != null
                && bounds[2] <= GUEST_CANVAS_W && bounds[3] <= GUEST_CANVAS_H
                && bounds[2] > bounds[0] && bounds[3] > bounds[1]) {
            // Same content-fit rect onDraw drew into, so the
            // touch lands on the pixel under the finger.
            float[] rect = GuestFrameTransform.contentFitRect(
                    width, height, bounds);
            float[] square = GuestFrameTransform.screenToSquareInRect(
                    event.getX(), event.getY(), rect, bounds);
            x = square[0];
            y = square[1];
        } else {
            x = event.getX() * WINDOW_POINTS / width;
            y = event.getY() * WINDOW_POINTS / height;
        }
        lastTouchDiagMs = System.currentTimeMillis();
        tapDiag("touch action=" + event.getActionMasked()
                + " screen=(" + event.getX() + "," + event.getY() + ")"
                + " square=(" + x + "," + y + ")"
                + " view=" + width + "x" + height
                + " bounds=" + java.util.Arrays.toString(bounds)
                + " touchPending=" + touchPending.get());
        switch (event.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
                touchPending.incrementAndGet();
                worker.execute(() -> {
                    try {
                        tapDiag("touch down executing square=(" + x + "," + y + ")");
                        bridge.nativeTouchDown(x, y);
                        // No present between down and up: a
                        // render here (run loop + layout) can
                        // replace the recognizer that saw
                        // began, and starves the queued up.
                    } finally {
                        touchPending.decrementAndGet();
                    }
                });
                return true;
            case MotionEvent.ACTION_MOVE:
                // Drags present moving frames: the touch
                // posts a commit and the pacer fires on it,
                // instead of waiting for the lift.
                worker.execute(() -> {
                    bridge.nativeTouchMove(x, y);
                    presentAttempt();
                });
                return true;
            case MotionEvent.ACTION_UP:
                touchPending.incrementAndGet();
                worker.execute(() -> {
                  try {
                    tapDiag("touch up executing square=(" + x + "," + y + ")");
                    int pressed = bridge.nativeTouchUp(x, y);
                    tapDiag("touch up pressed=" + pressed);
                    renderAndShow();
                    if (pressed == 1) {
                        int taps;
                        if (bridge.nativeWindowIsGuest() != 0) {
                            taps = bridge.nativeGuestPressCount();
                        } else {
                            int buttonId = bridge.nativeDemoButtonId();
                            taps = buttonId >= 0 ? bridge.nativeButtonTapCount(buttonId) : -1;
                        }
                        runOnUiThread(() -> {
                            tapChip.setText("Button pressed  ·  Tap count: " + taps);
                            tapChip.setVisibility(View.VISIBLE);
                        });
                    }
                  } finally {
                    touchPending.decrementAndGet();
                  }
                });
                return true;
            case MotionEvent.ACTION_CANCEL:
                worker.execute(() -> {
                    bridge.nativeTouchCancel(x, y);
                    presentAttempt();
                });
                return true;
            default:
                return false;
        }
    }

    // ------------------------------------------------------------ Import

    @Override
    protected void onActivityResult(int requestCode, int resultCode, Intent data) {
        super.onActivityResult(requestCode, resultCode, data);
        if (requestCode != PICK_IPA || resultCode != RESULT_OK || data == null) {
            return;
        }
        Uri uri = data.getData();
        if (uri == null) {
            return;
        }
        try {
            getContentResolver().takePersistableUriPermission(
                    uri, Intent.FLAG_GRANT_READ_URI_PERMISSION);
        } catch (SecurityException ignored) {
            // Some pickers do not offer a persistable grant; the
            // read below still works with the transient one.
        }
        worker.execute(() -> importIpa(uri));
    }

    private void importIpa(Uri uri) {
        runOnUiThread(() -> {
            showHome();
            homeView.setInstalling(true);
            homeView.setInstallProgress("waiting", 0f);
            homeView.showNotice("Installing…");
        });
        // Copy the picked document into app-owned storage
        // first: the native side only ever receives a real
        // filesystem path, and the copy streams instead of
        // holding the whole IPA in memory.
        File copied = new File(new File(getCacheDir(), "imports"),
                "import-" + System.currentTimeMillis() + ".ipa");
        try {
            copyPickedDocument(uri, copied, fraction -> runOnUiThread(
                    () -> homeView.setInstallProgress("loading", fraction)));
        } catch (IOException e) {
            runOnUiThread(() -> homeView.setInstalling(false));
            showError("Import failed", "Could not read the picked file: " + e.getMessage());
            return;
        }
        try {
            Bitmap icon = AppLibrary.extractIconBitmap(copied);
            if (icon != null) {
                runOnUiThread(() -> homeView.setInstallIcon(icon));
            }
            runOnUiThread(() -> homeView.setInstallProgress("installing", 0.2f));
            bridge.nativeSetSandboxDir(importSandboxDir().getAbsolutePath());
            int loaded = bridge.nativeInspectIpaFile(copied.getAbsolutePath());
            if (loaded != 0) {
                runOnUiThread(() -> homeView.setInstalling(false));
                showError("IPA load failed",
                        IpaImport.loadErrorMessage(bridge.nativeLoadError(), loaded));
                return;
            }
            ipaLoaded = true;
            audio.start();
            runOnUiThread(() -> homeView.setInstallProgress("installing", 0.7f));
            String[] info = parseAppInfo(bridge.nativeLastAppInfo());
            AppLibrary.Entry added;
            try {
                added = library.add(copied, info[0], info[1], info[2]);
            } catch (IOException e) {
                runOnUiThread(() -> homeView.setInstalling(false));
                showError("Import failed", "Could not store the IPA: " + e.getMessage());
                return;
            }
            runOnUiThread(() -> homeView.setInstallProgress("installing", 1f));
            refreshHome();
            boolean metalCpu = added.usesMetal() && !gpuResult.gpuUsable();
            runOnUiThread(() -> {
                homeView.setInstalling(false);
                homeView.showNotice(metalCpu
                        ? "App installed. Metal apps use CPU rendering on this GPU."
                        : "App installed.");
            });
            String importDiagnostics = bridge.nativeLoadFailure();
            lastLaunchDiagnostics = importDiagnostics == null ? "" : importDiagnostics;
            lastLaunchName = info[0];
            currentEntry = added;
            runtimeStatus = bridge.nativeWindowIsGuest() != 0
                    ? "Runtime ready. Guest proof program returned 42."
                    : added.name + " is loaded. The frame shows a runtime "
                            + "placeholder window. " + lastLaunchDiagnostics;
        } finally {
            //noinspection ResultOfMethodCallIgnored
            copied.delete();
        }
    }

    /** Opens a picked document (Downloads {@code msf:} ids included) and copies it to {@code dest}. */
    private void copyPickedDocument(Uri uri, File dest, IpaImport.Progress progress)
            throws IOException {
        InputStream in = openUriStream(uri);
        long total = queryUriSize(uri);
        try (InputStream stream = in) {
            IpaImport.copyToFile(stream, dest, total, progress);
        }
    }

    private InputStream openUriStream(Uri uri) throws IOException {
        try {
            InputStream in = getContentResolver().openInputStream(uri);
            if (in != null) {
                return in;
            }
            throw new IOException("the provider returned no stream");
        } catch (IOException | SecurityException first) {
            ParcelFileDescriptor descriptor = getContentResolver().openFileDescriptor(uri, "r");
            if (descriptor != null) {
                return new FileInputStream(descriptor.getFileDescriptor());
            }
            throw first instanceof IOException
                    ? (IOException) first
                    : new IOException(first.getMessage());
        }
    }

    private long queryUriSize(Uri uri) {
        try (android.database.Cursor cursor = getContentResolver().query(
                uri, new String[]{android.provider.OpenableColumns.SIZE}, null, null, null)) {
            if (cursor != null && cursor.moveToFirst()) {
                return cursor.getLong(0);
            }
        } catch (Exception ignored) {
            // Size unknown: progress stays at the waiting stage.
        }
        return -1;
    }

    // ------------------------------------------------------------ Helpers

    private void showError(String title, String message) {
        showGlassAlert(title, message == null ? "" : message,
                new String[]{"OK"}, new boolean[]{false}, new Runnable[]{null});
    }

    private String appVersion() {
        try {
            PackageInfo info = getPackageManager().getPackageInfo(getPackageName(), 0);
            return info.versionName == null ? "" : info.versionName;
        } catch (Exception e) {
            return "";
        }
    }

    private int dp(int value) {
        return Math.round(value * getResources().getDisplayMetrics().density);
    }

    @Override
    protected void onDestroy() {
        activityResumed = false;
        runnerVisible = false;
        applyKeepScreenOn();
        GuestForegroundService.stop(this);
        if (haptics != null) {
            haptics.stop();
        }
        audio.stop();
        worker.execute(bridge::nativeShutdown);
        worker.shutdown();
        super.onDestroy();
    }
}
