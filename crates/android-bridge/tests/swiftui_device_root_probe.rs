//! Device-root regression: launch the SwiftUI fixture
//! against the exact image the APK ships (guest-system
//! tree with the guest-components tree overlaid), with no
//! survey stub closure, mirroring the tester sequence
//! that crashed on v0.156.0 (UIKit fixture first, SwiftUI
//! fixture second in one process, SIGSEGV on the load
//! thread). Root cause was guest UIKit
//! `UIGestureRecognizer.initWithTarget:action:` calling
//! `[self init]`: a SwiftUI-framework subclass init that
//! calls `super initWithTarget:action:` recursed until
//! the bridge callback stack exhausted. The qemu fixture
//! probe merges the stub closure and stayed green because
//! its guest UIKit build predates the gesture slice.
//!
//! The sequence below also covers the v0.158.0/v0.161.0
//! tester crash: import load of the SwiftUI fixture
//! succeeded (tile appeared) but the tile-tap relaunch of
//! the same IPA died SIGSEGV (SI_KERNEL, fault addr 0,
//! all-zero context) on the launcher worker thread. The
//! 16 MB worker-stack fix shipped in v0.161.0 did not cure
//! it, ruling stack size out. Root cause: the SwiftUI
//! images (fixture executable, guest SwiftUI framework,
//! libswiftCore) use chained authenticated fixups, and
//! under the emulator's ndk_translation the synthetic
//! HWCAP claims FEAT_PAuth while PAC execution is not
//! faithful, so host-signed fixups fail guest
//! authentication (`autia`/`blraa`) and the translator
//! kills the process. Guest UIKit uses classic binds and
//! never authenticates, which is why it passes on the same
//! APK. `guest_memory::pac::host_hwcaps` now masks the
//! PAC/LRCPC bits off under binary translators, so images
//! load unsigned with PAC instructions rewritten plain.
//! Qemu executes PAC faithfully and is unaffected; run
//! this probe under `qemu-aarch64-static -cpu cortex-a57`
//! (no PAC) to exercise the same plain path the emulator
//! now takes. SWIFTUI_PROBE_STACK_KB still reproduces the
//! small-stack shape locally.

use std::path::{Path, PathBuf};

fn fixture_path() -> PathBuf {
    std::env::var_os("SWIFT_FIXTURE_IPA")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/SwiftUIFixture.ipa")
        })
}

fn components_dir() -> PathBuf {
    std::env::var_os("GUEST_COMPONENTS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../../guest-components-image/guest-image")
        })
}

fn link_tree_force(from: &Path, into: &Path) {
    let _ = std::fs::create_dir_all(into);
    let Ok(entries) = std::fs::read_dir(from) else {
        return;
    };
    for entry in entries.flatten() {
        let src = entry.path();
        let dst = into.join(entry.file_name());
        if src.is_dir() {
            link_tree_force(&src, &dst);
        } else {
            let _ = std::fs::remove_file(&dst);
            #[cfg(unix)]
            let _ = std::os::unix::fs::symlink(&src, &dst);
            #[cfg(not(unix))]
            let _ = std::fs::copy(&src, &dst);
        }
    }
}

