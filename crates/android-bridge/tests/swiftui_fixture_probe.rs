//! P2 integration proof: the Swift fixture app runs end to
//! end through the real loader against the merged guest
//! system image (P2 Swift/Foundation components + P3 survey
//! stubs + guest libSystem) and prints its computed result.
//!
//! The P2 components image is a CI artifact, never
//! committed: download the `guest-components` artifact from
//! the Build guest components workflow and unpack
//! `guest-image.tar.gz` at `~/workspace/guest-components-image/`
//! (or point `GUEST_COMPONENTS_DIR` at the unpacked root).
//! The P3 stub image comes from
//! `tools/guest-dylib/build-all-stubs.sh`. The probe merges
//! both trees with symlinks into a temp root, so the 109 MB
//! components image is never duplicated. Without either
//! input the probe skips, matching `guest_erofs_probe`.
//!
//! Host asserts cover discovery and binding; execution
//! asserts run under qemu-aarch64.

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

fn stub_image_dir() -> PathBuf {
    std::env::var_os("GUEST_IMAGE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/guest-dylib/guest-image")
        })
}

fn link_tree(from: &Path, into: &Path) {
    // The destination directory itself must exist before
    // file symlinks land in it; framework bundles linked
    // directly (link_stub_tree) otherwise lose every file.
    let _ = std::fs::create_dir_all(into);
    let Ok(entries) = std::fs::read_dir(from) else {
        return;
    };
    for entry in entries.flatten() {
        let src = entry.path();
        let dst = into.join(entry.file_name());
        if src.is_dir() {
            let _ = std::fs::create_dir_all(&dst);
            link_tree(&src, &dst);
        } else if !dst.exists() {
            #[cfg(unix)]
            let _ = std::os::unix::fs::symlink(&src, &dst);
            #[cfg(not(unix))]
            let _ = std::fs::copy(&src, &dst);
        }
    }
}

/// Frameworks in the fixture's dependency closure. The full
/// stub image carries 200+ survey frameworks; binding all of
/// them under qemu takes tens of minutes of emulated host
/// code and proves nothing about the fixture, whose dyld
/// closure is what a real launch loads. The full-image bind
/// is verified on the host (SWIFT_FIXTURE_FULL_IMAGE=1).
const CLOSURE_FRAMEWORKS: &[&str] = &[
    "Foundation",
    "CoreFoundation",
    "Combine",
    "UIKit",
    "CoreGraphics",
    "QuartzCore",
    "CoreText",
    "ImageIO",
    "CoreServices",
    "CFNetwork",
    "Security",
    "SystemConfiguration",
    "CoreData",
    "CoreLocation",
    "UniformTypeIdentifiers",
    "Metal",
    "AVFoundation",
    "CoreMedia",
    "CoreVideo",
    "CoreAudio",
    "AudioToolbox",
    "Accelerate",
    "simd",
    "Accessibility",
    "CoreTransferable",
    "Network",
];

fn link_stub_tree(stubs: &Path, into: &Path) {
    if std::env::var_os("SWIFT_FIXTURE_FULL_IMAGE").is_some() {
        link_tree(stubs, into);
        return;
    }
    // Root files (stub-classes.txt) and usr/ come across
    // whole; frameworks are filtered to the closure.
    let Ok(entries) = std::fs::read_dir(stubs) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let src = entry.path();
        if name == "System" {
            let frameworks = src.join("Library/Frameworks");
            let dst_frameworks = into.join("System/Library/Frameworks");
            let _ = std::fs::create_dir_all(&dst_frameworks);
            if let Ok(framework_entries) = std::fs::read_dir(&frameworks) {
                for framework in framework_entries.flatten() {
                    let dir_name = framework.file_name().to_string_lossy().to_string();
                    let stem = dir_name.trim_end_matches(".framework");
                    if CLOSURE_FRAMEWORKS.contains(&stem) {
                        link_tree(&framework.path(), &dst_frameworks.join(&dir_name));
                    }
                }
            }
            // Non-framework System content (Library/PrivateFrameworks
            // is skipped with the closure filter).
            let library = src.join("Library");
            if let Ok(library_entries) = std::fs::read_dir(&library) {
                for item in library_entries.flatten() {
                    if item.file_name() != "Frameworks" && item.file_name() != "PrivateFrameworks" {
                        link_tree(&item.path(), &into.join("System/Library").join(item.file_name()));
                    }
                }
            }
        } else if src.is_dir() {
            link_tree(&src, &into.join(&name));
        } else {
            let dst = into.join(&name);
            if !dst.exists() {
                #[cfg(unix)]
                let _ = std::os::unix::fs::symlink(&src, &dst);
                #[cfg(not(unix))]
                let _ = std::fs::copy(&src, &dst);
            }
        }
    }
}

