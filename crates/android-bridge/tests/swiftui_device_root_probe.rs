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
        for _ in 0..4 {
            session.tick(100).expect("relaunch tick");
        }
        let (w, h, frame) = session.render_frame(780, 1688).expect("relaunch frame");
        eprintln!(
            "relaunch post-tick dispatches={} guest_imp={}",
            session.dispatch_count(),
            session.guest_imp_calls()
        );
        // Increment tap with no tick after it, the exact
        // launcher sequence: touch down/up, then render.
        // v0.173.0 left Count at 0 here because nothing
        // on Android drained the CFRunLoop observer
        // SwiftUI defers its transaction flush to; the
        // presented frame must run that turn itself.
        let clusters = dark_clusters(w, h, &frame);
        let button = clusters.last().expect("Increment cluster");
        let cx = (button.0 + button.2) as f32 / 2.0 * (390.0 / w as f32);
        let cy = (button.1 + button.3) as f32 / 2.0 * (844.0 / h as f32);
        use android_bridge::touch::TouchPhase;
        session.touch_window(TouchPhase::Down, cx, cy).expect("touch down");
        session.touch_window(TouchPhase::Up, cx, cy).expect("touch up");
        let (_w2, _h2, frame2) = session.render_frame(780, 1688).expect("tapped frame");
        let changed = frame.iter().zip(frame2.iter()).filter(|(a, b)| a != b).count();
        eprintln!("after tap no tick: changed bytes {changed}");
        assert!(changed > 50, "Count changes after Increment tap with no tick (changed {changed})");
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