fn device_root() -> Option<PathBuf> {
    let components = components_dir();
    let guest_system = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tools/guest-dylib/guest-system");
    if !components.join("usr/lib/swift/libswiftCore.dylib").is_file()
        || !guest_system.join("System/Library/Frameworks/UIKit.framework/UIKit").is_file()
    {
        eprintln!("device root inputs missing; probe skipped");
        return None;
    }
    let root = std::env::temp_dir().join(format!("swift-device-image-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).ok()?;
    link_tree_force(&guest_system, &root);
    link_tree_force(&components, &root);
    Some(root)
}

fn run_device_sequence() {
    let Some(root) = device_root() else {
        return;
    };
    // Tester sequence: guest UIKit fixture first in this
    // process, session dropped, then the SwiftUI fixture.
    let uikit_ipa = std::fs::read(
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/guest-uikit-app.ipa"),
    )
    .expect("guest-uikit-app.ipa fixture present");
    {
        let first = android_bridge::hle_dispatch::launch_real_ipa_session_with_system(
            &uikit_ipa,
            Some(root.as_path()),
        )
        .expect("uikit fixture session launch on device root");
        let report = first.report().clone();
        eprintln!("first launch fatal={:?}", report.fatal);
        assert!(report.fatal.is_none(), "first launch fatal: {:?}", report.fatal);
    }
    let ipa = std::fs::read(fixture_path()).expect("SwiftUIFixture.ipa fixture present");
    let mut session =
        android_bridge::hle_dispatch::launch_real_ipa_session_with_system(&ipa, Some(root.as_path()))
            .expect("swift fixture session launch on device root");
    let report = session.report().clone();
    eprintln!("system images: {}", report.system_images.len());
    eprintln!("unresolved: {:?}", report.unresolved_symbols);
    eprintln!("initializers: {}/{}", report.initializers_run, report.initializers_found);
    eprintln!("dispatches: {}", report.dispatch_count);
    eprintln!("unknown: {:?}", report.unknown_dispatches);
    eprintln!("fatal: {:?}", report.fatal);
    assert!(report.fatal.is_none(), "no fatal on device root: {:?}", report.fatal);
    assert!(
        report.unresolved_symbols.is_empty(),
        "every import binds on device root: {:?}",
        report.unresolved_symbols
    );
    #[cfg(target_arch = "aarch64")]
    {
        assert!(report.executed, "guest code executed");
        assert!(session.window_is_guest(), "guest window is key and visible");
        for _ in 0..4 {
            session.tick(100).expect("tick");
        }
        eprintln!(
            "post-tick dispatches={} guest_imp={} unknown={:?}",
            session.dispatch_count(),
            session.guest_imp_calls(),
            session.unknown_dispatches()
        );
        let (_w, _h, _frame) = session.render_frame(780, 1688).expect("initial frame");
        // CoreText is not in the shipped image, so Foundation's
        // adaptive-glyph bridging dispatches unknown; every
        // other dispatch must resolve.
        let unknown = session.unknown_dispatches();
        let unexpected: Vec<_> = unknown
            .iter()
            .filter(|(class, _)| class != "NSAdaptiveImageGlyph")
            .collect();
        assert!(
            unexpected.is_empty(),
            "only NSAdaptiveImageGlyph dispatches unknown: {unknown:?}"
        );
    }
    // Tester tile-tap sequence (v0.158.0 emulator crash):
    // the import load above already ran this fixture in
    // this process. The launcher then drops that session
    // and loads the same IPA again for the tile tap. That
    // second load died on device with SIGSEGV pc=0 on the
    // load thread while this probe passed with one load.
    drop(session);
    let mut session =
        android_bridge::hle_dispatch::launch_real_ipa_session_with_system(&ipa, Some(root.as_path()))
            .expect("swift fixture session relaunch on device root");
    let report = session.report().clone();
    eprintln!("relaunch fatal: {:?}", report.fatal);
    assert!(report.fatal.is_none(), "no fatal on relaunch: {:?}", report.fatal);
    #[cfg(target_arch = "aarch64")]
    {
        assert!(report.executed, "guest code executed on relaunch");
        assert!(session.window_is_guest(), "guest window on relaunch");
        // Guest-PC recorder: the trampoline stamps every
        // entry, so the fault log can name the guest
        // function running when a null branch kills the
        // process under a binary translator.
        let last = native_executor::guest_pc_recorder::last_entry()
            .expect("guest entries recorded by the trampoline");
        assert_ne!(last.pc, 0, "recorded guest pc is never null");
        assert!(
            !native_executor::guest_pc_recorder::recorded_entries().is_empty(),
            "recorder ring populated"
        );
        eprintln!("recorder last pc={:#x} depth={}", last.pc, last.depth);
        // Exact launcher sequence from here: Android never
        // calls tick(). loadAndShow renders the 1170x2532
        // canvas at once, the frame loop polls
        // present_if_due at vsync, touch down runs
        // present_if_due, touch up renders directly.
        // v0.173.0 left Count at 0 because nothing drained
        // the CFRunLoop observer SwiftUI defers its
        // transaction flush to; v0.174.0 still left it at
        // 0 on the emulator while this probe passed with
        // ticks before the tap, touch_window guest points,
        // and no present between down and up.
        let (w, h, frame) = session.render_frame(1170, 2532).expect("relaunch frame");
        eprintln!(
            "relaunch launcher-sequence dispatches={} guest_imp={} window={:?}",
            session.dispatch_count(),
            session.guest_imp_calls(),
            session.window_size()
        );
        let clusters = dark_clusters(w, h, &frame);
        // Button-visible gate: title, three rows, Count, and
        // Increment are six dark row clusters. The
        // v0.177.0/v0.178.0 image (OpenSwiftUI 0.20.0, Button
        // an Empty stub) rendered five: no Increment cluster
        // and no attached gesture recognizers.
        eprintln!("dark clusters: {}", clusters.len());
        assert!(
            clusters.len() >= 6,
            "Increment button visible ({} dark clusters, want >= 6)",
            clusters.len()
        );
        eprintln!(
            "gesture recognizers attached: {}",
            session.gesture_recognizer_count()
        );
        assert!(
            session.gesture_recognizer_count() > 0,
            "gesture recognizers attached to hosting view"
        );
        let button = clusters.last().expect("Increment cluster");
        let (mut cx, mut cy) = (
            (button.0 + button.2) as f32 / 2.0 * (390.0 / w as f32),
            (button.1 + button.3) as f32 / 2.0 * (844.0 / h as f32),
        );
        // GD07 centre-tap override: SWIFTUI_PROBE_TAP_GUEST=195,457
        // taps that exact guest point instead of the cluster centre.
        let tap_override = std::env::var("SWIFTUI_PROBE_TAP_GUEST").ok();
        if let Some(spec) = &tap_override {
            let mut parts = spec.split(',');
            cx = parts.next().unwrap_or("195").parse().unwrap_or(195.0);
            cy = parts.next().unwrap_or("457").parse().unwrap_or(457.0);
            eprintln!("tap override guest=({cx:.1},{cy:.1})");
        }
        // The launcher maps the screen tap (455,1277 on the
        // 1080x2400 tester panel, Increment text center)
        // through GuestFrameTransform.screenToSquareInRect
        // into 200-point square coordinates; touch_square
        // converts back to window points. Reproduce that
        // square point from the rendered cluster center:
        // scale = min(200/390, 200/844), x offset centers
        // the 390-wide window in the square.
        let scale = (200.0f32 / 390.0).min(200.0 / 844.0);
        let sx = (200.0 - 390.0 * scale) / 2.0 + cx * scale;
        let sy = cy * scale;
        eprintln!("Increment guest=({cx:.1},{cy:.1}) square=({sx:.2},{sy:.2})");
        eprintln!(
            "recognizer targets recorded: {}",
            session.gesture_target_count()
        );
        if tap_override.is_none() {
            assert!(
                (sx - 92.7).abs() < 3.0 && (sy - 106.6).abs() < 3.0,
                "square point matches tester screen tap mapping (got {sx:.2},{sy:.2})"
            );
        }
        use android_bridge::touch::TouchPhase;
        // Emulator first-tap shape: seconds of idle wait
        // (vsync present polls, no renders, no ticks)
        // between launch render and the first tap.
        // SWIFTUI_PROBE_DELAY_SECS reproduces the v0.186.0
        // tester wait; default keeps the immediate tap.
        if let Ok(secs) = std::env::var("SWIFTUI_PROBE_DELAY_SECS") {
            let secs: u64 = secs.parse().unwrap_or(0);
            eprintln!("delaying first tap {secs}s with present polls");
            for _ in 0..secs * 10 {
                let _ = session.present_if_due(1170, 2532);
                std::thread::sleep(std::time::Duration::from_millis(100));
            }
        }
        session
            .touch_square(TouchPhase::Down, sx, sy)
            .expect("touch down");
        // ACTION_DOWN handler: presentAttempt() right after.
        let _ = session.present_if_due(1170, 2532);
        session.touch_square(TouchPhase::Up, sx, sy).expect("touch up");
        // ACTION_UP handler: renderAndShow() directly.
        let (_w2, _h2, frame2) = session.render_frame(1170, 2532).expect("tapped frame");
        let changed = frame.iter().zip(frame2.iter()).filter(|(a, b)| a != b).count();
        eprintln!("after launcher-sequence tap: changed bytes {changed}");
        assert!(
            changed > 50,
            "Count changes after Increment tap in launcher sequence (changed {changed})"
        );
        // Emulator timing shape: seconds of vsync present
        // polls before the tap, then a present poll between
        // down and up. present_if_due must suppress the
        // between-phases render (layout there can replace
        // the recognizer that saw began, and the render
        // starves the queued touch-up on the single
        // worker), and the second tap must still land.
        for _ in 0..30 {
            let _ = session.present_if_due(1170, 2532);
        }
        // Emulator wait shape (v0.184.0 tester): seconds of
        // real time pass between launch render and the tap
        // while the synthetic frame clock barely advances.
        // The touch timestamp must still share the guest
        // CACurrentMediaTime epoch, or SwiftUI's gesture
        // graph fails the phase on began (setState
        // cancelled) and Count stays put.
        std::thread::sleep(std::time::Duration::from_secs(3));
        let (_w3, _h3, frame3) = session.render_frame(1170, 2532).expect("pre second tap");
        session
            .touch_square(TouchPhase::Down, sx, sy)
            .expect("second touch down");
        assert!(
            session.present_if_due(1170, 2532).is_none(),
            "present suppressed between touch down and up"
        );
        session
            .touch_square(TouchPhase::Up, sx, sy)
            .expect("second touch up");
        let (_w4, _h4, frame4) = session.render_frame(1170, 2532).expect("second tapped frame");
        let changed2 = frame3.iter().zip(frame4.iter()).filter(|(a, b)| a != b).count();
        eprintln!("after emulator-timing tap: changed bytes {changed2}");
        assert!(
            changed2 > 50,
            "Count changes after emulator-timing tap (changed {changed2})"
        );
    }
}

#[test]
fn swiftui_fixture_runs_on_device_root() {
    // Device-path fidelity: the launcher loads and ticks
    // guest sessions on a Java pool thread with a ~1 MB
    // native stack, not the test main thread. Run the
    // whole sequence there when SWIFTUI_PROBE_STACK_KB is
    // set; host dispatch nesting depth must fit it.
    match std::env::var("SWIFTUI_PROBE_STACK_KB") {
        Ok(kb) => {
            let bytes = kb.parse::<usize>().unwrap_or(1024) * 1024;
            let handle = std::thread::Builder::new()
                .stack_size(bytes)
                .spawn(run_device_sequence)
                .expect("spawn probe thread");
            handle.join().expect("probe thread panicked");
        }
        Err(_) => run_device_sequence(),
    }
}

/// Group dark (text-like) pixels into row clusters:
/// (x0, y0, x1, y1, dark_count) per cluster, top to bottom.
fn dark_clusters(w: u32, h: u32, rgba: &[u8]) -> Vec<(u32, u32, u32, u32, usize)> {
    let dark = |x: u32, y: u32| -> bool {
        let i = ((y * w + x) * 4) as usize;
        rgba[i] < 100 && rgba[i + 1] < 100 && rgba[i + 2] < 100
    };
    let mut clusters: Vec<(u32, u32, u32, u32, usize)> = Vec::new();
    let mut y = 0;
    while y < h {
        let mut row_dark = 0usize;
        for x in 0..w {
            if dark(x, y) {
                row_dark += 1;
            }
        }
        if row_dark < 3 {
            y += 1;
            continue;
        }
        let y0 = y;
        let (mut x0, mut x1, mut count) = (w, 0u32, 0usize);
        while y < h {
            let mut rd = 0usize;
            for x in 0..w {
                if dark(x, y) {
                    rd += 1;
                    x0 = x0.min(x);
                    x1 = x1.max(x);
                }
            }
            if rd < 3 {
                break;
            }
            count += rd;
            y += 1;
        }
        clusters.push((x0, y0, x1, y - 1, count));
    }
    clusters
}