/// Merge the P3 stub image and the P2 components image into
/// one system root. P2 wins on shared paths (its C libraries
/// are the real builds); P3 supplies the framework stubs,
/// guest UIKit/Foundation dylibs, libSystem, and
/// stub-classes.txt.
fn merged_root() -> Option<PathBuf> {
    let components = components_dir();
    let stubs = stub_image_dir();
    if !components.join("usr/lib/swift/libswiftCore.dylib").is_file()
        || !stubs.join("usr/lib/libSystem.B.dylib").is_file()
    {
        eprintln!(
            "guest components or stub image missing ({} / {}); probe skipped",
            components.display(),
            stubs.display()
        );
        return None;
    }
    let root = std::env::temp_dir().join(format!("swift-guest-image-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).ok()?;
    // Components first: link_tree keeps the first writer, so
    // real component frameworks (Combine, SwiftUI) shadow
    // their survey stubs; the stub tree fills the rest. The
    // repo guest-system tree carries the real guest dylibs
    // (Combine, UIKit, QuartzCore, WebKit, AVFoundation)
    // that the P3 stub image only surveys, so it links
    // between components and stubs: a SwiftUI typeref's
    // indirect symbolic reference to a Combine descriptor
    // must land on the real descriptor, not a bulk trap.
    link_tree(&components, &root);
    let guest_system = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tools/guest-dylib/guest-system");
    if guest_system.is_dir() {
        link_tree(&guest_system, &root);
    }
    link_stub_tree(&stubs, &root);
    Some(root)
}

#[test]
fn swiftui_fixture_runs_on_guest_components() {
    let Some(root) = merged_root() else {
        return;
    };
    let ipa = std::fs::read(fixture_path()).expect("SwiftFixture.ipa fixture present");
    let mut session =
        android_bridge::hle_dispatch::launch_real_ipa_session_with_system(&ipa, Some(root.as_path()))
            .expect("swift fixture session launch");
    let report = session.report().clone();

    eprintln!("system images: {} loaded", report.system_images.len());
    eprintln!("system skipped (wrong arch): {:?}", report.system_skipped_images);
    for name in &report.system_images {
        if name.contains("swift") || name.contains("libSystem") || name.contains("libc++") {
            eprintln!("  image {name}");
        }
    }
    eprintln!("system bound symbols: {}", report.system_bound_symbols.len());
    eprintln!("bulk bound symbols: {:?}", report.bulk_bound_symbols);
    eprintln!("unresolved: {:?}", report.unresolved_symbols);
    eprintln!("initializers: {}/{}", report.initializers_run, report.initializers_found);
    eprintln!("dispatches: {}", report.dispatch_count);
    eprintln!("guest IMP calls: {}", report.guest_imp_calls);
    eprintln!("unknown: {:?}", report.unknown_dispatches);
    eprintln!("traps: {:?}", report.traps);
    eprintln!("fatal: {:?}", report.fatal);
    eprintln!("main_return: {:?}", report.main_return);
    eprintln!("log lines: {:?}", report.log_lines);
    eprintln!("guest open paths: {:?}", report.guest_open_paths);
    assert!(
        report
            .system_images
            .iter()
            .any(|n| n == "/System/Library/Frameworks/SwiftUI.framework/SwiftUI"),
        "guest SwiftUI loaded from the components image"
    );
    assert!(
        report
            .system_images
            .iter()
            .any(|n| n == "/usr/lib/swift/libswiftFoundation.dylib"),
        "guest Foundation loaded from the components image"
    );
    assert!(
        report
            .system_bound_symbols
            .iter()
            .any(|s| s.contains("s7SwiftUI")),
        "fixture binds SwiftUI symbols into the guest dylib: {:?}",
        report.system_bound_symbols.len()
    );
    assert!(report.fatal.is_none(), "no fatal: {:?}", report.fatal);
    assert!(
        report.unresolved_symbols.is_empty(),
        "every import binds: {:?}",
        report.unresolved_symbols
    );

    #[cfg(target_arch = "aarch64")]
    {
        assert!(report.executed, "guest code executed");
        assert!(session.window_is_guest(), "guest window is key and visible");
        assert_eq!(session.window_size(), (390.0, 844.0));
        assert!(session.unknown_dispatches().is_empty(), "0 unknown dispatches");


        for _ in 0..4 {
            session.tick(100).expect("tick");
        }
        eprintln!("post-tick dispatches={} guest_imp={} unknown={:?}", session.dispatch_count(), session.guest_imp_calls(), session.unknown_dispatches());
        let stats = session.ui_stats();
        eprintln!("labels: {:?}", stats.label_texts);
        eprintln!("buttons: {}", stats.buttons);
        eprintln!("button rects: {:?}", session.button_rects());
        eprintln!("label rects: {:?}", session.label_rects());

        let (w, h, frame) = session.render_frame(780, 1688).expect("initial frame");
        let clusters = dark_clusters(w, h, &frame);
        eprintln!("dark clusters (x0,y0,x1,y1,count): {clusters:?}");
        assert!(
            clusters.len() >= 3,
            "SwiftUI rows + count + button render as content clusters: {clusters:?}"
        );
        let total_dark: usize = clusters.iter().map(|c| c.4).sum();
        assert!(total_dark > 200, "rendered text pixels present: {total_dark}");

        // The Increment button is the lowest content cluster.
        let button = clusters.last().expect("button cluster");
        let cx = (button.0 + button.2) as f32 / 2.0 * (390.0 / w as f32);
        let cy = (button.1 + button.3) as f32 / 2.0 * (844.0 / h as f32);
        eprintln!("tapping button cluster at window ({cx}, {cy})");
        let before = session.dispatch_count();
        tap(&mut session, cx, cy);
        // No tick after the tap: the Android launcher
        // only renders after a touch, so the presented
        // frame itself must run the run loop turn that
        // flushes the SwiftUI transaction. Ticking here
        // hid the v0.173.0 emulator tap no-fire.
        let (_w2, _h2, frame2) = session.render_frame(780, 1688).expect("tapped frame");
        let changed = frame
            .iter()
            .zip(frame2.iter())
            .filter(|(a, b)| a != b)
            .count();
        eprintln!(
            "after tap: dispatches {} -> {}, guest presses {}, changed bytes {}",
            before,
            session.dispatch_count(),
            session.guest_presses(),
            changed
        );
        eprintln!("labels after tap: {:?}", session.ui_stats().label_texts);
        assert!(
            changed > 50,
            "Count text changes after Increment tap (changed bytes {changed})"
        );
        // The Increment label must persist after the tap:
        // v0.241.0 tester showed Count 0->1 with the label
        // row gone (5 dark rows, layout slot intact).
        let clusters2 = dark_clusters(_w2, _h2, &frame2);
        eprintln!("dark clusters after tap: {clusters2:?}");
        assert_eq!(
            clusters2.len(),
            clusters.len(),
            "Increment label row persists after tap: before {clusters:?} after {clusters2:?}"
        );
        assert!(
            session.unknown_dispatches().is_empty(),
            "0 unknown dispatches after tap: {:?}",
            session.unknown_dispatches()
        );
        // Second tap mid-animation: v0.283.0 tester crashed
        // (SIGSEGV in IAGGraphGetValue -> Graph::index_of_input
        // on a PROT_NONE graph-data page) on tap2 touch-up,
        // executed after only a few post-tap1 frames on a slow
        // worker, while v0.281.0/v0.282.0 passed Count 3. Tap
        // again after 4 frames, before the touch window ends,
        // so a repeat crash kills this test process instead of
        // only showing on the emulator.
        let mut frame_mid = frame2.clone();
        for _ in 0..4 {
            let (_wm, _hm, next) = session.render_frame(780, 1688).expect("mid-animation frame");
            frame_mid = next;
        }
        tap(&mut session, cx, cy);
        let (_w3, _h3, frame3) = session.render_frame(780, 1688).expect("second tapped frame");
        let changed2 = frame_mid
            .iter()
            .zip(frame3.iter())
            .filter(|(a, b)| a != b)
            .count();
        eprintln!(
            "after tap2: guest presses {}, changed bytes {}, labels {:?}",
            session.guest_presses(),
            changed2,
            session.ui_stats().label_texts
        );
        let clusters3 = dark_clusters(_w3, _h3, &frame3);
        eprintln!("dark clusters after tap2: {clusters3:?}");
        assert_eq!(
            clusters3.len(),
            clusters.len(),
            "Increment label row persists after tap2: before {clusters:?} after {clusters3:?}"
        );
        assert!(
            session.unknown_dispatches().is_empty(),
            "0 unknown dispatches after tap2: {:?}",
            session.unknown_dispatches()
        );
        // Full-fidelity hosting: the guest window reports a
        // foreground UIWindowScene (_windowHostingScene), so
        // SwiftUI creates its CADisplayLink update cycle
        // instead of the timer/async fallback that dropped
        // the Increment label on device (v0.248.0 tester:
        // display_links=0 in every run-loop turn). Present
        // the touch window out and the label row must stay.
        let mut frame_n = frame3;
        for _ in 0..18 {
            let (_wn, _hn, next) = session.render_frame(780, 1688).expect("touch window frame");
            frame_n = next;
        }
        let (links, _active) = session.display_link_count();
        eprintln!("display links after tap: total={links} active={_active}");
        assert!(
            links > 0,
            "SwiftUI hosting display link registered (foreground scene)"
        );
        let clusters_n = dark_clusters(_w2, _h2, &frame_n);
        eprintln!("dark clusters after touch window: {clusters_n:?}");
        assert_eq!(
            clusters_n.len(),
            clusters.len(),
            "Increment label row persists through touch window: before {clusters:?} after {clusters_n:?}"
        );
        // Third tap after the touch window, matching the
        // tester Count 3 sequence.
        tap(&mut session, cx, cy);
        let (_w4, _h4, frame4) = session.render_frame(780, 1688).expect("third tapped frame");
        eprintln!(
            "after tap3: guest presses {}, labels {:?}",
            session.guest_presses(),
            session.ui_stats().label_texts
        );
        let clusters4 = dark_clusters(_w4, _h4, &frame4);
        eprintln!("dark clusters after tap3: {clusters4:?}");
        assert_eq!(
            clusters4.len(),
            clusters.len(),
            "Increment label row persists after tap3: before {clusters:?} after {clusters4:?}"
        );
        assert!(
            session.unknown_dispatches().is_empty(),
            "0 unknown dispatches after tap3: {:?}",
            session.unknown_dispatches()
        );
        eprintln!(
            "SwiftUI execution proof: {} dispatches, {} guest IMP calls",
            session.dispatch_count(),
            session.guest_imp_calls()
        );
    }
}

fn tap(session: &mut android_bridge::hle_dispatch::RealAppSession, x: f32, y: f32) {
    use android_bridge::touch::TouchPhase;
    session.touch_window(TouchPhase::Down, x, y).expect("touch down");
    session.touch_window(TouchPhase::Up, x, y).expect("touch up");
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
