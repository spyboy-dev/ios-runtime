//! Real-app gate: every app we claim works, launched
//! through the real launch path in one run, one table.
//!
//! Per app: main_return, dispatches, guest IMP calls,
//! unknown selectors, frame rendered. Any fatal, unknown
//! dispatch, unresolved symbol, or blank frame fails the
//! gate. Apps whose inputs are absent (calculator IPA,
//! guest components image) print SKIP and do not fail;
//! in CI the sample and gate fixture apps always run.
//!
//! Run: cargo test --release --target aarch64-linux-android
//!   -p android-bridge --test app_gate_probe -- --nocapture
//! (qemu runner configured; REAL_IPA_PATH for calculator,
//! GUEST_COMPONENTS_DIR + GUEST_IMAGE_DIR for Swift/Combine.)

use std::path::{Path, PathBuf};

type Session = android_bridge::hle_dispatch::RealAppSession;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(format!("../../tests/fixtures/{name}"))
}

fn guest_system() -> PathBuf {
    std::env::var_os("GUEST_SYSTEM_IMAGE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/guest-dylib/guest-system")
        })
}


/// GATE_ONLY=<app> runs one fixture locally; CI leaves it
/// unset and runs the full gate.
fn gate_only(app: &str) -> bool {
    match std::env::var("GATE_ONLY") {
        Ok(only) => only == app,
        Err(_) => true,
    }
}

fn clean_sandbox() {
    let base = std::env::var_os("TMPDIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join(format!("ios-runtime-guest-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(base.join("var/mobile/Containers/Data/Application/GuestApp"));
}

struct Row {
    app: String,
    ok: bool,
    detail: String,
    /// Hard rows fail the gate. Wide rows (every remaining
    /// fixture IPA) print their exact blocker without
    /// failing until promoted once they pass.
    hard: bool,
}

fn frame_rendered(session: &mut Session) -> bool {
    let Some((w, h, rgba)) = session.render_frame(780, 1688) else {
        return false;
    };
    if w == 0 || h == 0 || rgba.len() < 4 {
        return false;
    }
    // Non-blank: at least two distinct colors with real area.
    let first = [rgba[0], rgba[1], rgba[2]];
    let mut different = 0usize;
    for px in rgba.chunks_exact(4) {
        if [px[0], px[1], px[2]] != first {
            different += 1;
        }
    }
    different > 100
}

fn tap_button(session: &mut Session, title: &str) -> bool {
    use android_bridge::touch::TouchPhase;
    let rects = session.button_rects();
    let Some((x, y, w, h, _)) = rects.iter().find(|(.., t)| t == title) else {
        return false;
    };
    let (cx, cy) = (*x + w / 2.0, *y + h / 2.0);
    session.touch_window(TouchPhase::Down, cx, cy).is_ok()
        && session
            .touch_window(TouchPhase::Up, cx, cy)
            .unwrap_or(false)
}

fn has_label(session: &Session, text: &str) -> bool {
    session.ui_stats().label_texts.iter().any(|t| t == text)
}

/// Launch one session app, optionally interact, emit its row.
fn gate_session_app(
    rows: &mut Vec<Row>,
    app: &str,
    ipa: &[u8],
    system: Option<&Path>,
    interact: &dyn Fn(&mut Session) -> Result<(), String>,
) {
    if !gate_only(app) {
        return;
    }
    eprintln!("GATE {app} launching");
    clean_sandbox();
    let launched = match system {
        Some(root) => {
            android_bridge::hle_dispatch::launch_real_ipa_session_with_system(ipa, Some(root))
        }
        None => android_bridge::hle_dispatch::launch_real_ipa_session(ipa),
    };
    let mut session = match launched {
        Ok(s) => s,
        Err(e) => {
            rows.push(Row {
                app: app.into(),
                ok: false,
                detail: format!("launch error: {e:?}"),
                hard: true,
            });
            return;
        }
    };
    let mut problems: Vec<String> = Vec::new();
    if let Err(e) = interact(&mut session) {
        problems.push(e);
    }
    let frame = frame_rendered(&mut session);
    let report = session.report();
    let unknown = session.unknown_dispatches();
    if report.fatal.is_some() {
        problems.push(format!("fatal {:?}", report.fatal));
    }
    if !report.unresolved_symbols.is_empty() {
        problems.push(format!("unresolved {:?}", report.unresolved_symbols));
    }
    if !unknown.is_empty() {
        problems.push(format!("unknown {unknown:?}"));
    }
    if report.executed && !session.window_is_guest() {
        problems.push("window not guest".into());
    }
    if !frame {
        problems.push("blank frame".into());
    }
    let detail = format!(
        "main_return={:?} dispatches={} guest_imp={} unknown={} frame={}{}",
        report.main_return,
        session.dispatch_count(),
        session.guest_imp_calls(),
        unknown.len(),
        if frame { "yes" } else { "no" },
        if problems.is_empty() {
            String::new()
        } else {
            format!(" PROBLEMS: {}", problems.join("; "))
        }
    );
    rows.push(Row {
        app: app.into(),
        ok: problems.is_empty(),
        detail,
        hard: true,
    });
}

fn link_tree(from: &Path, into: &Path) {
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
];

/// Merged P2 components + P3 stub root for Swift/Combine,
/// same construction as swift_fixture_probe. None = skip.
fn merged_root() -> Option<PathBuf> {
    let components = std::env::var_os("GUEST_COMPONENTS_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../../guest-components-image/guest-image")
        });
    let stubs = std::env::var_os("GUEST_IMAGE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/guest-dylib/guest-image")
        });
    if !components
        .join("usr/lib/swift/libswiftCore.dylib")
        .is_file()
        || !stubs.join("usr/lib/libSystem.B.dylib").is_file()
    {
        return None;
    }
    let root = std::env::temp_dir().join(format!("app-gate-guest-image-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(&root).ok()?;
    // Stub frameworks filtered to the fixture closure;
    // everything else whole. Components linked after, win.
    let frameworks = stubs.join("System/Library/Frameworks");
    if let Ok(entries) = std::fs::read_dir(&frameworks) {
        for entry in entries.flatten() {
            let dir_name = entry.file_name().to_string_lossy().to_string();
            if CLOSURE_FRAMEWORKS.contains(&dir_name.trim_end_matches(".framework")) {
                link_tree(
                    &entry.path(),
                    &root.join("System/Library/Frameworks").join(&dir_name),
                );
            }
        }
    }
    if let Ok(entries) = std::fs::read_dir(&stubs) {
        for entry in entries.flatten() {
            let name = entry.file_name();
            if name == "System" {
                let library = entry.path().join("Library");
                if let Ok(items) = std::fs::read_dir(&library) {
                    for item in items.flatten() {
                        if item.file_name() != "Frameworks"
                            && item.file_name() != "PrivateFrameworks"
                        {
                            link_tree(
                                &item.path(),
                                &root.join("System/Library").join(item.file_name()),
                            );
                        }
                    }
                }
            } else if entry.path().is_dir() {
                link_tree(&entry.path(), &root.join(&name));
            } else {
                let dst = root.join(&name);
                if !dst.exists() {
                    #[cfg(unix)]
                    let _ = std::os::unix::fs::symlink(entry.path(), &dst);
                    #[cfg(not(unix))]
                    let _ = std::fs::copy(entry.path(), &dst);
                }
            }
        }
    }
    link_tree(&components, &root);
    Some(root)
}

fn gate_report_app(rows: &mut Vec<Row>, app: &str, ipa_name: &str, root: &Path, expect_line: &str) {
    if !gate_only(app) {
        return;
    }
    eprintln!("GATE {app} launching");
    clean_sandbox();
    let ipa = std::fs::read(fixture(ipa_name)).expect("fixture ipa present");
    match android_bridge::hle_dispatch::launch_real_ipa_with_system(&ipa, root) {
        Ok(report) => {
            let mut problems: Vec<String> = Vec::new();
            if report.fatal.is_some() {
                problems.push(format!("fatal {:?}", report.fatal));
            }
            if !report.unknown_dispatches.is_empty() {
                problems.push(format!("unknown {:?}", report.unknown_dispatches));
            }
            if cfg!(target_arch = "aarch64") {
                if !report.executed {
                    problems.push("not executed".into());
                }
                if report.main_return != Some(0) {
                    problems.push(format!("main_return {:?}", report.main_return));
                }
                if !report.log_lines.iter().any(|l| l.contains(expect_line)) {
                    problems.push(format!("missing log line {expect_line:?}"));
                }
            }
            let detail = format!(
                "main_return={:?} dispatches={} guest_imp={} unknown={} frame=n/a{}",
                report.main_return,
                report.dispatch_count,
                report.guest_imp_calls,
                report.unknown_dispatches.len(),
                if problems.is_empty() {
                    String::new()
                } else {
                    format!(" PROBLEMS: {}", problems.join("; "))
                }
            );
            rows.push(Row {
                app: app.into(),
                ok: problems.is_empty(),
                detail,
                hard: true,
            });
        }
        Err(e) => rows.push(Row {
            app: app.into(),
            ok: false,
            detail: format!("launch error: {e:?}"),
            hard: true,
        }),
    }
}

/// Wide gate: every remaining fixture IPA through the real
/// launch path. `hard` rows fail the gate; soft rows print
/// PASS/FAIL with the exact first blocker so a regression
/// or a fix is visible in every run. The guest-xpc
/// app/service pair is excluded: neither half runs alone,
/// guest_xpc_probe covers them together.
fn gate_wide_app(rows: &mut Vec<Row>, app: &str, ipa_name: &str, root: &Path, hard: bool) {
    if !gate_only(app) {
        return;
    }
    eprintln!("GATE {app} launching");
    clean_sandbox();
    let path = fixture(ipa_name);
    if !path.is_file() {
        println!("GATE {app} SKIP (fixture not built)");
        return;
    }
    let ipa = std::fs::read(&path).expect("fixture ipa present");
    match android_bridge::hle_dispatch::launch_real_ipa_with_system(&ipa, root) {
        Ok(report) => {
            let mut problems: Vec<String> = Vec::new();
            if report.fatal.is_some() {
                problems.push(format!("fatal {:?}", report.fatal));
            }
            if !report.unresolved_symbols.is_empty() {
                problems.push(format!("unresolved {:?}", report.unresolved_symbols));
            }
            if !report.unknown_dispatches.is_empty() {
                problems.push(format!("unknown {:?}", report.unknown_dispatches));
            }
            if cfg!(target_arch = "aarch64") {
                if !report.executed {
                    problems.push("not executed".into());
                }
                // Fixture mains return 0 (checks pass) or 42
                // (UIApplicationMain sentinel). Anything else
                // is a failed check encoded in the return
                // value (guest-sockets: 455 = check 445).
                if !matches!(report.main_return, Some(0) | Some(42)) {
                    problems.push(format!("main_return {:?}", report.main_return));
                }
            }
            let tail: Vec<String> = report
                .log_lines
                .iter()
                .rev()
                .take(2)
                .map(|l| l.chars().take(90).collect())
                .collect();
            let detail = format!(
                "main_return={:?} dispatches={} guest_imp={} unknown={} log_tail={tail:?}{}",
                report.main_return,
                report.dispatch_count,
                report.guest_imp_calls,
                report.unknown_dispatches.len(),
                if problems.is_empty() {
                    String::new()
                } else {
                    format!(" PROBLEMS: {}", problems.join("; "))
                }
            );
            rows.push(Row {
                app: app.into(),
                ok: problems.is_empty(),
                detail,
                hard,
            });
        }
        Err(e) => rows.push(Row {
            app: app.into(),
            ok: false,
            detail: format!("launch error: {e:?}"),
            hard,
        }),
    }
}

#[test]
fn app_gate() {
    if !cfg!(target_arch = "aarch64") {
        // Guest code executes only on aarch64 (device/qemu);
        // host runs cover binding in the other probes.
        println!("GATE SKIP (host arch; run under qemu-aarch64)");
        return;
    }
    let mut rows: Vec<Row> = Vec::new();
    let system = guest_system();

    // Real third-party calculator IPA when provisioned
    // locally. It is not in the repo, so CI skips this
    // row; the utility calculator fixture below is ours
    // and always runs as a hard row.
    match std::env::var("REAL_IPA_PATH")
        .ok()
        .and_then(|p| std::fs::read(p).ok())
    {
        Some(ipa) => gate_session_app(&mut rows, "real-calculator", &ipa, None, &|s| {
            for title in ["7", "+", "8", "="] {
                if !tap_button(s, title) {
                    return Err(format!("tap {title} not delivered"));
                }
            }
            if cfg!(target_arch = "aarch64") && !has_label(s, "15") {
                return Err(format!("7+8 label not 15: {:?}", s.ui_stats().label_texts));
            }
            Ok(())
        }),
        None => println!("GATE real-calculator SKIP (REAL_IPA_PATH unset/unreadable)"),
    }

    // P4 samples.
    for (name, tap_title) in [
        ("counter", Some("Add one")),
        ("stopwatch", Some("Start")),
        ("palette", None),
        ("notes", None),
        ("photogrid", None),
    ] {
        let ipa = std::fs::read(fixture(&format!("sample-{name}-app.ipa")))
            .expect("sample fixture present");
        gate_session_app(&mut rows, name, &ipa, Some(&system), &|s| {
            if let Some(title) = tap_title {
                if !tap_button(s, title) {
                    return Err(format!("tap {title} not delivered"));
                }
            }
            Ok(())
        });
    }

    // Utility fixtures: real-shaped apps built from
    // in-repo source (fixture-samples), so CI provisions
    // them from the checkout with no third-party IPA.
    // Hard rows: tap sequence plus exact result label.
    for (name, taps, expect_label) in [
        ("calculator", &["7", "+", "8", "="][..], "15"),
        ("converter", &["Convert"][..], "6.2 mi"),
        ("todo", &["Add task"][..], "Tasks: 3"),
    ] {
        let ipa = std::fs::read(fixture(&format!("sample-{name}-app.ipa")))
            .expect("utility fixture present");
        gate_session_app(&mut rows, name, &ipa, Some(&system), &|s| {
            for title in taps {
                if !tap_button(s, title) {
                    return Err(format!("tap {title} not delivered"));
                }
            }
            if cfg!(target_arch = "aarch64") && !has_label(s, expect_label) {
                return Err(format!(
                    "label {expect_label:?} missing: {:?}",
                    s.ui_stats().label_texts
                ));
            }
            Ok(())
        });
    }

    // Gate fixture apps (tools/guest-dylib/fixture-gate).
    for (name, tap_title, expect_label) in [
        ("gate-list", Some("Add Row"), None),
        ("gate-tabs", Some("Settings"), Some("Settings Tab")),
        ("gate-form", Some("Save"), Some("Saved")),
        ("gate-scroll", Some("Scroll Down"), Some("Offset: 1100")),
        ("gate-network", Some("Fetch"), Some("Fetched: gate-ok")),
        ("gate-svc", None, Some("svc-ok")),
        ("gate-arm64e", None, Some("arm64e-ok")),
    ] {
        let path = fixture(&format!("{name}-app.ipa"));
        if !path.is_file() {
            println!("GATE {name} SKIP (fixture not built)");
            continue;
        }
        let ipa = std::fs::read(&path).expect("gate fixture present");
        gate_session_app(&mut rows, name, &ipa, Some(&system), &|s| {
            if let Some(title) = tap_title {
                if !tap_button(s, title) {
                    return Err(format!("tap {title} not delivered"));
                }
            }
            if let Some(label) = expect_label {
                if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                    return Err(format!(
                        "label {label:?} missing: {:?}",
                        s.ui_stats().label_texts
                    ));
                }
            }
            Ok(())
        });
    }

    // Gate-search: tap the search bar (frame 20,120,350,44),
    // type "ga"; the guest delegate filters the item list
    // to gate-ok + gala and the label reads "Results: 2".
    // Reset tap clears the text programmatically.
    {
        let path = fixture("gate-search-app.ipa");
        if !path.is_file() {
            println!("GATE gate-search SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-search", &ipa, Some(&system), &|s| {
                use android_bridge::touch::TouchPhase;
                s.touch_window(TouchPhase::Down, 195.0, 142.0)
                    .map_err(|e| format!("search tap down: {e}"))?;
                s.touch_window(TouchPhase::Up, 195.0, 142.0)
                    .map_err(|e| format!("search tap up: {e}"))?;
                s.keyboard_input("ga")
                    .map_err(|e| format!("keyboard ga: {e}"))?;
                if cfg!(target_arch = "aarch64") && !has_label(s, "Results: 2") {
                    return Err(format!(
                        "filtered label missing: {:?}",
                        s.ui_stats().label_texts
                    ));
                }
                if !tap_button(s, "Reset") {
                    return Err("tap Reset not delivered".into());
                }
                if cfg!(target_arch = "aarch64") && !has_label(s, "Results: 4") {
                    return Err(format!(
                        "reset label missing: {:?}",
                        s.ui_stats().label_texts
                    ));
                }
                Ok(())
            });
        }
    }

    // Gate-nav: the navigation-stack shape nearly every
    // real utility app uses. Tap Open Detail pushes the
    // detail controller (its label must replace the home
    // label in the attached tree, not just join the stack
    // array); tap Back pops it (detail label gone, home
    // label back). Guest side also checks stack counts
    // and topViewController at each step.
    {
        let path = fixture("gate-nav-app.ipa");
        if !path.is_file() {
            println!("GATE gate-nav SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-nav", &ipa, Some(&system), &|s| {
                if cfg!(target_arch = "aarch64") {
                    if !has_label(s, "Nav Home") || has_label(s, "Detail Page") {
                        return Err(format!(
                            "initial labels wrong: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                }
                if !tap_button(s, "Open Detail") {
                    return Err("tap Open Detail not delivered".into());
                }
                if cfg!(target_arch = "aarch64") {
                    if !has_label(s, "Detail Page") || has_label(s, "Nav Home") {
                        return Err(format!(
                            "after push labels wrong: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                }
                if !tap_button(s, "Back") {
                    return Err("tap Back not delivered".into());
                }
                if cfg!(target_arch = "aarch64") {
                    if !has_label(s, "Nav Home") || has_label(s, "Detail Page") {
                        return Err(format!(
                            "after pop labels wrong: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                }
                Ok(())
            });
        }
    }

    // Gate-modal: the other shape nearly every real
    // utility app uses. Tap Open Sheet presents the sheet
    // controller (its label must attach to the window tree,
    // not just record presentedViewController); tap Done
    // dismisses it from the sheet itself (sheet label
    // gone, home label back); tap Open Sheet again proves
    // re-present after dismiss. Guest side also checks
    // presented/presenting links and completion blocks at
    // each step.
    {
        let path = fixture("gate-modal-app.ipa");
        if !path.is_file() {
            println!("GATE gate-modal SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-modal", &ipa, Some(&system), &|s| {
                if cfg!(target_arch = "aarch64") {
                    if !has_label(s, "Modal Home") || has_label(s, "Sheet Page") {
                        return Err(format!(
                            "initial labels wrong: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                }
                for round in 0..2 {
                    if !tap_button(s, "Open Sheet") {
                        return Err(format!("tap Open Sheet round {round} not delivered"));
                    }
                    if cfg!(target_arch = "aarch64") && !has_label(s, "Sheet Page") {
                        return Err(format!(
                            "after present round {round} labels wrong: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    if !tap_button(s, "Done") {
                        return Err(format!("tap Done round {round} not delivered"));
                    }
                    if cfg!(target_arch = "aarch64") {
                        if !has_label(s, "Modal Home") || has_label(s, "Sheet Page") {
                            return Err(format!(
                                "after dismiss round {round} labels wrong: {:?}",
                                s.ui_stats().label_texts
                            ));
                        }
                    }
                }
                Ok(())
            });
        }
    }

    // Gate-controls: stepper (frame 20,170,120,36, value
    // 2) drives the count label and progress bar through
    // valueChanged. Tap the increment half twice, then
    // the decrement half once: Count: 2 -> 4 -> 3.
    {
        let path = fixture("gate-controls-app.ipa");
        if !path.is_file() {
            println!("GATE gate-controls SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-controls", &ipa, Some(&system), &|s| {
                use android_bridge::touch::TouchPhase;
                let tap = |s: &mut Session, x: f32| {
                    s.touch_window(TouchPhase::Down, x, 188.0)
                        .map_err(|e| format!("stepper tap down: {e}"))?;
                    s.touch_window(TouchPhase::Up, x, 188.0)
                        .map_err(|e| format!("stepper tap up: {e}"))
                };
                if cfg!(target_arch = "aarch64") && !has_label(s, "Count: 2") {
                    return Err(format!(
                        "initial count missing: {:?}",
                        s.ui_stats().label_texts
                    ));
                }
                tap(s, 110.0)?;
                tap(s, 110.0)?;
                if cfg!(target_arch = "aarch64") && !has_label(s, "Count: 4") {
                    return Err(format!(
                        "incremented count missing: {:?}",
                        s.ui_stats().label_texts
                    ));
                }
                tap(s, 50.0)?;
                if cfg!(target_arch = "aarch64") && !has_label(s, "Count: 3") {
                    return Err(format!(
                        "decremented count missing: {:?}",
                        s.ui_stats().label_texts
                    ));
                }
                Ok(())
            });
        }
    }

    // Gate-alert: the confirm shape nearly every real
    // utility app uses. Tap Show Alert presents a
    // UIAlertController (title/message labels and both
    // action buttons must attach to the window tree); tap
    // Delete dismisses it and runs only the Delete handler
    // (choice label flips, alert labels gone); present
    // again and tap Cancel for the other handler. Guest
    // side also checks title/message/preferredStyle,
    // actions order, and that the handler runs after
    // dismissal.
    {
        let path = fixture("gate-alert-app.ipa");
        if !path.is_file() {
            println!("GATE gate-alert SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-alert", &ipa, Some(&system), &|s| {
                if cfg!(target_arch = "aarch64") {
                    if !has_label(s, "Choice: none")
                        || has_label(s, "Delete Item?")
                    {
                        return Err(format!(
                            "initial labels wrong: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                }
                for (action, choice) in
                    [("Delete", "Choice: deleted"), ("Cancel", "Choice: cancelled")]
                {
                    if !tap_button(s, "Show Alert") {
                        return Err("tap Show Alert not delivered".into());
                    }
                    if cfg!(target_arch = "aarch64") {
                        if !has_label(s, "Delete Item?")
                            || !has_label(s, "This cannot be undone.")
                        {
                            return Err(format!(
                                "alert labels missing: {:?}",
                                s.ui_stats().label_texts
                            ));
                        }
                    }
                    if !tap_button(s, action) {
                        return Err(format!("tap {action} not delivered"));
                    }
                    if cfg!(target_arch = "aarch64") {
                        if !has_label(s, choice) || has_label(s, "Delete Item?") {
                            return Err(format!(
                                "after {action} labels wrong: {:?}",
                                s.ui_stats().label_texts
                            ));
                        }
                    }
                }
                Ok(())
            });
        }
    }

    // Gate-pagecontrol: UIPageControl valueChanged (frame
    // 20,170,300,44; five dots 16pt apart centered, dot
    // centers 138..202; starts page 1, dot center 154,
    // frame center 170). Tap 162 is right of the current
    // dot but left of frame center, so it must increment;
    // the same tap then sits left of the page-2 dot and
    // decrements. End taps clamp with no extra event.
    // Guest side checks sender identity and synced page;
    // programmatic setup stays silent.
    {
        let path = fixture("gate-pagecontrol-app.ipa");
        if !path.is_file() {
            println!("GATE gate-pagecontrol SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-pagecontrol", &ipa, Some(&system), &|s| {
                use android_bridge::touch::TouchPhase;
                let tap = |s: &mut Session, x: f32| {
                    s.touch_window(TouchPhase::Down, x, 192.0)
                        .map_err(|e| format!("pagecontrol tap down: {e}"))?;
                    s.touch_window(TouchPhase::Up, x, 192.0)
                        .map_err(|e| format!("pagecontrol tap up: {e}"))
                };
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                expect(s, "Page: 1 Events: 0")?;
                tap(s, 162.0)?;
                expect(s, "Page: 2 Events: 1")?;
                tap(s, 162.0)?;
                expect(s, "Page: 1 Events: 2")?;
                tap(s, 100.0)?;
                expect(s, "Page: 0 Events: 3")?;
                tap(s, 100.0)?;
                expect(s, "Page: 0 Events: 3")?;
                for label in [
                    "Page: 1 Events: 4",
                    "Page: 2 Events: 5",
                    "Page: 3 Events: 6",
                    "Page: 4 Events: 7",
                ] {
                    tap(s, 300.0)?;
                    expect(s, label)?;
                }
                tap(s, 300.0)?;
                expect(s, "Page: 4 Events: 7")?;
                Ok(())
            });
        }
    }

    // Gate-textview: UITextView delegate/editing. Frame
    // 20,120,350,160, programmatic text "Note" with the
    // delegate already set, so setup stays silent. Tap to
    // begin, type "s" (Notes), type "!" which
    // shouldChange rejects with no didChange, delete back
    // to Note, tap Done to resign; repeat begin/type/end
    // once. Labels mirror exact text plus begin/change/end
    // counts; guest side checks sender identity and the
    // synced text/range in every delegate method.
    {
        let path = fixture("gate-textview-app.ipa");
        if !path.is_file() {
            println!("GATE gate-textview SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-textview", &ipa, Some(&system), &|s| {
                use android_bridge::touch::TouchPhase;
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let tap_text = |s: &mut Session| -> Result<(), String> {
                    s.touch_window(TouchPhase::Down, 195.0, 200.0)
                        .map_err(|e| format!("textview tap down: {e}"))?;
                    s.touch_window(TouchPhase::Up, 195.0, 200.0)
                        .map_err(|e| format!("textview tap up: {e}"))?;
                    Ok(())
                };
                expect(s, "State: idle (0/0/0)")?;
                expect(s, "Text: Note")?;
                tap_text(s)?;
                expect(s, "State: editing (1/0/0)")?;
                s.keyboard_input("s")
                    .map_err(|e| format!("keyboard s: {e}"))?;
                expect(s, "Text: Notes")?;
                expect(s, "State: editing (1/1/0)")?;
                s.keyboard_input("!")
                    .map_err(|e| format!("keyboard bang: {e}"))?;
                expect(s, "Text: Notes")?;
                expect(s, "State: editing (1/1/0)")?;
                s.keyboard_delete()
                    .map_err(|e| format!("keyboard delete: {e}"))?;
                expect(s, "Text: Note")?;
                expect(s, "State: editing (1/2/0)")?;
                if !tap_button(s, "Done") {
                    return Err("tap Done not delivered".into());
                }
                expect(s, "State: idle (1/2/1)")?;
                tap_text(s)?;
                expect(s, "State: editing (2/2/1)")?;
                s.keyboard_input("s")
                    .map_err(|e| format!("keyboard s again: {e}"))?;
                expect(s, "Text: Notes")?;
                expect(s, "State: editing (2/3/1)")?;
                if !tap_button(s, "Done") {
                    return Err("tap Done again not delivered".into());
                }
                expect(s, "State: idle (2/3/2)")?;
                Ok(())
            });
        }
    }


    // Gate-refresh: UIRefreshControl on a scroll view
    // (frame 0,110,390,400, content 390x1200). Programmatic
    // Begin/End stay silent, a 100pt pull past the 60pt
    // threshold fires valueChanged once, a pull while
    // refreshing fires nothing, a 40pt pull stays below the
    // threshold. Guest side checks sender identity and
    // isRefreshing inside the handler.
    {
        let path = fixture("gate-refresh-app.ipa");
        if !path.is_file() {
            println!("GATE gate-refresh SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-refresh", &ipa, Some(&system), &|s| {
                use android_bridge::touch::TouchPhase;
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let pull = |s: &mut Session, dy: f32| -> Result<(), String> {
                    s.touch_window(TouchPhase::Down, 195.0, 300.0)
                        .map_err(|e| format!("refresh pull down: {e}"))?;
                    s.touch_window(TouchPhase::Move, 195.0, 300.0 + dy)
                        .map_err(|e| format!("refresh pull move: {e}"))?;
                    s.touch_window(TouchPhase::Up, 195.0, 300.0 + dy)
                        .map_err(|e| format!("refresh pull up: {e}"))?;
                    Ok(())
                };
                expect(s, "Refreshing: NO Events: 0")?;
                if !tap_button(s, "Begin") {
                    return Err("tap Begin not delivered".into());
                }
                expect(s, "Refreshing: YES Events: 0")?;
                pull(s, 100.0)?;
                expect(s, "Refreshing: YES Events: 0")?;
                if !tap_button(s, "End") {
                    return Err("tap End not delivered".into());
                }
                expect(s, "Refreshing: NO Events: 0")?;
                pull(s, 100.0)?;
                expect(s, "Refreshing: YES Events: 1")?;
                pull(s, 100.0)?;
                expect(s, "Refreshing: YES Events: 1")?;
                if !tap_button(s, "End") {
                    return Err("tap End not delivered".into());
                }
                expect(s, "Refreshing: NO Events: 1")?;
                pull(s, 40.0)?;
                expect(s, "Refreshing: NO Events: 1")?;
                pull(s, 100.0)?;
                expect(s, "Refreshing: YES Events: 2")?;
                if !tap_button(s, "End") {
                    return Err("tap End not delivered".into());
                }
                expect(s, "Refreshing: NO Events: 2")?;
                Ok(())
            });
        }
    }


    // Gate-progress: UIProgressView (frame 20,180,350,12,
    // red fill on a light track) plus UIActivityIndicatorView
    // (frame 175,240,40,40, blue). Programmatic setup clamps
    // progress and round-trips style/tint, and the spinner
    // starts stopped and hidden; Advance steps 25% and
    // clamps at 100%, Start/Stop are idempotent. Guest side
    // checks sender identity, exact progress, the modern
    // initWithStyle:/style/animating API, and hidden state;
    // host side checks the exact label plus red fill and
    // blue spokes in the rendered frame (2x: progress center
    // y 372, spinner region x 340..440, y 470..570).
    {
        let path = fixture("gate-progress-app.ipa");
        if !path.is_file() {
            println!("GATE gate-progress SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-progress", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                // (red fill at x, blue spoke pixels) from one frame.
                let pixels = |s: &mut Session, x: usize| -> (bool, usize) {
                    let Some((w, h, rgba)) = s.render_frame(780, 1688) else {
                        return (false, 0);
                    };
                    let px = |x: usize, y: usize| -> [u8; 3] {
                        if x >= w as usize || y >= h as usize {
                            return [0, 0, 0];
                        }
                        let i = (y * w as usize + x) * 4;
                        [rgba[i], rgba[i + 1], rgba[i + 2]]
                    };
                    let p = px(x, 372);
                    let red = p[0] > 200 && p[1] < 80 && p[2] < 80;
                    let mut blue = 0usize;
                    for y in 470..570 {
                        for x in 340..440 {
                            let p = px(x, y);
                            if p[2] > p[0].saturating_add(20) && p[2] > 100 {
                                blue += 1;
                            }
                        }
                    }
                    (red, blue)
                };
                expect(s, "Progress: 25% Animating: NO F:0@0")?;
                if cfg!(target_arch = "aarch64") {
                    let (red_left, blue) = pixels(s, 80);
                    let (red_right, _) = pixels(s, 680);
                    if !red_left || red_right || blue != 0 {
                        return Err(format!(
                            "initial pixels red_left={red_left} red_right={red_right} blue={blue}"
                        ));
                    }
                }
                for label in [
                    "Progress: 50% Animating: NO F:0@0",
                    "Progress: 75% Animating: NO F:0@0",
                    "Progress: 100% Animating: NO F:0@0",
                    "Progress: 100% Animating: NO F:0@0",
                ] {
                    if !tap_button(s, "Advance") {
                        return Err("tap Advance not delivered".into());
                    }
                    expect(s, label)?;
                }
                if cfg!(target_arch = "aarch64") {
                    let (red_right, blue) = pixels(s, 680);
                    if !red_right || blue != 0 {
                        return Err(format!(
                            "full pixels red_right={red_right} blue={blue}"
                        ));
                    }
                }
                if !tap_button(s, "Start") {
                    return Err("tap Start not delivered".into());
                }
                expect(s, "Progress: 100% Animating: YES F:0@0")?;
                if cfg!(target_arch = "aarch64") {
                    let (_, blue) = pixels(s, 80);
                    if blue < 20 {
                        return Err(format!("spinning blue pixels {blue}"));
                    }
                }
                if !tap_button(s, "Start") {
                    return Err("tap Start again not delivered".into());
                }
                expect(s, "Progress: 100% Animating: YES F:0@0")?;
                if !tap_button(s, "Stop") {
                    return Err("tap Stop not delivered".into());
                }
                expect(s, "Progress: 100% Animating: NO F:0@0")?;
                if cfg!(target_arch = "aarch64") {
                    let (_, blue) = pixels(s, 80);
                    if blue != 0 {
                        return Err(format!("stopped blue pixels {blue}"));
                    }
                }
                if !tap_button(s, "Stop") {
                    return Err("tap Stop again not delivered".into());
                }
                expect(s, "Progress: 100% Animating: NO F:0@0")?;
                if !tap_button(s, "Start") {
                    return Err("tap Start final not delivered".into());
                }
                expect(s, "Progress: 100% Animating: YES F:0@0")?;
                Ok(())
            });
        }
    }

    // Wide gate: all remaining fixture IPAs in the repo.
    // Gate-picker: the wheel shape settings screens use.
    // Two components (color x size), frame 20,260,350,216,
    // row height 44, center y 368. Tap below center on the
    // color wheel selects Green, below center on the size
    // wheel selects Large, above center on color selects
    // back to Red; each tap must fire didSelectRow and
    // flip the label. Reset selectRow:0 restores Small
    // without firing the delegate (guest-side check).
    {
        let path = fixture("gate-picker-app.ipa");
        if !path.is_file() {
            println!("GATE gate-picker SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-picker", &ipa, Some(&system), &|s| {
                use android_bridge::touch::TouchPhase;
                let tap = |s: &mut Session, x: f32, y: f32| -> Result<(), String> {
                    s.touch_window(TouchPhase::Down, x, y)
                        .map_err(|e| format!("picker tap down {x},{y}: {e}"))?;
                    s.touch_window(TouchPhase::Up, x, y)
                        .map_err(|e| format!("picker tap up {x},{y}: {e}"))?;
                    Ok(())
                };
                if cfg!(target_arch = "aarch64") && !has_label(s, "Picked: Red Small") {
                    return Err(format!(
                        "initial label wrong: {:?}",
                        s.ui_stats().label_texts
                    ));
                }
                tap(s, 107.0, 412.0)?;
                if cfg!(target_arch = "aarch64") && !has_label(s, "Picked: Green Small") {
                    return Err(format!(
                        "after color tap label wrong: {:?}",
                        s.ui_stats().label_texts
                    ));
                }
                tap(s, 282.0, 412.0)?;
                if cfg!(target_arch = "aarch64") && !has_label(s, "Picked: Green Large") {
                    return Err(format!(
                        "after size tap label wrong: {:?}",
                        s.ui_stats().label_texts
                    ));
                }
                tap(s, 107.0, 324.0)?;
                if cfg!(target_arch = "aarch64") && !has_label(s, "Picked: Red Large") {
                    return Err(format!(
                        "after color tap back label wrong: {:?}",
                        s.ui_stats().label_texts
                    ));
                }
                if !tap_button(s, "Reset") {
                    return Err("tap Reset not delivered".into());
                }
                if cfg!(target_arch = "aarch64") && !has_label(s, "Picked: Red Small") {
                    return Err(format!(
                        "after reset label wrong: {:?}",
                        s.ui_stats().label_texts
                    ));
                }
                Ok(())
            });
        }
    }

    // Gate-datepicker: the booking-screen shape. UIDatePicker
    // in date mode, frame 20,260,350,216, center y 368,
    // initial 2026-01-15 bounded two days either side. Tap
    // below center steps a day (valueChanged flips the
    // label), again to the maximum, once more against the
    // clamp (no move, no event: guest Reset checks the
    // change count), Reset restores programmatically, tap
    // above center steps back a day.
    {
        let path = fixture("gate-datepicker-app.ipa");
        if !path.is_file() {
            println!("GATE gate-datepicker SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-datepicker", &ipa, Some(&system), &|s| {
                use android_bridge::touch::TouchPhase;
                let tap = |s: &mut Session, x: f32, y: f32| -> Result<(), String> {
                    s.touch_window(TouchPhase::Down, x, y)
                        .map_err(|e| format!("datepicker tap down {x},{y}: {e}"))?;
                    s.touch_window(TouchPhase::Up, x, y)
                        .map_err(|e| format!("datepicker tap up {x},{y}: {e}"))?;
                    Ok(())
                };
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                expect(s, "Date: 2026-01-15")?;
                tap(s, 195.0, 412.0)?;
                expect(s, "Date: 2026-01-16")?;
                tap(s, 195.0, 412.0)?;
                expect(s, "Date: 2026-01-17")?;
                tap(s, 195.0, 412.0)?;
                expect(s, "Date: 2026-01-17")?;
                if !tap_button(s, "Reset") {
                    return Err("tap Reset not delivered".into());
                }
                expect(s, "Date: 2026-01-15")?;
                tap(s, 195.0, 324.0)?;
                expect(s, "Date: 2026-01-14")?;
                Ok(())
            });
        }
    }

    // Gate-table: row selection, the tap nearly every
    // real app is built on. Two sections of three rows,
    // table frame 0,110,390,264, row height 44, no
    // headers, so centers sit at y 132/176/220 (section
    // 0) and 264/308/352 (section 1). Tap Alpha selects
    // s0r0; tap Locked is vetoed by willSelect returning
    // nil (status stays Alpha, veto count flips); tap
    // Delta selects s1r1 across sections; Clear
    // deselects programmatically; tap Beta reselects.
    // Guest side checks indexPathForSelectedRow and the
    // cell selected state in didSelect.
    {
        let path = fixture("gate-table-app.ipa");
        if !path.is_file() {
            println!("GATE gate-table SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-table", &ipa, Some(&system), &|s| {
                use android_bridge::touch::TouchPhase;
                let tap = |s: &mut Session, y: f32| -> Result<(), String> {
                    s.touch_window(TouchPhase::Down, 195.0, y)
                        .map_err(|e| format!("table tap down y={y}: {e}"))?;
                    s.touch_window(TouchPhase::Up, 195.0, y)
                        .map_err(|e| format!("table tap up y={y}: {e}"))?;
                    Ok(())
                };
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                expect(s, "Picked: none")?;
                tap(s, 132.0)?;
                expect(s, "Picked: Alpha s0r0")?;
                tap(s, 220.0)?;
                expect(s, "Picked: Alpha s0r0")?;
                expect(s, "Vetoes: 1")?;
                tap(s, 308.0)?;
                expect(s, "Picked: Delta s1r1")?;
                if !tap_button(s, "Clear") {
                    return Err("tap Clear not delivered".into());
                }
                expect(s, "Picked: none")?;
                tap(s, 176.0)?;
                expect(s, "Picked: Beta s0r1")?;
                Ok(())
            });
        }
    }

    // Gate-collection: UICollectionView flow layout, the
    // grid nearly every real app is built on. Item 110x80,
    // spacing 10, inset 10, header 370x30, frame
    // 0,110,390,360: section 0 centers x 65/185/305 at
    // y 190/280, section 1 at y 410, each section headed
    // by a supplementary label. Tap Red selects s0i0 (blue
    // selected background in the frame, 2x pixel 40,320);
    // tap Locked is vetoed by shouldSelect; tap Blue
    // switches selection and fires didDeselect for Red;
    // tap Pink selects across sections; Clear deselects
    // programmatically with no delegate calls; Multi
    // allows two selections at once and tapping a selected
    // item deselects it; Multi off restores single
    // selection. Guest side checks sender identity,
    // indexPathsForSelectedItems, cell selected state,
    // layout frames, and content size.
    {
        let path = fixture("gate-collection-app.ipa");
        if !path.is_file() {
            println!("GATE gate-collection SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-collection", &ipa, Some(&system), &|s| {
                use android_bridge::touch::TouchPhase;
                let tap = |s: &mut Session, x: f32, y: f32| -> Result<(), String> {
                    s.touch_window(TouchPhase::Down, x, y)
                        .map_err(|e| format!("collection tap down {x},{y}: {e}"))?;
                    s.touch_window(TouchPhase::Up, x, y)
                        .map_err(|e| format!("collection tap up {x},{y}: {e}"))?;
                    Ok(())
                };
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                // Blue selected background at Red's corner.
                let red_selected = |s: &mut Session| -> bool {
                    let Some((w, h, rgba)) = s.render_frame(780, 1688) else {
                        return false;
                    };
                    let (x, y) = (40usize, 320usize);
                    if x >= w as usize || y >= h as usize {
                        return false;
                    }
                    let i = (y * w as usize + x) * 4;
                    rgba[i + 2] > rgba[i].saturating_add(40) && rgba[i + 2] > 120
                };
                expect(s, "Section 0")?;
                expect(s, "Section 1")?;
                expect(s, "Picked: none")?;
                expect(s, "Events: sel0 desel0 veto0")?;
                expect(s, "Mode: single")?;
                if cfg!(target_arch = "aarch64") && red_selected(s) {
                    return Err("Red selected background before any tap".into());
                }
                tap(s, 65.0, 190.0)?;
                expect(s, "Picked: Red s0i0")?;
                expect(s, "Events: sel1 desel0 veto0")?;
                if cfg!(target_arch = "aarch64") && !red_selected(s) {
                    return Err("Red selected background missing after tap".into());
                }
                tap(s, 305.0, 280.0)?;
                expect(s, "Picked: Red s0i0")?;
                expect(s, "Events: sel1 desel0 veto1")?;
                tap(s, 185.0, 280.0)?;
                expect(s, "Picked: Blue s0i4")?;
                expect(s, "Events: sel2 desel1 veto1")?;
                if cfg!(target_arch = "aarch64") && red_selected(s) {
                    return Err("Red still selected after switching to Blue".into());
                }
                tap(s, 65.0, 410.0)?;
                expect(s, "Picked: Pink s1i0")?;
                expect(s, "Events: sel3 desel2 veto1")?;
                if !tap_button(s, "Clear") {
                    return Err("tap Clear not delivered".into());
                }
                expect(s, "Picked: none")?;
                expect(s, "Events: sel3 desel2 veto1")?;
                if !tap_button(s, "Multi") {
                    return Err("tap Multi not delivered".into());
                }
                expect(s, "Mode: multi")?;
                tap(s, 65.0, 190.0)?;
                expect(s, "Picked: Red s0i0")?;
                tap(s, 65.0, 280.0)?;
                expect(s, "Picked: Red s0i0+Green s0i3")?;
                expect(s, "Events: sel5 desel2 veto1")?;
                tap(s, 65.0, 190.0)?;
                expect(s, "Picked: Green s0i3")?;
                expect(s, "Events: sel5 desel3 veto1")?;
                if !tap_button(s, "Multi") {
                    return Err("tap Multi off not delivered".into());
                }
                expect(s, "Mode: single")?;
                tap(s, 185.0, 410.0)?;
                expect(s, "Picked: Teal s1i1")?;
                expect(s, "Events: sel6 desel4 veto1")?;
                Ok(())
            });
        }
    }

    // Gate-toolbar: standalone UIToolbar at 0,700,390,44,
    // red bar tint, items Edit (width 80, center 40,722),
    // flexible space, Add (system, width 60, center
    // 260,722), fixed space 20, Done (done style, width
    // 80, center 350,722). Taps fire each item action with
    // the item as sender; Toggle disables Done through
    // setEnabled: so its tap is silent, re-enabling fires
    // again; Swap replaces the items (Trash center 40,722,
    // Save center 350,722) through setItems:animated:.
    // The flexible-space area keeps the red bar tint
    // (2x pixel 390,1444). Guest side checks item order,
    // titles, style, width, enabled, translucent default.
    {
        let path = fixture("gate-toolbar-app.ipa");
        if !path.is_file() {
            println!("GATE gate-toolbar SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-toolbar", &ipa, Some(&system), &|s| {
                use android_bridge::touch::TouchPhase;
                let tap = |s: &mut Session, x: f32, y: f32| -> Result<(), String> {
                    s.touch_window(TouchPhase::Down, x, y)
                        .map_err(|e| format!("toolbar tap down {x},{y}: {e}"))?;
                    s.touch_window(TouchPhase::Up, x, y)
                        .map_err(|e| format!("toolbar tap up {x},{y}: {e}"))?;
                    Ok(())
                };
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let bar_red = |s: &mut Session| -> bool {
                    let Some((w, h, rgba)) = s.render_frame(780, 1688) else {
                        return false;
                    };
                    let (x, y) = (390usize, 1444usize);
                    if x >= w as usize || y >= h as usize {
                        return false;
                    }
                    let i = (y * w as usize + x) * 4;
                    rgba[i] > 150 && rgba[i] > rgba[i + 2].saturating_add(60)
                };
                expect(s, "Status: none")?;
                expect(s, "Events: edit0 add0 done0 trash0 save0")?;
                expect(s, "Mode: main")?;
                if cfg!(target_arch = "aarch64") && !bar_red(s) {
                    return Err("toolbar red bar tint missing".into());
                }
                tap(s, 40.0, 722.0)?;
                expect(s, "Status: Edit tapped")?;
                expect(s, "Events: edit1 add0 done0 trash0 save0")?;
                tap(s, 260.0, 722.0)?;
                expect(s, "Status: Add tapped")?;
                expect(s, "Events: edit1 add1 done0 trash0 save0")?;
                tap(s, 350.0, 722.0)?;
                expect(s, "Status: Done tapped")?;
                expect(s, "Events: edit1 add1 done1 trash0 save0")?;
                if !tap_button(s, "Toggle") {
                    return Err("tap Toggle not delivered".into());
                }
                expect(s, "Mode: done-off")?;
                tap(s, 350.0, 722.0)?;
                expect(s, "Status: Done tapped")?;
                expect(s, "Events: edit1 add1 done1 trash0 save0")?;
                if !tap_button(s, "Toggle") {
                    return Err("tap Toggle on not delivered".into());
                }
                expect(s, "Mode: main")?;
                tap(s, 350.0, 722.0)?;
                expect(s, "Events: edit1 add1 done2 trash0 save0")?;
                if !tap_button(s, "Swap") {
                    return Err("tap Swap not delivered".into());
                }
                expect(s, "Mode: swapped")?;
                tap(s, 40.0, 722.0)?;
                expect(s, "Status: Trash tapped")?;
                expect(s, "Events: edit1 add1 done2 trash1 save0")?;
                tap(s, 350.0, 722.0)?;
                expect(s, "Status: Save tapped")?;
                expect(s, "Events: edit1 add1 done2 trash1 save1")?;
                if cfg!(target_arch = "aarch64") && !bar_red(s) {
                    return Err("toolbar red bar tint missing after swap".into());
                }
                Ok(())
            });
        }
    }


    // Gate-text: UITextField editing through its
    // delegate. Field frame 20,120,350,44. Tap begins
    // editing (didBeginEditing flips the state label),
    // typing "gate" lands through
    // shouldChangeCharactersInRange and the
    // editingChanged target-action mirrors it, typing
    // "x" is vetoed by the delegate (text stays, veto
    // count flips), backspace deletes through the same
    // gate, and the return key reaches
    // textFieldShouldReturn, which resigns so
    // didEndEditing fires. Guest side checks isEditing
    // at each delegate step.
    {
        let path = fixture("gate-text-app.ipa");
        if !path.is_file() {
            println!("GATE gate-text SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-text", &ipa, Some(&system), &|s| {
                use android_bridge::touch::TouchPhase;
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                expect(s, "State: idle")?;
                s.touch_window(TouchPhase::Down, 195.0, 142.0)
                    .map_err(|e| format!("field tap down: {e}"))?;
                s.touch_window(TouchPhase::Up, 195.0, 142.0)
                    .map_err(|e| format!("field tap up: {e}"))?;
                expect(s, "State: editing")?;
                s.keyboard_input("gate")
                    .map_err(|e| format!("keyboard gate: {e}"))?;
                expect(s, "Text: gate")?;
                s.keyboard_input("x")
                    .map_err(|e| format!("keyboard x: {e}"))?;
                expect(s, "Text: gate")?;
                expect(s, "Vetoes: 1")?;
                s.keyboard_delete()
                    .map_err(|e| format!("keyboard delete: {e}"))?;
                expect(s, "Text: gat")?;
                s.keyboard_return()
                    .map_err(|e| format!("keyboard return: {e}"))?;
                expect(s, "Returns: 1")?;
                expect(s, "State: ended")?;
                Ok(())
            });
        }
    }

    // Gate-value: segmented, slider and switch
    // valueChanged target-actions. Segmented frame
    // 20,120,350,36: tap Auto then Dark. Slider frame
    // 20,200,350,36, range 0-100, continuous: touch down
    // at the 75 point fires, drag to the 50 point fires
    // again, release adds no third event. Switch frame
    // 300,280,60,34: tap on, tap off. Labels mirror exact
    // value plus event count; programmatic setup stays
    // silent, so every count starts at 0. Guest side
    // checks sender identity and synced values.
    {
        let path = fixture("gate-value-app.ipa");
        if !path.is_file() {
            println!("GATE gate-value SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-value", &ipa, Some(&system), &|s| {
                use android_bridge::touch::TouchPhase;
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let tap = |s: &mut Session, x: f32, y: f32| -> Result<(), String> {
                    s.touch_window(TouchPhase::Down, x, y)
                        .map_err(|e| format!("tap down {x},{y}: {e}"))?;
                    s.touch_window(TouchPhase::Up, x, y)
                        .map_err(|e| format!("tap up {x},{y}: {e}"))?;
                    Ok(())
                };
                expect(s, "Segment: 0 (0)")?;
                expect(s, "Volume: 25 (0)")?;
                expect(s, "Notify: off (0)")?;
                tap(s, 311.0, 138.0)?;
                expect(s, "Segment: 2 (1)")?;
                tap(s, 195.0, 138.0)?;
                expect(s, "Segment: 1 (2)")?;
                s.touch_window(TouchPhase::Down, 276.5, 218.0)
                    .map_err(|e| format!("slider down: {e}"))?;
                expect(s, "Volume: 75 (1)")?;
                s.touch_window(TouchPhase::Move, 195.0, 218.0)
                    .map_err(|e| format!("slider move: {e}"))?;
                expect(s, "Volume: 50 (2)")?;
                s.touch_window(TouchPhase::Up, 195.0, 218.0)
                    .map_err(|e| format!("slider up: {e}"))?;
                expect(s, "Volume: 50 (2)")?;
                tap(s, 330.0, 297.0)?;
                expect(s, "Notify: on (1)")?;
                tap(s, 330.0, 297.0)?;
                expect(s, "Notify: off (2)")?;
                Ok(())
            });
        }
    }

    // Gate-searchscope: UISearchBar scope strip and cancel
    // button (bar frame 20,120,350,88; scope strip bottom
    // 32pt, three segments; cancel rightmost 64pt). Tap
    // Veg, tap Veg again (no second event), tap All, type
    // "ga" in the field, then tap Cancel. Guest side
    // checks sender identity and synced scope/text, and
    // programmatic setup stays silent.
    {
        let path = fixture("gate-searchscope-app.ipa");
        if !path.is_file() {
            println!("GATE gate-searchscope SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-searchscope", &ipa, Some(&system), &|s| {
                use android_bridge::touch::TouchPhase;
                let tap = |s: &mut Session, x: f32, y: f32| {
                    s.touch_window(TouchPhase::Down, x, y)
                        .map_err(|e| format!("searchscope tap down: {e}"))?;
                    s.touch_window(TouchPhase::Up, x, y)
                        .map_err(|e| format!("searchscope tap up: {e}"))
                };
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                expect(s, "Scope: 0 Events: 0")?;
                expect(s, "Cancel: 0")?;
                expect(s, "Text: []")?;
                tap(s, 306.0, 194.0)?;
                expect(s, "Scope: 2 Events: 1")?;
                tap(s, 306.0, 194.0)?;
                expect(s, "Scope: 2 Events: 1")?;
                tap(s, 83.0, 194.0)?;
                expect(s, "Scope: 0 Events: 2")?;
                tap(s, 150.0, 148.0)?;
                s.keyboard_input("ga")
                    .map_err(|e| format!("keyboard ga: {e}"))?;
                expect(s, "Text: [ga]")?;
                tap(s, 338.0, 148.0)?;
                expect(s, "Cancel: 1")?;
                expect(s, "Text: []")?;
                expect(s, "Scope: 0 Events: 2")?;
                Ok(())
            });
        }
    }

    // Gate-config: UIButtonConfiguration, the iOS 15 button
    // shape. Continue (frame 20,180,350,50) starts filled
    // red with white text; Swap re-applies a borderedTinted
    // configuration (light blue wash, blue text) and fires
    // the configurationUpdateHandler; Reset restores filled.
    // Guest side checks factory defaults, copy semantics on
    // -configuration, sender identity, and exact colors;
    // host side checks the exact label plus the fill color
    // at the button's left edge (2x: x 60, y 410, clear of
    // the centered title).
    {
        let path = fixture("gate-config-app.ipa");
        if !path.is_file() {
            println!("GATE gate-config SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-config", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let fill = |s: &mut Session| -> [u8; 3] {
                    let Some((w, h, rgba)) = s.render_frame(780, 1688) else {
                        return [0, 0, 0];
                    };
                    let (x, y) = (60usize, 410usize);
                    if x >= w as usize || y >= h as usize {
                        return [0, 0, 0];
                    }
                    let i = (y * w as usize + x) * 4;
                    [rgba[i], rgba[i + 1], rgba[i + 2]]
                };
                expect(s, "Taps: 0 Style: Filled F:0@0")?;
                if cfg!(target_arch = "aarch64") {
                    let p = fill(s);
                    if !(p[0] > 200 && p[1] < 80 && p[2] < 80) {
                        return Err(format!("filled pixel {p:?} not red"));
                    }
                }
                if !tap_button(s, "Continue") {
                    return Err("tap Continue not delivered".into());
                }
                expect(s, "Taps: 1 Style: Filled F:0@0")?;
                if !tap_button(s, "Swap") {
                    return Err("tap Swap not delivered".into());
                }
                expect(s, "Taps: 1 Style: Tinted F:0@0")?;
                if cfg!(target_arch = "aarch64") {
                    let p = fill(s);
                    if !(p[2] > 200 && p[0] > 150 && p[0] < 250) {
                        return Err(format!("tinted pixel {p:?} not light blue"));
                    }
                }
                if !tap_button(s, "Continue") {
                    return Err("tap Continue tinted not delivered".into());
                }
                expect(s, "Taps: 2 Style: Tinted F:0@0")?;
                if !tap_button(s, "Reset") {
                    return Err("tap Reset not delivered".into());
                }
                expect(s, "Taps: 2 Style: Filled F:0@0")?;
                if cfg!(target_arch = "aarch64") {
                    let p = fill(s);
                    if !(p[0] > 200 && p[1] < 80 && p[2] < 80) {
                        return Err(format!("reset pixel {p:?} not red"));
                    }
                }
                Ok(())
            });
        }
    }

    // Gate-effect: UIVisualEffectView material card over a
    // blue backdrop (effect frame 45,210,300,170 after a
    // resize from 140 tall). Guest side checks contentView
    // identity, single direct subview, bounds tracking, and
    // effect identity across Dark/Clear/vibrancy swaps; the
    // Inside button proves contentView hit-testing. Host
    // side samples the material pixel at (195,285): light
    // tint lightens the blue, dark tint darkens it, nil
    // leaves the backdrop pure, vibrancy lightens at half
    // strength.
    {
        let path = fixture("gate-effect-app.ipa");
        if !path.is_file() {
            println!("GATE gate-effect SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-effect", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let pixel = |s: &mut Session| -> Result<[i32; 3], String> {
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("effect render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (285.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    Ok([rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32])
                };
                expect(s, "Effect: light Taps: 0 F:0@0")?;
                let light = pixel(s)?;
                if !tap_button(s, "Inside") {
                    return Err("tap Inside not delivered".into());
                }
                expect(s, "Effect: light Taps: 1 F:0@0")?;
                if !tap_button(s, "Dark") {
                    return Err("tap Dark not delivered".into());
                }
                expect(s, "Effect: dark Taps: 1 F:0@0")?;
                let dark = pixel(s)?;
                if !tap_button(s, "Clear") {
                    return Err("tap Clear not delivered".into());
                }
                expect(s, "Effect: none Taps: 1 F:0@0")?;
                let none = pixel(s)?;
                if !tap_button(s, "Light") {
                    return Err("tap Light not delivered".into());
                }
                expect(s, "Effect: vibrancy Taps: 1 F:0@0")?;
                let vibrancy = pixel(s)?;
                if cfg!(target_arch = "aarch64") {
                    if none[2] < none[0] + 80 {
                        return Err(format!("backdrop not blue: {none:?}"));
                    }
                    if light[0] < none[0] + 30 {
                        return Err(format!(
                            "light material did not lighten: light={light:?} none={none:?}"
                        ));
                    }
                    if dark[2] > none[2] - 40 {
                        return Err(format!(
                            "dark material did not darken: dark={dark:?} none={none:?}"
                        ));
                    }
                    if vibrancy[0] < none[0] + 15 {
                        return Err(format!(
                            "vibrancy did not lighten: vibrancy={vibrancy:?} none={none:?}"
                        ));
                    }
                }
                Ok(())
            });
        }
    }

    // Gate-stack: UIStackView (frame 20,140,350,60,
    // spacing 10, FillEqually) with red/green/blue
    // arranged subviews at x centers 75/195/315, y 170.
    // Hide reflows the visible pair to 170,170 with a
    // white spacing gap at center, Show restores 110s,
    // Vertical flips to a 110x200 stack with 60-tall
    // rows at y centers 170/240/310, Horizontal restores.
    // Guest side checks defaults, Fill stretch, custom
    // spacing, insert/remove arranged, exact frames, and
    // sender identity; host side checks the exact label
    // plus the child colors in the rendered frame.
    {
        let path = fixture("gate-stack-app.ipa");
        if !path.is_file() {
            println!("GATE gate-stack SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-stack", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let pixel = |s: &mut Session, x_pt: f32, y_pt: f32| -> Result<[i32; 3], String> {
                    let (w, h, rgba) =
                        s.render_frame(780, 1688).ok_or("stack render_frame none")?;
                    let x = (x_pt * w as f32 / 390.0) as usize;
                    let y = (y_pt * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    Ok([rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32])
                };
                let check_px =
                    |s: &mut Session, x: f32, y: f32, want: &str| -> Result<(), String> {
                        if !cfg!(target_arch = "aarch64") {
                            return Ok(());
                        }
                        let p = pixel(s, x, y)?;
                        let ok = match want {
                            "red" => p[0] > 200 && p[1] < 80 && p[2] < 80,
                            "green" => p[1] > 200 && p[0] < 80 && p[2] < 80,
                            "blue" => p[2] > 200 && p[0] < 80 && p[1] < 80,
                            _ => p[0] > 240 && p[1] > 240 && p[2] > 240,
                        };
                        if !ok {
                            return Err(format!("pixel ({x},{y}) want {want} got {p:?}"));
                        }
                        Ok(())
                    };
                expect(s, "Stack: H 110,110,110 F:0@0")?;
                check_px(s, 75.0, 170.0, "red")?;
                check_px(s, 195.0, 170.0, "green")?;
                check_px(s, 315.0, 170.0, "blue")?;
                if !tap_button(s, "Hide") {
                    return Err("tap Hide not delivered".into());
                }
                expect(s, "Stack: H 170,170 F:0@0")?;
                check_px(s, 105.0, 170.0, "red")?;
                check_px(s, 195.0, 170.0, "white")?;
                check_px(s, 285.0, 170.0, "blue")?;
                if !tap_button(s, "Hide") {
                    return Err("tap Hide again not delivered".into());
                }
                expect(s, "Stack: H 170,170 F:0@0")?;
                if !tap_button(s, "Show") {
                    return Err("tap Show not delivered".into());
                }
                expect(s, "Stack: H 110,110,110 F:0@0")?;
                check_px(s, 195.0, 170.0, "green")?;
                if !tap_button(s, "Show") {
                    return Err("tap Show again not delivered".into());
                }
                expect(s, "Stack: H 110,110,110 F:0@0")?;
                if !tap_button(s, "Vertical") {
                    return Err("tap Vertical not delivered".into());
                }
                expect(s, "Stack: V 60,60,60 F:0@0")?;
                check_px(s, 195.0, 170.0, "red")?;
                check_px(s, 195.0, 240.0, "green")?;
                check_px(s, 195.0, 310.0, "blue")?;
                if !tap_button(s, "Horizontal") {
                    return Err("tap Horizontal not delivered".into());
                }
                expect(s, "Stack: H 110,110,110 F:0@0")?;
                check_px(s, 75.0, 170.0, "red")?;
                check_px(s, 195.0, 170.0, "green")?;
                check_px(s, 315.0, 170.0, "blue")?;
                Ok(())
            });
        }
    }

    // gate-imageview: UIImageView content modes and the
    // highlighted swap. A solid red 10x10 PNG in a 350x100
    // frame at 20,140: aspectFit centers a 100x100 square
    // (white at x=40, red at center), scaleToFill stretches
    // red to x=40, center draws natural size (white at
    // x=170, red at center), High swaps in the blue
    // highlighted PNG under aspectFit, Fit restores red.
    // Guest side checks defaults, image identity, intrinsic
    // size, and animation state; sender identity per tap.
    {
        let path = fixture("gate-imageview-app.ipa");
        if !path.is_file() {
            println!("GATE gate-imageview SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-imageview", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let pixel = |s: &mut Session, px: f32| -> Result<[i32; 3], String> {
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("imageview render_frame none")?;
                    let x = (px * w as f32 / 390.0) as usize;
                    let y = (190.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    Ok([rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32])
                };
                let red = |p: [i32; 3]| p[0] > 200 && p[1] < 60 && p[2] < 60;
                let blue = |p: [i32; 3]| p[2] > 200 && p[0] < 60 && p[1] < 60;
                let white = |p: [i32; 3]| p[0] > 200 && p[1] > 200 && p[2] > 200;
                expect(s, "Image: fit red F:0@0")?;
                if cfg!(target_arch = "aarch64") {
                    let center = pixel(s, 195.0)?;
                    let left = pixel(s, 40.0)?;
                    if !red(center) || !white(left) {
                        return Err(format!(
                            "aspectFit wrong: center={center:?} left={left:?}"
                        ));
                    }
                }
                if !tap_button(s, "Fill") {
                    return Err("tap Fill not delivered".into());
                }
                expect(s, "Image: fill red F:0@0")?;
                if cfg!(target_arch = "aarch64") {
                    let left = pixel(s, 40.0)?;
                    if !red(left) {
                        return Err(format!("scaleToFill left not red: {left:?}"));
                    }
                }
                if !tap_button(s, "Center") {
                    return Err("tap Center not delivered".into());
                }
                expect(s, "Image: center red F:0@0")?;
                if cfg!(target_arch = "aarch64") {
                    let center = pixel(s, 195.0)?;
                    let near = pixel(s, 170.0)?;
                    if !red(center) || !white(near) {
                        return Err(format!(
                            "center mode wrong: center={center:?} near={near:?}"
                        ));
                    }
                }
                if !tap_button(s, "High") {
                    return Err("tap High not delivered".into());
                }
                expect(s, "Image: fit blue F:0@0")?;
                if cfg!(target_arch = "aarch64") {
                    let center = pixel(s, 195.0)?;
                    let left = pixel(s, 40.0)?;
                    if !blue(center) || !white(left) {
                        return Err(format!(
                            "highlighted wrong: center={center:?} left={left:?}"
                        ));
                    }
                }
                if !tap_button(s, "Fit") {
                    return Err("tap Fit not delivered".into());
                }
                expect(s, "Image: fit red F:0@0")?;
                if cfg!(target_arch = "aarch64") {
                    let center = pixel(s, 195.0)?;
                    if !red(center) {
                        return Err(format!("highlighted clear not red: {center:?}"));
                    }
                }
                Ok(())
            });
        }
    }

    // Paging/zoom delegate gate: pagingEnabled scroll
    // view, three 350-wide pages at 20,110; Next/Prev turn
    // pages animated, delegate counts didScroll (D) and
    // didEndScrollingAnimation (E) and derives the page
    // from the offset. Zoom scroll view at 20,330: Zoom
    // goes 1x -> 2x (didZoom Z, red 100x100 square grows
    // over the 150,150 point), Veto makes
    // viewForZoomingInScrollView: return nil so Zoom is a
    // no-op, unvetoed Zoom returns to 1x via zoomToRect:.
    // Guest side checks defaults, clamping, inset bounds,
    // scrollRectToVisible:, and sender identity.
    {
        let path = fixture("gate-paging-app.ipa");
        if !path.is_file() {
            println!("GATE gate-paging SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-paging", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let pixel = |s: &mut Session, x_pt: f32, y_pt: f32| -> Result<[i32; 3], String> {
                    let (w, h, rgba) =
                        s.render_frame(780, 1688).ok_or("paging render_frame none")?;
                    let x = (x_pt * w as f32 / 390.0) as usize;
                    let y = (y_pt * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    Ok([rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32])
                };
                let check_px =
                    |s: &mut Session, x: f32, y: f32, want: &str| -> Result<(), String> {
                        if !cfg!(target_arch = "aarch64") {
                            return Ok(());
                        }
                        let p = pixel(s, x, y)?;
                        let ok = match want {
                            "red" => p[0] > 200 && p[1] < 80 && p[2] < 80,
                            "green" => p[1] > 200 && p[0] < 80 && p[2] < 80,
                            "blue" => p[2] > 200 && p[0] < 80 && p[1] < 80,
                            _ => p[0] > 240 && p[1] > 240 && p[2] > 240,
                        };
                        if !ok {
                            return Err(format!("pixel ({x},{y}) want {want} got {p:?}"));
                        }
                        Ok(())
                    };
                expect(s, "Page: 0 Zoom: 1.0 D:0 E:0 Z:0 V:0 F:0@0")?;
                check_px(s, 195.0, 210.0, "red")?;
                check_px(s, 170.0, 480.0, "white")?;
                if !tap_button(s, "Next") {
                    return Err("tap Next not delivered".into());
                }
                expect(s, "Page: 1 Zoom: 1.0 D:1 E:1 Z:0 V:0 F:0@0")?;
                check_px(s, 195.0, 210.0, "green")?;
                if !tap_button(s, "Next") {
                    return Err("tap Next again not delivered".into());
                }
                expect(s, "Page: 2 Zoom: 1.0 D:2 E:2 Z:0 V:0 F:0@0")?;
                check_px(s, 195.0, 210.0, "blue")?;
                if !tap_button(s, "Prev") {
                    return Err("tap Prev not delivered".into());
                }
                expect(s, "Page: 1 Zoom: 1.0 D:3 E:3 Z:0 V:0 F:0@0")?;
                check_px(s, 195.0, 210.0, "green")?;
                if !tap_button(s, "Zoom") {
                    return Err("tap Zoom not delivered".into());
                }
                expect(s, "Page: 1 Zoom: 2.0 D:3 E:3 Z:1 V:0 F:0@0")?;
                check_px(s, 170.0, 480.0, "red")?;
                if !tap_button(s, "Veto") {
                    return Err("tap Veto not delivered".into());
                }
                expect(s, "Page: 1 Zoom: 2.0 D:3 E:3 Z:1 V:1 F:0@0")?;
                if !tap_button(s, "Zoom") {
                    return Err("tap Zoom vetoed not delivered".into());
                }
                expect(s, "Page: 1 Zoom: 2.0 D:3 E:3 Z:1 V:1 F:0@0")?;
                check_px(s, 170.0, 480.0, "red")?;
                if !tap_button(s, "Veto") {
                    return Err("tap Veto off not delivered".into());
                }
                expect(s, "Page: 1 Zoom: 2.0 D:3 E:3 Z:1 V:0 F:0@0")?;
                if !tap_button(s, "Zoom") {
                    return Err("tap Zoom back not delivered".into());
                }
                expect(s, "Page: 1 Zoom: 1.0 D:3 E:3 Z:2 V:0 F:0@0")?;
                check_px(s, 170.0, 480.0, "white")?;
                Ok(())
            });
        }
    }

    // gate-web: WKWebView back/forward history. Next
    // loads Beta then Gamma, Back twice returns to Alpha
    // (repeat Back at history start is a nil no-op),
    // Fwd returns to Beta, Next loads Delta truncating
    // Gamma off the forward stack, Fail loads an https
    // URL that cannot commit (title/URL/history stay on
    // Delta), Reload replays Delta without growing
    // history. Guest side checks canGoBack/canGoForward,
    // backForwardList items, delegate sender/events;
    // host side checks the exact label plus the page
    // banner color at (340,130) inside the web view.
    {
        let path = fixture("gate-web-app.ipa");
        if !path.is_file() {
            println!("GATE gate-web SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-web", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) =
                        s.render_frame(780, 1688).ok_or("web render_frame none")?;
                    let x = (340.0 * w as f32 / 390.0) as usize;
                    let y = (130.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 200 && px[0] < 80 && px[2] < 80,
                        "blue" => px[2] > 200 && px[0] < 80 && px[1] < 80,
                        _ => px[0] > 200 && px[1] < 80 && px[2] > 200,
                    };
                    if !ok {
                        return Err(format!("banner pixel want {want} got {px:?}"));
                    }
                    Ok(())
                };
                let step = |s: &mut Session,
                            tap: Option<&str>,
                            label: &str,
                            color: &str|
                 -> Result<(), String> {
                    if let Some(title) = tap {
                        if !tap_button(s, title) {
                            return Err(format!("tap {title} not delivered"));
                        }
                    }
                    expect(s, label)?;
                    check_px(s, color)
                };
                step(s, None, "Web: Alpha back:0 fwd:0 hist:1 ev:2 F:0@0", "red")?;
                step(s, Some("Next"), "Web: Beta back:1 fwd:0 hist:2 ev:4 F:0@0", "green")?;
                step(s, Some("Next"), "Web: Gamma back:1 fwd:0 hist:3 ev:6 F:0@0", "blue")?;
                step(s, Some("Back"), "Web: Beta back:1 fwd:1 hist:3 ev:8 F:0@0", "green")?;
                step(s, Some("Back"), "Web: Alpha back:0 fwd:1 hist:3 ev:10 F:0@0", "red")?;
                step(s, Some("Back"), "Web: Alpha back:0 fwd:1 hist:3 ev:10 F:0@0", "red")?;
                step(s, Some("Fwd"), "Web: Beta back:1 fwd:1 hist:3 ev:12 F:0@0", "green")?;
                step(s, Some("Next"), "Web: Delta back:1 fwd:0 hist:3 ev:14 F:0@0", "magenta")?;
                step(s, Some("Fail"), "Web: Delta back:1 fwd:0 hist:3 ev:16 F:0@0", "magenta")?;
                step(s, Some("Reload"), "Web: Delta back:1 fwd:0 hist:3 ev:18 F:0@0", "magenta")?;
                Ok(())
            });
        }
    }

    // Gate-pasteboard: UIPasteboard, the copy/paste surface
    // real apps touch. Swatch (20,140,350,80) is red while
    // empty, green after Copy/Paste of "gate-clip", blue
    // after Multi typed items + addItems, red after Clear
    // (image round-trip then setString:nil). Guest side
    // checks singleton identity, named/unique pasteboards,
    // typed data/value access, item sets, strings/images,
    // exact changeCount deltas, and sender identity; host
    // side checks the exact label plus the swatch pixel at
    // (195,180).
    {
        let path = fixture("gate-pasteboard-app.ipa");
        if !path.is_file() {
            println!("GATE gate-pasteboard SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-pasteboard", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("pasteboard render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (180.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let p = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => p[0] > 200 && p[1] < 80 && p[2] < 80,
                        "green" => p[1] > 200 && p[0] < 80 && p[2] < 80,
                        _ => p[2] > 200 && p[0] < 80 && p[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch pixel want {want} got {p:?}"));
                    }
                    Ok(())
                };
                expect(s, "Paste: empty CC:0 F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Copy") {
                    return Err("tap Copy not delivered".into());
                }
                expect(s, "Paste: copied CC:1 F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Paste") {
                    return Err("tap Paste not delivered".into());
                }
                expect(s, "Paste: gate-clip CC:1 F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Multi") {
                    return Err("tap Multi not delivered".into());
                }
                expect(s, "Paste: 3 items CC:3 F:0@0")?;
                check_px(s, "blue")?;
                if !tap_button(s, "Clear") {
                    return Err("tap Clear not delivered".into());
                }
                expect(s, "Paste: empty CC:5 F:0@0")?;
                check_px(s, "red")?;
                Ok(())
            });
        }
    }

    // Gate-notify: NSNotificationCenter, the decoupling
    // shape nearly every real utility app uses. Selector
    // observer (GatePing, any sender), selector observer
    // filtered to one sender object, wildcard observer
    // (nil name), block observer with a removal token,
    // and a self-removing one-shot observer. Post x2
    // delivers to all four GatePing registrations with
    // the userInfo count; Other posts from a different
    // sender so the filtered observer stays silent; Once
    // x2 proves remove-inside-handler (second post only
    // reaches the wildcard); Remove drops the GatePing
    // registrations plus the block token so a final Post
    // reaches only the wildcard. Guest side checks the
    // defaultCenter singleton, independent-center
    // isolation, duplicate registration, token removal,
    // and NSNotification getters. Swatch at 20,180,350,120
    // is red idle, green after own-sender post, blue
    // after other-sender post.
    {
        let path = fixture("gate-notify-app.ipa");
        if !path.is_file() {
            println!("GATE gate-notify SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-notify", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let pixel = |s: &mut Session| -> Result<[i32; 3], String> {
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("notify render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    Ok([rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32])
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let p = pixel(s)?;
                    let ok = match want {
                        "red" => p[0] > 200 && p[1] < 80 && p[2] < 80,
                        "green" => p[1] > 150 && p[0] < 100 && p[2] < 100,
                        _ => p[2] > 200 && p[0] < 80 && p[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {p:?}"));
                    }
                    Ok(())
                };
                expect(s, "Sel:0 Fil:0 Wild:0 Block:0 Once:0 Last:0 F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Post") {
                    return Err("tap Post not delivered".into());
                }
                expect(s, "Sel:1 Fil:1 Wild:1 Block:1 Once:0 Last:1 F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Post") {
                    return Err("tap Post again not delivered".into());
                }
                expect(s, "Sel:2 Fil:2 Wild:2 Block:2 Once:0 Last:2 F:0@0")?;
                if !tap_button(s, "Other") {
                    return Err("tap Other not delivered".into());
                }
                expect(s, "Sel:3 Fil:2 Wild:3 Block:3 Once:0 Last:99 F:0@0")?;
                check_px(s, "blue")?;
                if !tap_button(s, "Once") {
                    return Err("tap Once not delivered".into());
                }
                expect(s, "Sel:3 Fil:2 Wild:4 Block:3 Once:1 Last:99 F:0@0")?;
                if !tap_button(s, "Once") {
                    return Err("tap Once again not delivered".into());
                }
                expect(s, "Sel:3 Fil:2 Wild:5 Block:3 Once:1 Last:99 F:0@0")?;
                if !tap_button(s, "Remove") {
                    return Err("tap Remove not delivered".into());
                }
                expect(s, "Sel:3 Fil:2 Wild:5 Block:3 Once:1 Last:99 F:0@0")?;
                if !tap_button(s, "Post") {
                    return Err("tap Post after remove not delivered".into());
                }
                expect(s, "Sel:3 Fil:2 Wild:6 Block:3 Once:1 Last:99 F:0@0")?;
                Ok(())
            });
        }
    }

    // Gate-gesture: UIGestureRecognizer, the touch surface
    // real apps attach to views. Card (20,110,350,170) is
    // blue; single tap defers behind double tap
    // (requireGestureRecognizerToFail) and lands after the
    // failure window tick; double tap toggles the card
    // green and suppresses single; pan pad reports exact
    // translation; swipe strip reports direction both
    // ways; Toggle disables the tap recognizers; Detach
    // removes the pan recognizer and Attach re-adds it.
    // Guest side checks subclass defaults through
    // initWithTarget:action:, attach/detach/reparent
    // identity, failure-requirement queries, and
    // sender/state in handlers; host checks exact labels
    // plus the card pixel at (195,130).
    {
        let path = fixture("gate-gesture-app.ipa");
        if !path.is_file() {
            println!("GATE gate-gesture SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-gesture", &ipa, Some(&system), &|s| {
                use android_bridge::touch::TouchPhase;
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gesture render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (130.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "green" => px[1] > 200 && px[0] < 80 && px[2] < 80,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("card pixel want {want} got {px:?}"));
                    }
                    Ok(())
                };
                let tap_at = |s: &mut Session, x: f32, y: f32| -> Result<(), String> {
                    s.touch_window(TouchPhase::Down, x, y)
                        .map_err(|e| format!("tap down {e:?}"))?;
                    s.touch_window(TouchPhase::Up, x, y)
                        .map_err(|e| format!("tap up {e:?}"))?;
                    Ok(())
                };
                let drag = |s: &mut Session,
                            points: &[(f32, f32)]|
                 -> Result<(), String> {
                    let (x, y) = points[0];
                    s.touch_window(TouchPhase::Down, x, y)
                        .map_err(|e| format!("drag down {e:?}"))?;
                    for (i, (x, y)) in points[1..].iter().enumerate() {
                        let phase = if i + 2 == points.len() {
                            TouchPhase::Up
                        } else {
                            TouchPhase::Move
                        };
                        s.touch_window(phase, *x, *y)
                            .map_err(|e| format!("drag {phase:?} {e:?}"))?;
                    }
                    Ok(())
                };
                expect(s, "Taps S:0 D:0")?;
                expect(s, "Pan: 0,0")?;
                expect(s, "Swipe: none")?;
                expect(s, "Gesture F:0@0 On:1 PanOn:1")?;
                check_px(s, "blue")?;
                // Single tap waits out the double-tap window.
                tap_at(s, 195.0, 195.0)?;
                expect(s, "Taps S:0 D:0")?;
                s.tick(400).map_err(|e| format!("tick {e:?}"))?;
                expect(s, "Taps S:1 D:0")?;
                // Double tap fires instead and zooms (green).
                tap_at(s, 195.0, 195.0)?;
                tap_at(s, 195.0, 195.0)?;
                expect(s, "Taps S:1 D:1")?;
                check_px(s, "green")?;
                s.tick(400).map_err(|e| format!("tick {e:?}"))?;
                expect(s, "Taps S:1 D:1")?;
                // Pan reports the exact drag translation.
                drag(s, &[(60.0, 385.0), (110.0, 385.0), (160.0, 385.0), (160.0, 385.0)])?;
                expect(s, "Pan: 100,0")?;
                // Swipe direction both ways.
                drag(s, &[(60.0, 525.0), (180.0, 525.0), (300.0, 525.0), (300.0, 525.0)])?;
                expect(s, "Swipe: right")?;
                drag(s, &[(300.0, 525.0), (180.0, 525.0), (60.0, 525.0), (60.0, 525.0)])?;
                expect(s, "Swipe: left")?;
                // Disabled tap recognizers do not fire.
                if !tap_button(s, "Toggle") {
                    return Err("tap Toggle not delivered".into());
                }
                expect(s, "Gesture F:0@0 On:0 PanOn:1")?;
                tap_at(s, 195.0, 195.0)?;
                s.tick(400).map_err(|e| format!("tick {e:?}"))?;
                expect(s, "Taps S:1 D:1")?;
                if !tap_button(s, "Toggle") {
                    return Err("tap Toggle not delivered".into());
                }
                expect(s, "Gesture F:0@0 On:1 PanOn:1")?;
                tap_at(s, 195.0, 195.0)?;
                s.tick(400).map_err(|e| format!("tick {e:?}"))?;
                expect(s, "Taps S:2 D:1")?;
                // Detached pan does not fire; re-attached does.
                if !tap_button(s, "Detach") {
                    return Err("tap Detach not delivered".into());
                }
                expect(s, "Gesture F:0@0 On:1 PanOn:0")?;
                drag(s, &[(60.0, 385.0), (110.0, 385.0), (110.0, 385.0)])?;
                expect(s, "Pan: 100,0")?;
                if !tap_button(s, "Attach") {
                    return Err("tap Attach not delivered".into());
                }
                expect(s, "Gesture F:0@0 On:1 PanOn:1")?;
                drag(s, &[(60.0, 385.0), (110.0, 385.0), (110.0, 385.0)])?;
                expect(s, "Pan: 50,0")?;
                expect(s, "Gesture F:0@0 On:1 PanOn:1")?;
                Ok(())
            });
        }
    }


    // Gate-timer: NSTimer/NSRunLoop, the clock/polling
    // shape real utility apps use. Fresh launch guest-side:
    // scheduled repeating timer (userInfo, tolerance,
    // fireDate, setFireDate), one-shot and block timers
    // fired by hand (invalid after, second fire a no-op),
    // unscheduled repeating timer a day past its fire date
    // silent until addTimer:forMode:, then exactly one
    // coalesced firing on runUntilDate (missed repeats do
    // not burst) rescheduled into the future, invalidate
    // stops it. Tick fires the repeating timer by hand,
    // Stop invalidates it and a later fire is a no-op.
    // Swatch at 20,180,350,120 is red fresh, green after
    // Tick, blue after Stop. No wall-clock waiting.
    {
        let path = fixture("gate-timer-app.ipa");
        if !path.is_file() {
            println!("GATE gate-timer SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-timer", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("timer render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let p = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => p[0] > 200 && p[1] < 80 && p[2] < 80,
                        "green" => p[1] > 150 && p[0] < 100 && p[2] < 100,
                        _ => p[2] > 200 && p[0] < 80 && p[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch pixel want {want} got {p:?}"));
                    }
                    Ok(())
                };
                expect(s, "Ticks:0 Once:1 Blocks:1 Late:1 Valid:1 F:0@0")?;
                if cfg!(target_arch = "aarch64") && s.report().main_return != Some(42) {
                    return Err(format!(
                        "main_return {:?} labels {:?}",
                        s.report().main_return,
                        s.ui_stats().label_texts
                    ));
                }
                check_px(s, "red")?;
                if !tap_button(s, "Tick") {
                    return Err("tap Tick not delivered".into());
                }
                expect(s, "Ticks:1 Once:1 Blocks:1 Late:1 Valid:1 F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Tick") {
                    return Err("tap Tick not delivered".into());
                }
                expect(s, "Ticks:2 Once:1 Blocks:1 Late:1 Valid:1 F:0@0")?;
                if !tap_button(s, "Stop") {
                    return Err("tap Stop not delivered".into());
                }
                expect(s, "Ticks:2 Once:1 Blocks:1 Late:1 Valid:0 F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Gate-defaults: NSUserDefaults, the settings shape
    // nearly every real utility app uses. Fresh launch:
    // registerDefaults fallbacks, missing-key zeros, suite
    // isolation guest-side; Save writes string/integer/
    // bool/double/float/array/dictionary/number/data and
    // reads every typed getter back (wrong-type getters
    // nil, dictionaryRepresentation, synchronize); Bump
    // increments the stored counter. Then a relaunch
    // WITHOUT cleaning the sandbox must hand back the
    // persisted name/count/flag/ratio/tags typed, and
    // Clear removes keys so registered fallbacks resurface
    // (setObject:nil removal included). Swatch at
    // 20,180,350,120 is red fresh, green after Save and on
    // relaunch, blue after Clear.
    {
        let path = fixture("gate-defaults-app.ipa");
        if !path.is_file() {
            println!("GATE gate-defaults SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            let expect = |s: &Session, label: &str| -> Result<(), String> {
                if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                    return Err(format!(
                        "label {label:?} missing: {:?}",
                        s.ui_stats().label_texts
                    ));
                }
                Ok(())
            };
            let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                if !cfg!(target_arch = "aarch64") {
                    return Ok(());
                }
                let (w, h, rgba) = s
                    .render_frame(780, 1688)
                    .ok_or("defaults render_frame none")?;
                let x = (195.0 * w as f32 / 390.0) as usize;
                let y = (240.0 * h as f32 / 844.0) as usize;
                let i = (y * w as usize + x) * 4;
                let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                let ok = match want {
                    "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                    "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                    _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                };
                if !ok {
                    return Err(format!("swatch want {want} got {px:?}"));
                }
                Ok(())
            };
            gate_session_app(&mut rows, "gate-defaults", &ipa, Some(&system), &|s| {
                if cfg!(target_arch = "aarch64") && s.report().main_return != Some(42) {
                    return Err(format!("main_return {:?}", s.report().main_return));
                }
                expect(s, "Name:Reg Count:7 Flag:1 Ratio:0.0 Tags:0 L:1 F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Save") {
                    return Err("tap Save not delivered".into());
                }
                expect(s, "Name:Ada Count:41 Flag:0 Ratio:2.5 Tags:2 L:1 F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Bump") {
                    return Err("tap Bump not delivered".into());
                }
                expect(s, "Name:Ada Count:42 Flag:0 Ratio:2.5 Tags:2 L:1 F:0@0")?;
                Ok(())
            });
            // Relaunch against the same sandbox: persisted
            // defaults must come back. No clean_sandbox here.
            let mut problems: Vec<String> = Vec::new();
            match android_bridge::hle_dispatch::launch_real_ipa_session_with_system(
                &ipa,
                Some(&system),
            ) {
                Ok(mut s) => {
                    if cfg!(target_arch = "aarch64") && s.report().main_return != Some(42) {
                        problems.push(format!(
                            "relaunch main_return {:?}",
                            s.report().main_return
                        ));
                    }
                    if let Err(e) =
                        expect(&s, "Name:Ada Count:42 Flag:0 Ratio:2.5 Tags:2 L:2 F:0@0")
                    {
                        problems.push(format!("relaunch {e}"));
                    }
                    if let Err(e) = check_px(&mut s, "green") {
                        problems.push(format!("relaunch {e}"));
                    }
                    if !tap_button(&mut s, "Clear") {
                        problems.push("tap Clear not delivered".into());
                    } else if let Err(e) =
                        expect(&s, "Name:Reg Count:7 Flag:1 Ratio:0.0 Tags:0 L:2 F:0@0")
                    {
                        problems.push(e);
                    }
                    if let Err(e) = check_px(&mut s, "blue") {
                        problems.push(e);
                    }
                    if s.report().fatal.is_some() {
                        problems.push(format!("relaunch fatal {:?}", s.report().fatal));
                    }
                    if !s.unknown_dispatches().is_empty() {
                        problems
                            .push(format!("relaunch unknown {:?}", s.unknown_dispatches()));
                    }
                    let detail = format!(
                        "main_return={:?} dispatches={} guest_imp={} unknown={} frame=yes{}",
                        s.report().main_return,
                        s.dispatch_count(),
                        s.guest_imp_calls(),
                        s.unknown_dispatches().len(),
                        if problems.is_empty() {
                            String::new()
                        } else {
                            format!(" PROBLEMS: {}", problems.join("; "))
                        }
                    );
                    rows.push(Row {
                        app: "gate-defaults-relaunch".into(),
                        ok: problems.is_empty(),
                        detail,
                        hard: true,
                    });
                }
                Err(e) => rows.push(Row {
                    app: "gate-defaults-relaunch".into(),
                    ok: false,
                    detail: format!("launch error: {e:?}"),
                    hard: true,
                }),
            }
        }
    }


    // Gate-json: NSJSONSerialization, the parse/write shape
    // nearly every real network app uses. Parse checks the
    // full object graph guest-side (string/integer/double/
    // bool/null/array/nested/big/negative/exponent, bool
    // objCType "c" vs integer "q" vs double "d", immutable
    // containers/leaves by default, mutable on request,
    // fragments only with AllowFragments, escape and
    // surrogate-pair decoding, deep isValidJSONObject);
    // Write checks exact sorted/pretty/slash-escaped bytes,
    // bool true/false round-trip, fragment gating, and
    // invalid-graph errors; Bad checks malformed inputs all
    // fail nil with NSCocoaErrorDomain 3840. Swatch at
    // 20,180,350,120 is red ready/bad, green parsed, blue
    // written.
    {
        let path = fixture("gate-json-app.ipa");
        if !path.is_file() {
            println!("GATE gate-json SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-json", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("json render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Json Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Parse") {
                    return Err("tap Parse not delivered".into());
                }
                expect(s, "Json Ada 41 2.5 On:1 Tags:2 F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Write") {
                    return Err("tap Write not delivered".into());
                }
                expect(s, "Write Sorted:13 Pretty:41 F:0@0")?;
                check_px(s, "blue")?;
                if !tap_button(s, "Bad") {
                    return Err("tap Bad not delivered".into());
                }
                expect(s, "Bad Err:3840 Dom:NSCocoaErrorDomain F:0@0")?;
                check_px(s, "red")?;
                Ok(())
            });
        }
    }

    // Gate-date: NSDate/NSDateFormatter/NSTimeZone/NSLocale,
    // the timestamp shape nearly every real app uses. Fresh
    // launch guest-side: fixed epoch instant arithmetic
    // (reference interval, adding, compare, earlier/later,
    // distant bounds), named zones UTC and Asia/Kolkata
    // (secondsFromGMT 0/19800, unknown zone nil, fixed
    // offset), locale identifier/language/country, and a
    // UTC formatter formatting 2023-11-14 22:13:20, parsing
    // it back to the exact epoch, rejecting garbage and a
    // non-leap Feb 29, and rolling past midnight in
    // Kolkata. Format switches to a named pattern
    // (Tue, Nov 14, 2023, weekday Tuesday), Parse reads
    // leap day 2024-02-29 12:00:00 back to epoch
    // 1709208000. Swatch at 20,180,350,120 is red fresh,
    // green after Format, blue after Parse.
    {
        let path = fixture("gate-date-app.ipa");
        if !path.is_file() {
            println!("GATE gate-date SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-date", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("date render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                if cfg!(target_arch = "aarch64") && s.report().main_return != Some(42) {
                    return Err(format!(
                        "main_return {:?} labels {:?}",
                        s.report().main_return,
                        s.ui_stats().label_texts
                    ));
                }
                expect(s, "UTC:2023-11-14 22:13:20 F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Format") {
                    return Err("tap Format not delivered".into());
                }
                expect(s, "Fmt:Tue, Nov 14, 2023 F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Parse") {
                    return Err("tap Parse not delivered".into());
                }
                expect(s, "Parse:1709208000 F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Gate-url: NSURLComponents/NSURLQueryItem, the
    // endpoint/deep-link shape nearly every real app uses.
    // Parse checks decoded parts with percent-encoded twins,
    // query items (flag nil value, empty value, plus stays
    // plus), ranges, IPv6, relative resolution, auth
    // encoding, copy/equality, encodingInvalidCharacters;
    // Build checks setter/queryItem percent-encoding (& and
    // = encoded, + left alone) and verbatim percent-encoded
    // items; Bad checks invalid strings and invalid shapes
    // (relative path with host, port without host) are nil,
    // no-query nil items vs empty-items empty query. Swatch
    // at 20,180,350,120 is red ready/bad, green parsed,
    // blue built.
    {
        let path = fixture("gate-url-app.ipa");
        if !path.is_file() {
            println!("GATE gate-url SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-url", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("url render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Url Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Parse") {
                    return Err("tap Parse not delivered".into());
                }
                expect(s, "Url example.com 8443 Items:4 F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Build") {
                    return Err("tap Build not delivered".into());
                }
                expect(s, "Build api.example.com Items:4 F:0@0")?;
                check_px(s, "blue")?;
                if !tap_button(s, "Bad") {
                    return Err("tap Bad not delivered".into());
                }
                expect(s, "Bad Nil:4 Empty:21 F:0@0")?;
                check_px(s, "red")?;
                Ok(())
            });
        }
    }

    // Gate-calendar: NSCalendar/NSDateComponents, the
    // split/build/add/diff shape nearly every real utility
    // app uses. Fresh launch checks unset fields reading
    // NSIntegerMax, components.date nil without a calendar
    // and exact with one (timeZone override), weekend,
    // granularity equality/compare, next 9am. Split checks
    // UTC and Asia/Kolkata components of one instant,
    // weekday/quarter/weekOfYear, ordinality, range,
    // symbols, startOfDay, and building the instant back.
    // Add checks month-end clamping (Jan 31 to Feb 28/29,
    // Feb 29 +1y), wall-clock day adds across DST in
    // America/New_York (23h spring, 25h fall), compound
    // and week adds, and setting day/weekday/hour. Diff
    // checks an age-like span both ways, isValidDate
    // rejecting Feb 29 common-year/month 13/Apr 31/hour
    // 24/minute 60, overflow normalization, and
    // weekday-ordinal/week-of-year shapes. Swatch at
    // 20,180,350,120 is red ready/diff, green split,
    // blue added.
    {
        let path = fixture("gate-calendar-app.ipa");
        if !path.is_file() {
            println!("GATE gate-calendar SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-calendar", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("calendar render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Cal Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Split") {
                    return Err("tap Split not delivered".into());
                }
                expect(s, "Cal 2023-11-14 Tue Q4 F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Add") {
                    return Err("tap Add not delivered".into());
                }
                expect(s, "Add Feb29 DST23h F:0@0")?;
                check_px(s, "blue")?;
                if !tap_button(s, "Diff") {
                    return Err("tap Diff not delivered".into());
                }
                expect(s, "Diff 3y9m30d Bad:5 F:0@0")?;
                check_px(s, "red")?;
                Ok(())
            });
        }
    }

    // Gate-numberformat: NSNumberFormatter decimal,
    // currency and percent styles in en_US and en_IN.
    // Fresh launch checks decimal grouping (en_US 3s,
    // en_IN 3 then 2s, secondary size 2), grouping off,
    // and one-shot localized currency/percent defaults.
    // Money checks locale currency (INR Indian grouping,
    // USD), two fraction digits, explicit zero fraction
    // digits, and an explicit currency code override.
    // Percent checks scaling, zero then one fraction
    // digit, fraction padding, and signed rounding modes
    // (halfEven, ceiling, floor, halfUp). Parse checks
    // grouped decimal, Indian currency and percent
    // round-trips and nil for invalid text. Swatch at
    // 20,180,350,120 is red ready/parse, green money,
    // blue percent.
    {
        let path = fixture("gate-numberformat-app.ipa");
        if !path.is_file() {
            println!("GATE gate-numberformat SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-numberformat", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("numberformat render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Num Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Money") {
                    return Err("tap Money not delivered".into());
                }
                expect(s, "Money INR 1,23,456.79 F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Percent") {
                    return Err("tap Percent not delivered".into());
                }
                expect(s, "Pct 12.3% R:2/4 F:0@0")?;
                check_px(s, "blue")?;
                if !tap_button(s, "Parse") {
                    return Err("tap Parse not delivered".into());
                }
                expect(s, "Parse OK Bad:1 F:0@0")?;
                check_px(s, "red")?;
                Ok(())
            });
        }
    }

    // Gate-datauuid: NSData/NSMutableData and NSUUID.
    // Fresh launch checks content equality/hash, hex
    // description, subdata/getBytes ranges, UTF-8 string
    // round-trip and rangeOfData forward/backwards/
    // anchored/restricted search. Base64 checks padding
    // shapes, decode round-trips, 64/76 line wrapping
    // with LF/CR/CRLF endings, ignore-unknown decoding
    // and strict invalid nil. Mutate checks zero length,
    // mutableBytes, append/increase/setLength, replace
    // grow/shrink, reset, setData, copy snapshot,
    // mutableCopy, capacity and write/read file
    // round-trips. UUID checks case normalization,
    // equality/hash, UUID bytes round-trip, strict
    // invalid nil and random version-4 shape. Swatch at
    // 20,180,350,120 is red ready/uuid, green base64,
    // blue mutate.
    {
        let path = fixture("gate-datauuid-app.ipa");
        if !path.is_file() {
            println!("GATE gate-datauuid SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-datauuid", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("datauuid render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Data Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Base64") {
                    return Err("tap Base64 not delivered".into());
                }
                expect(s, "B64 SGVsbG8= F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Mutate") {
                    return Err("tap Mutate not delivered".into());
                }
                expect(s, "Mut Len:7 F:0@0")?;
                check_px(s, "blue")?;
                if !tap_button(s, "UUID") {
                    return Err("tap UUID not delivered".into());
                }
                expect(s, "UUID E621E1F8 F:0@0")?;
                check_px(s, "red")?;
                Ok(())
            });
        }
    }

    // Gate-regex: NSRegularExpression validation/search/
    // replace shape. Fresh launch checks named groups with
    // rangeWithName, whole/group ranges, non-participating
    // NSNotFound, lazy vs greedy, UTF-16 ranges and
    // initWithPattern. Match checks matchesInString order,
    // enumerate with completion and stop, matching options
    // (anchored, transparent/non-anchoring region bounds),
    // pattern options (case, dot, multiline, comments,
    // ignore-metacharacters) and ICU syntax (\\Q quoting,
    // comment/atomic groups, class intersection, word
    // boundaries, backreferences). Replace checks template
    // $n/$0/\\$/$10, range-limited and mutable replacement,
    // replacementStringForResult offset, and escaped
    // pattern/template round-trips. Bad checks invalid
    // patterns are nil with NSCocoaErrorDomain 2048.
    // Swatch at 20,180,350,120 is red ready/bad, green
    // match, blue replace.
    {
        let path = fixture("gate-regex-app.ipa");
        if !path.is_file() {
            println!("GATE gate-regex SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-regex", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("regex render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Regex Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Match") {
                    return Err("tap Match not delivered".into());
                }
                expect(s, "Match Hits:3 F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Replace") {
                    return Err("tap Replace not delivered".into());
                }
                expect(s, "Repl host/bob F:0@0")?;
                check_px(s, "blue")?;
                if !tap_button(s, "Bad") {
                    return Err("tap Bad not delivered".into());
                }
                expect(s, "Bad Nil:5 F:0@0")?;
                check_px(s, "red")?;
                Ok(())
            });
        }
    }

    // Gate-scanner: NSScanner/NSCharacterSet parsing shape.
    // Fresh launch checks predefined set membership,
    // inverted/superset/equality, and mutable union,
    // intersection, remove and invert. Scan checks signed
    // and hex scans, overflow clamping with excess-digit
    // consumption, hex floats with 0x and p exponent, and
    // double overflow/underflow. Text checks scanString
    // case handling returning the actual substring,
    // scanUpToString, character-set scans, and UTF-16
    // scanLocation. Skip checks default whitespace-and-
    // newline skipping, explicit nil and custom skip sets,
    // locale decimal separator, and bitmap representation
    // round-trip with a plane-1 member. Swatch at
    // 20,180,350,120 is red ready/skip, green scan, blue
    // text.
    {
        let path = fixture("gate-scanner-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scanner SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scanner", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("scanner render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Scanner Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Scan") {
                    return Err("tap Scan not delivered".into());
                }
                expect(s, "Scan Max F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Text") {
                    return Err("tap Text not delivered".into());
                }
                expect(s, "Text HELLO F:0@0")?;
                check_px(s, "blue")?;
                if !tap_button(s, "Skip") {
                    return Err("tap Skip not delivered".into());
                }
                expect(s, "Skip Nil F:0@0")?;
                check_px(s, "red")?;
                Ok(())
            });
        }
    }

    // Gate-decimal: NSDecimalNumber money shape. Fresh
    // launch checks parsing and identity (trailing-zero
    // normalization, equality/hash, mantissa construction,
    // NaN ordering, scanning parse stopping at junk,
    // locale separator as NSLocale and locale dictionary,
    // 39-digit rounding). Math checks exact base-10
    // arithmetic, a 60-digit-span sum, 38-significant-digit
    // division, powers and NaN propagation. Round checks
    // plain/down/up/bankers handlers, negative scale,
    // behavior on arithmetic, NSDecimalNoScale stock
    // handler, default behavior round-trip and lenient
    // divide-by-zero. Value checks exact integer accessors
    // past f64 precision, NSNumber interop and the
    // NSDecimal struct round-trip. Swatch at 20,180,350,120
    // is red ready/value, green math, blue round.
    {
        let path = fixture("gate-decimal-app.ipa");
        if !path.is_file() {
            println!("GATE gate-decimal SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-decimal", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("decimal render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Decimal Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Math") {
                    return Err("tap Math not delivered".into());
                }
                expect(s, "Math Third F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Round") {
                    return Err("tap Round not delivered".into());
                }
                expect(s, "Round Bankers F:0@0")?;
                check_px(s, "blue")?;
                if !tap_button(s, "Value") {
                    return Err("tap Value not delivered".into());
                }
                expect(s, "Value Exact F:0@0")?;
                check_px(s, "red")?;
                Ok(())
            });
        }
    }

    // Gate-orderedset: NSOrderedSet/NSMutableOrderedSet/
    // NSCountedSet collection shape. Fresh launch checks
    // first-occurrence dedupe on every constructor,
    // order-sensitive equality with count hash, subset and
    // intersect against ordered and plain sets, reversed
    // set, objectsAtIndexes, enumerators and block
    // enumeration forward/reverse. Mutate checks add/insert/
    // set/replace/exchange/remove, move to end, union/
    // minus/intersect, comparator sort and predicate
    // filter. Counted checks distinct count versus
    // countForObject multiplicity through add/remove,
    // factories, count-sensitive equality and copy
    // independence. Swatch at 20,180,350,120 is red ready,
    // green mutate, blue counted.
    {
        let path = fixture("gate-orderedset-app.ipa");
        if !path.is_file() {
            println!("GATE gate-orderedset SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-orderedset", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("orderedset render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Ordered Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Mutate") {
                    return Err("tap Mutate not delivered".into());
                }
                expect(s, "Mutate Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Counted") {
                    return Err("tap Counted not delivered".into());
                }
                expect(s, "Counted Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Gate-indexset: NSIndexSet/NSMutableIndexSet shape.
    // Fresh launch checks constructors, boundary queries
    // with NSNotFound, range contains/intersects/count,
    // equality with range hash, description ranges,
    // getIndexes draining through the in/out range pointer,
    // block enumeration forward/reverse/in-range/stop,
    // passing-test queries and fast enumeration. Mutate
    // checks add/remove, positive and negative shift,
    // copy independence, and a guest set driving host
    // objectsAtIndexes:/insertObjects:atIndexes: fresh
    // after mutation. Ranges checks coalesced range
    // enumeration clipped and reversed, plus a host-created
    // set from indexesOfObjectsPassingTest: answering
    // drain/enumerate/ranges/fast-enumeration/hash.
    // Swatch at 20,180,350,120 is red ready, green
    // mutate, blue ranges.
    {
        let path = fixture("gate-indexset-app.ipa");
        if !path.is_file() {
            println!("GATE gate-indexset SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-indexset", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("indexset render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Index Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Mutate") {
                    return Err("tap Mutate not delivered".into());
                }
                expect(s, "Mutate Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Ranges") {
                    return Err("tap Ranges not delivered".into());
                }
                expect(s, "Ranges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Gate-filemanager: NSFileManager shape. Fresh launch
    // checks the defaultManager singleton, search-path and
    // temporary directories, directory/file creation with
    // no implicit parents (existing destination 516,
    // missing directory 260 in NSCocoaErrorDomain), the
    // one-byte isDirectory out-parameter, sorted listing,
    // attributes and permission predicates, and NSString
    // path surgery. Mutate checks copy/move of files and
    // trees with existing/missing/parentless destinations,
    // creation attributes and setAttributes round-trips,
    // URL listing, subpaths and enumerator agreement,
    // file-system attributes, NSData/NSString interop, and
    // removal. Links checks relative and dangling symbolic
    // links (destination round-trip, own type/size in
    // attributes, copy-as-link), hard-link reference counts
    // and shared writes, replace with a missing replacement
    // leaving the destination intact, trash, and directory
    // changing. Swatch at 20,180,350,120 is red ready,
    // green mutate, blue links.
    {
        let path = fixture("gate-filemanager-app.ipa");
        if !path.is_file() {
            println!("GATE gate-filemanager SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-filemanager", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("filemanager render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Files Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Mutate") {
                    return Err("tap Mutate not delivered".into());
                }
                expect(s, "Mutate Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Links") {
                    return Err("tap Links not delivered".into());
                }
                expect(s, "Links Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Archive: NSKeyedArchiver/Unarchiver and
    // NSPropertyListSerialization. Ready checks keyed
    // round-trips with shared-reference identity, secure
    // class checks (wrong class and garbage are nil +
    // 4864) and an instance archiver. File checks archive
    // to file, overwrite, missing parent, top-level coder
    // fields and class-name substitution. Plist checks
    // binary/XML/OpenStep round-trips with format
    // out-parameter, mutability options, and invalid
    // format / non-plist types at 3840. Swatch at
    // 20,180,350,120 is red ready, green file, blue plist.
    {
        let path = fixture("gate-archive-app.ipa");
        if !path.is_file() {
            println!("GATE gate-archive SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-archive", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("archive render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Archive Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "File") {
                    return Err("tap File not delivered".into());
                }
                expect(s, "File Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Plist") {
                    return Err("tap Plist not delivered".into());
                }
                expect(s, "Plist Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Predicate: NSPredicate/NSCompoundPredicate/
    // NSComparisonPredicate and NSSortDescriptor. Ready
    // checks format predicates (%@ argument array through
    // initWithFormat:argumentArray:, %K, [cd] options in
    // predicateFormat and description, IN/BETWEEN/ANY,
    // SELF, initWithValue: and comparison introspection).
    // Sort checks nil-key descriptors, keyPath init,
    // multi-key custom-selector sorting, value equality
    // and hash, missing key values first, mutable sort.
    // Filter checks compound type/subpredicates, $variable
    // substitution both ways, mutable filter and set
    // filter/sort. Swatch at 20,180,350,120 is red ready,
    // green sort, blue filter.
    {
        let path = fixture("gate-predicate-app.ipa");
        if !path.is_file() {
            println!("GATE gate-predicate SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-predicate", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("predicate render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Predicate Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Sort") {
                    return Err("tap Sort not delivered".into());
                }
                expect(s, "Sort Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Filter") {
                    return Err("tap Filter not delivered".into());
                }
                expect(s, "Filter Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Attributed: NSAttributedString and
    // NSMutableAttributedString with NSParagraphStyle.
    // Ready checks class factories, empty-attributes
    // equality/hash, runs with an attribute-free gap
    // (effective range covers the gap, nil lookup),
    // substring clipping and copy/mutableCopy. Style
    // checks paragraph defaults, setParagraphStyle:
    // copying every field, value equality/hash, style as
    // an attribute value and NSTextTab. Edit checks
    // enumeration over gaps (empty dict / nil, longest
    // coalescing, reverse, stop), add/remove/set
    // attributes, text edits and the mutableString
    // backing. Swatch at 20,180,350,120 is red ready,
    // green style, blue edit.
    {
        let path = fixture("gate-attributed-app.ipa");
        if !path.is_file() {
            println!("GATE gate-attributed SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-attributed", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("attributed render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Attributed Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Style") {
                    return Err("tap Style not delivered".into());
                }
                expect(s, "Style Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edit") {
                    return Err("tap Edit not delivered".into());
                }
                expect(s, "Edit Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Measurement: NSMeasurement with NSUnit dimension
    // subclasses and NSMeasurementFormatter. Ready checks
    // symbols, base units, unit value equality/hash, the
    // linear converter, conversions (temperature constant
    // included), canBeConvertedToUnit: across dimensions,
    // mixed-unit add/subtract, cross-unit equality/hash
    // (1 km == 1000 m), description and copy. Format checks
    // medium default style, providedUnit at short/medium/
    // long (long singularizes), naturalScale 1500 m to
    // 1.5 km, temperatureWithoutUnit dropping only
    // temperature, and a custom number formatter. Custom
    // checks a converter-built dimension and a plain
    // symbol-only NSUnit. Swatch at 20,180,350,120 is red
    // ready, green format, blue custom.
    {
        let path = fixture("gate-measurement-app.ipa");
        if !path.is_file() {
            println!("GATE gate-measurement SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-measurement", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("measurement render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Measurement Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Format") {
                    return Err("tap Format not delivered".into());
                }
                expect(s, "Format Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Custom") {
                    return Err("tap Custom not delivered".into());
                }
                expect(s, "Custom Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // IndexPath: NSIndexPath as table and collection
    // apps use it. Ready checks row/item in section,
    // equality and hash across constructors, empty and
    // single paths, adding/removing without mutating the
    // original, copy-is-self, and the iOS description
    // shape at every length. Compare checks ordering
    // (prefix first), NSNotFound row round-trip and the
    // NSUIntegerMax index. Extract checks getIndexes:
    // and getIndexes:range: clipping, plus dictionary
    // key and set member lookup by an equal path.
    // Swatch at 20,180,350,120 is red ready, green
    // compare, blue extract.
    {
        let path = fixture("gate-indexpath-app.ipa");
        if !path.is_file() {
            println!("GATE gate-indexpath SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-indexpath", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("indexpath render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "IndexPath Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Compare") {
                    return Err("tap Compare not delivered".into());
                }
                expect(s, "Compare Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Extract") {
                    return Err("tap Extract not delivered".into());
                }
                expect(s, "Extract Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // NSCache: the image/data cache shape. Ready checks
    // defaults, name copy and nil, evicts flag, equal-key
    // lookup, value identity, NSNull values, replacement,
    // removal and independent caches. Evict checks
    // count-limit LRU eviction (a hit refreshes recency),
    // delegate cache:willEvictObject: for limit eviction
    // only, and shrinking the limit. Cost checks
    // cost-limit eviction, replacement refreshing recency,
    // and zero meaning no limit. Swatch at 20,180,350,120
    // is red ready, green evict, blue cost.
    {
        let path = fixture("gate-cache-app.ipa");
        if !path.is_file() {
            println!("GATE gate-cache SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-cache", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("cache render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Cache Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Evict") {
                    return Err("tap Evict not delivered".into());
                }
                expect(s, "Evict Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Cost") {
                    return Err("tap Cost not delivered".into());
                }
                expect(s, "Cost Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSCharacterSet: predefined membership, URL allowed
    // sets (percent never a member, path vs query on ?),
    // string/range/init construction, equality and hash,
    // inverted/superset, immutable copy identity, bitmap
    // round-trip with a plane-1 member. Mutate checks
    // mutable algebra and copy independence. Encode checks
    // percent-encoding, trimming, splitting and range
    // search driven by a set. Swatch at 20,180,350,120 is
    // red ready, green mutate, blue encode.
    {
        let path = fixture("gate-charset-app.ipa");
        if !path.is_file() {
            println!("GATE gate-charset SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-charset", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("charset render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Charset Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Mutate") {
                    return Err("tap Mutate not delivered".into());
                }
                expect(s, "Mutate Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Encode") {
                    return Err("tap Encode not delivered".into());
                }
                expect(s, "Encode Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // NSISO8601DateFormatter: default internet date-time
    // in GMT, option shapes (full date, space, empty,
    // week, fractional rounding). Zone checks a set zone
    // shifting wall time with signed offset suffixes,
    // basic form, class one-shot, copy independence, nil
    // zone reset. Parse checks offset round-trips and
    // strict option-matched shapes. Swatch at
    // 20,180,350,120 is red ready, green zone, blue parse.
    {
        let path = fixture("gate-iso8601-app.ipa");
        if !path.is_file() {
            println!("GATE gate-iso8601 SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-iso8601", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("iso8601 render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Iso8601 Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Zone") {
                    return Err("tap Zone not delivered".into());
                }
                expect(s, "Zone Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Parse") {
                    return Err("tap Parse not delivered".into());
                }
                expect(s, "Parse Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSByteCountFormatter: file-style defaults with
    // nonnumeric zero and rounding promotion. Styles
    // checks memory/binary scaling with KiB labels and
    // allowed-units caps with grouped counts. Edges
    // checks actual byte count, zero pads, inclusion
    // switches, nil answers, copy independence. Swatch
    // at 20,180,350,120 is red ready, green styles,
    // blue edges.
    {
        let path = fixture("gate-bytecount-app.ipa");
        if !path.is_file() {
            println!("GATE gate-bytecount SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-bytecount", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("bytecount render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ByteCount Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Styles") {
                    return Err("tap Styles not delivered".into());
                }
                expect(s, "Styles Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSDateInterval: closed bounds with inclusive
    // endpoints, end-date and Swift-name initializers,
    // value equality/hash, default init near now.
    // Overlap checks touching/disjoint intersects,
    // intersection cuts and start-then-duration
    // compare. Edges checks zero-duration instants,
    // fractional durations, nil answers, distinct
    // copy, description. Swatch at 20,180,350,120 is
    // red ready, green overlap, blue edges.
    {
        let path = fixture("gate-dateinterval-app.ipa");
        if !path.is_file() {
            println!("GATE gate-dateinterval SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-dateinterval", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("dateinterval render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Interval Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Overlap") {
                    return Err("tap Overlap not delivered".into());
                }
                expect(s, "Overlap Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSDateIntervalFormatter: medium/medium defaults,
    // same-day date once, date-only month/year elision,
    // short/long shapes, locale/calendar round-trip.
    // Zone checks time-only, both-none empty, Kolkata
    // wall-time shift and date rollover. Edges checks
    // template win/clear, interval and
    // stringForObjectValue: agreement, nil answers,
    // distinct independent copy. Swatch at 20,180,350,120
    // is red ready, green zone, blue edges.
    {
        let path = fixture("gate-intervalformat-app.ipa");
        if !path.is_file() {
            println!("GATE gate-intervalformat SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-intervalformat", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("intervalformat render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Format Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Zone") {
                    return Err("tap Zone not delivered".into());
                }
                expect(s, "Zone Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSRelativeDateTimeFormatter: numeric/full defaults,
    // ago/in phrasing, zero future, rounding promotion,
    // units styles. Styles checks named landmarks with
    // numeric fallback, date-components sign, locale and
    // calendar round-trip. Edges checks time-interval
    // agreement, stringForObjectValue: date-only, nil
    // answers, distinct independent copy. Swatch at
    // 20,180,350,120 is red ready, green styles, blue edges.
    {
        let path = fixture("gate-relativedate-app.ipa");
        if !path.is_file() {
            println!("GATE gate-relativedate SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-relativedate", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("relativedate render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Relative Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Styles") {
                    return Err("tap Styles not delivered".into());
                }
                expect(s, "Styles Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSDateComponentsFormatter: positional default clock
    // reading, units styles. Styles checks allowedUnits
    // truncation, maximumUnitCount with fractional folding,
    // approximation/time-remaining phrases, components and
    // date-pair agreement, localizedString class one-shot
    // real not batch stub, referenceDate and calendar
    // round-trip. Edges checks stringForObjectValue:
    // components-only, nil answers, distinct independent
    // copy. Swatch at 20,180,350,120 is red ready, green
    // styles, blue edges.
    {
        let path = fixture("gate-componentsformat-app.ipa");
        if !path.is_file() {
            println!("GATE gate-componentsformat SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-componentsformat", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("componentsformat render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Components Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Styles") {
                    return Err("tap Styles not delivered".into());
                }
                expect(s, "Styles Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSListFormatter: English Oxford-comma joins and
    // the localizedString class one-shot. Join checks
    // locale conjunctions (de/fr/es with e-before-i,
    // ja ideographic commas, nil locale back to English)
    // and itemFormatter decimal grouping with description
    // fallback. Edges checks stringForObjectValue:
    // array-only, nil answers, distinct independent copy
    // keeping the item formatter. Swatch at 20,180,350,120
    // is red ready, green join, blue edges.
    {
        let path = fixture("gate-listformat-app.ipa");
        if !path.is_file() {
            println!("GATE gate-listformat SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-listformat", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("listformat render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "List Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Join") {
                    return Err("tap Join not delivered".into());
                }
                expect(s, "Join Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSPersonNameComponentsFormatter: default/medium
    // given family. Styles checks short nickname plus
    // family initial, long prefix/quoted nickname/
    // suffix, abbreviated initials, family-first ja/ko
    // locales, phonetic representation, the
    // localizedString class one-shot with phonetic
    // option, annotated text. Edges checks parsing
    // prefix/nickname/middle/suffix, stringForObjectValue:
    // components-only, nil answers, distinct independent
    // copies. Swatch at 20,180,350,120 is red ready,
    // green styles, blue edges.
    {
        let path = fixture("gate-personname-app.ipa");
        if !path.is_file() {
            println!("GATE gate-personname SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-personname", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("personname render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Person Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Styles") {
                    return Err("tap Styles not delivered".into());
                }
                expect(s, "Styles Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSEnergyFormatter: medium defaults, joules under a
    // kilojoule and kilojoules at and above. Units checks
    // named-unit conversion through joules, long words
    // singular at one, short symbols, food Calories.
    // Edges checks unitStringFromJoules:usedUnit:
    // out-pointer units, stringForObjectValue:
    // NSNumber-only, parsing NO with error description,
    // stable default number formatter, distinct
    // independent copies. Swatch at 20,180,350,120 is red
    // ready, green units, blue edges.
    {
        let path = fixture("gate-energy-app.ipa");
        if !path.is_file() {
            println!("GATE gate-energy SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-energy", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("energy render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Energy Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Units") {
                    return Err("tap Units not delivered".into());
                }
                expect(s, "Units Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSMassFormatter: medium defaults, grams under a
    // kilogram and kilograms at and above. Units checks
    // named-unit conversion through kilograms, long words
    // singular at one, short symbols, person pounds.
    // Edges checks unitStringFromKilograms:usedUnit:
    // out-pointer units, stringForObjectValue:
    // NSNumber-only, parsing NO with error description,
    // stable default number formatter, distinct
    // independent copies. Swatch at 20,180,350,120 is red
    // ready, green units, blue edges.
    {
        let path = fixture("gate-mass-app.ipa");
        if !path.is_file() {
            println!("GATE gate-mass SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-mass", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("mass render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Mass Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Units") {
                    return Err("tap Units not delivered".into());
                }
                expect(s, "Units Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // NSLengthFormatter: medium defaults, millimeters
    // under a centimeter, centimeters under a meter,
    // meters under a kilometer, kilometers at and above.
    // Units checks named-unit conversion through meters,
    // long words singular at one, short symbols, person
    // height feet and inches. Edges checks
    // unitStringFromMeters:usedUnit: out-pointer units,
    // stringForObjectValue: NSNumber-only, parsing NO
    // with error description, stable default number
    // formatter, distinct independent copies. Swatch at
    // 20,180,350,120 is red ready, green units, blue
    // edges.
    {
        let path = fixture("gate-length-app.ipa");
        if !path.is_file() {
            println!("GATE gate-length SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-length", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("length render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Length Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Units") {
                    return Err("tap Units not delivered".into());
                }
                expect(s, "Units Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSUndoManager: selector actions round-trip with
    // the action name carried to redo, fresh
    // registration clears redo, will/did notifications.
    // Groups checks nested groups folding into one undo,
    // undoNestedGroup innermost only, undo closing an
    // open group. Edges checks handler blocks, the
    // invocation proxy, levelsOfUndo trimming, nested
    // disable, discardable, removeAllActionsWithTarget:,
    // runLoopModes. Swatch at
    // 20,180,350,120 is red ready, green units, blue
    // edges.
    {
        let path = fixture("gate-undo-app.ipa");
        if !path.is_file() {
            println!("GATE gate-undo SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-undo", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("undo render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Undo Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Groups") {
                    return Err("tap Groups not delivered".into());
                }
                expect(s, "Groups Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSProgress: defaults indeterminate/cancellable/
    // not pausable, fraction clamps. Tree checks
    // implicit children under becomeCurrent, discrete
    // opting out, explicit pending counts, finished
    // children adding pending, nested current restore.
    // Edges checks cancel/pause/resume propagation with
    // handlers once, file/throughput userInfo sync,
    // descriptions, void, subscriber token,
    // performAsCurrent. Swatch at
    // 20,180,350,120 is red ready, green units, blue
    // edges.
    {
        let path = fixture("gate-nsprogress-app.ipa");
        if !path.is_file() {
            println!("GATE gate-nsprogress SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-nsprogress", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("nsprogress render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Progress Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Tree") {
                    return Err("tap Tree not delivered".into());
                }
                expect(s, "Tree Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSOperationQueue: defaults unlimited/not suspended,
    // mainQueue serial named, currentQueue nil outside.
    // Queue checks suspended holding, queuePriority order,
    // barrier ordering, duplicate add ignored, finished
    // leaving operations, progress lifetime counts.
    // Edges checks dependencies, cancelled finishing
    // without blocks with completion running, zero
    // concurrency holding, cancelAll while suspended,
    // threadPriority clamp. Swatch at 20,180,350,120 is
    // red ready, green queue, blue edges.
    {
        let path = fixture("gate-opqueue-app.ipa");
        if !path.is_file() {
            println!("GATE gate-opqueue SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-opqueue", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("opqueue render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "OpQueue Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Queue") {
                    return Err("tap Queue not delivered".into());
                }
                expect(s, "Queue Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // NSInvocationOperation: result nil before running,
    // invocation carries target/selector/retained
    // arguments. Run checks initWithTarget: on a queue
    // and initWithInvocation: with setArgument: both
    // delivering the argument and capturing -result.
    // Edges checks cancelled never invoking, -main
    // invoking once, dependencies gating, nil object.
    // Swatch at 20,180,350,120 is red ready, green run,
    // blue edges.
    {
        let path = fixture("gate-invop-app.ipa");
        if !path.is_file() {
            println!("GATE gate-invop SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-invop", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("invop render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "InvOp Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSAffineTransform: +transform identity with
    // transformStruct round-trip. Run checks the
    // translate/rotate/scale conveniences prepending
    // (translate then scale leaves the translation
    // unscaled, scale then translate scales it, rotate
    // around the translated origin) and transformSize:
    // sign. Edges checks append after versus prepend
    // before, copy independence, nil append, invert and
    // singular invert, initWithTransform: copy and nil,
    // concat/set no-op. Swatch at 20,180,350,120 is red
    // ready, green run, blue edges.
    {
        let path = fixture("gate-affine-app.ipa");
        if !path.is_file() {
            println!("GATE gate-affine SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-affine", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("affine render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Affine Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSValueTransformer: registry starts with the six
    // builtin names, unknown/nil names nil, base class
    // no-reverse NSObject, one shared builtin instance.
    // Run checks negate boolValue both ways (nil to
    // YES, string parsing), is-nil versus NSNull, and
    // keyed/secure unarchive round-trips with nil and
    // corrupt data reading nil. Edges registers a guest
    // subclass under its own name (exact instance back,
    // names 6 to 7, uppercase/lowercase), shadows the
    // negate builtin, removal resurfaces the builtin
    // and drops the custom name. Swatch at 20,180,350,120
    // is red ready, green run, blue edges.
    {
        let path = fixture("gate-transformer-app.ipa");
        if !path.is_file() {
            println!("GATE gate-transformer SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-transformer", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("transformer render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Transformer Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSLock/NSRecursiveLock/NSCondition/
    // NSConditionLock: ready checks name round-trip,
    // tryLock contention, free lockBeforeDate: past
    // the deadline, recursive nesting counts,
    // signal/broadcast unlocked, condition-lock
    // gating and unlockWithCondition: handover. Run
    // checks held lock timeouts, waitUntilDate:
    // timing out NO with the lock kept, and
    // lockWhenCondition:beforeDate: acquiring past
    // the deadline. Edges checks setName:nil clears,
    // held recursive lockBeforeDate:, default
    // condition 0 mismatch leaving it unlocked, and
    // name surviving initWithCondition:. Swatch at
    // 20,180,350,120 is red ready, green run, blue
    // edges.
    {
        let path = fixture("gate-lock-app.ipa");
        if !path.is_file() {
            println!("GATE gate-lock SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-lock", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("lock render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Lock Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSHashTable/NSMapTable/NSPointerArray/
    // NSPointerFunctions: ready checks duplicate
    // equal add keeping count, member/contains,
    // nil answers, map overwrite, NULL pointer
    // slot. Run checks set algebra, nil-object
    // map removal, compact/setCount:/replace.
    // Edges checks pointer-functions personality
    // surviving re-init on all three. Swatch at
    // 20,180,350,120 is red ready, green run, blue
    // edges.
    {
        let path = fixture("gate-hashtable-app.ipa");
        if !path.is_file() {
            println!("GATE gate-lock SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-hashtable", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("hashtable render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Hash Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSPipe/NSFileHandle: ready checks one handle
    // instance per end, distinct descriptors, bytes
    // queueing write-to-read and draining in pieces,
    // standard 0/1/2, null device empty. Run checks
    // writer close draining to EOF, double close NO,
    // reader close failing writes. Edges checks
    // wrong-direction and seek/truncate modern
    // spellings answering NO/nil, re-init fresh pipe.
    // Swatch at
    // 20,180,350,120 is red ready, green run, blue
    // edges.
    {
        let path = fixture("gate-pipe-app.ipa");
        if !path.is_file() {
            println!("GATE gate-pipe SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-pipe", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("pipe render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Pipe Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSDataDetector: ready checks link and phone
    // matches with exact ranges and payloads plus the
    // NSRegularExpression superclass. Run checks date,
    // address and transit results and enumerateMatches.
    // Edges checks unsupported masks failing nil with an
    // error, unsupported bits masked, email/www links,
    // range restriction, anchored option, plain init
    // and re-init. Swatch at 20,180,350,120 is red
    // ready, green run, blue edges.
    {
        let path = fixture("gate-datadetector-app.ipa");
        if !path.is_file() {
            println!("GATE gate-datadetector SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-datadetector", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("datadetector render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Detector Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSOrthography: ready checks a custom language map
    // with canonicalized script codes and dominant-first
    // allScripts/allLanguages. Run checks default
    // orthographies by language tag. Edges checks unknown
    // script nil, copy/equality/hash, keyed archive
    // round-trip, plain init and re-init. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-orthography-app.ipa");
        if !path.is_file() {
            println!("GATE gate-orthography SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-orthography", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("orthography render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Ortho Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSLinguisticTagger: ready checks available schemes
    // by unit/language and lexical/name tags with token
    // ranges. Run checks tag-at-index spellings, sentence
    // and token ranges, enumerate blocks and the class
    // spellings. Edges checks JoinNames, OmitWords,
    // possible tags with scores, orthography handling and
    // dominant language by script/stopwords. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-linguistictagger-app.ipa");
        if !path.is_file() {
            println!("GATE gate-linguistictagger SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-linguistictagger", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("linguistictagger render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Tagger Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSXMLParser: ready checks namespace processing with
    // prefix mapping, DTD defaults and entity expansion,
    // CDATA, comment and processing instruction events.
    // Run checks external entity resolution through the
    // delegate, ignorable whitespace and declaration
    // events. Edges checks well-formedness errors with
    // parserError identity, delegate abort, encodings and
    // the external entity policy. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-xmlparser-app.ipa");
        if !path.is_file() {
            println!("GATE gate-xmlparser SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-xmlparser", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("xmlparser render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Parser Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSFileWrapper: ready checks regular file, directory
    // and symbolic link kinds, uniquified child keys and
    // synthesized attributes. Run checks the serialized
    // representation round-trip and deep copy. Edges
    // checks atomic write with name updating, read back,
    // matchesContentsOfURL: and the missing-URL error.
    // Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-filewrapper-app.ipa");
        if !path.is_file() {
            println!("GATE gate-filewrapper SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-filewrapper", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("filewrapper render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Wrapper Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSStream: ready checks data input chunked reads
    // with getBuffer and end status plus memory output.
    // Run checks buffer output short writes, file
    // truncate-once with append writes and read back,
    // and the bound pair. Edges checks scheduled
    // delegate events and the missing-file open error.
    // Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-stream-app.ipa");
        if !path.is_file() {
            println!("GATE gate-stream SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-stream", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("stream render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Stream Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSHTTPCookie: ready checks properties validation,
    // Set-Cookie parsing and request header fields.
    // Run checks storage matching, replace, expired
    // deletion and sorting. Edges checks accept
    // policies and shared/group storage identity.
    // Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-cookie-app.ipa");
        if !path.is_file() {
            println!("GATE gate-cookie SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-cookie", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("cookie render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Cookie Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSHost: ready checks the current host and cached
    // loopback aliases. Run checks unknown and invalid
    // nil answers, an address-only host and canonical
    // address forms. Edges checks cache flush and
    // disable identity and plain init. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-host-app.ipa");
        if !path.is_file() {
            println!("GATE gate-host SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-host", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("host render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Host Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSNetService/Browser: ready checks init
    // normalization, TXT round-trip and scheduled
    // publish. Run checks browse, resolve, collision
    // and not-found errors. Edges checks removal on
    // stop, domain search and silent unscheduled use. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-netservice-app.ipa");
        if !path.is_file() {
            println!("GATE gate-netservice SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-netservice", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("netservice render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Net Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSUbiquitousKeyValueStore: ready checks
    // defaultStore identity and typed round-trips. Run
    // checks coercion, dictionaryRepresentation and the
    // first-synchronize InitialSync notification. Edges
    // checks nil removal and the quota-violation
    // notification for an over-long key. Local sandbox
    // persistence only, no iCloud. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-kvstore-app.ipa");
        if !path.is_file() {
            println!("GATE gate-kvstore SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-kvstore", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("kvstore render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "KV Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSFileCoordinator: ready checks presenter
    // registration, purposeIdentifier, coordinated read
    // and intent URL/options. Run checks coordinated
    // write, read+write copy, intent access on a queue
    // and coordinated move with presenter callbacks.
    // Edges checks the ForUploading snapshot copy, cancel
    // failing with NSUserCancelledError, coordinated
    // delete and presenter removal. Single guest process
    // only, no cross-process arbitration. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-coordinator-app.ipa");
        if !path.is_file() {
            println!("GATE gate-coordinator SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-coordinator", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("coordinator render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Coord Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // NSItemProvider: ready checks plain-text registration,
    // UTI conformance, canLoadObjectOfClass and
    // suggestedName. Run checks loadItem, loadData as
    // public.text, loadObject NSString and a file copy
    // under tmp. Edges checks open-in-place file load,
    // block-handler and preview loads answering
    // item-unavailable, and an empty provider. Single
    // guest process only, no drag/drop daemon. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-itemprovider-app.ipa");
        if !path.is_file() {
            println!("GATE gate-itemprovider SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-itemprovider", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("itemprovider render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Provider Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSFilePromiseProvider: ready checks promised type listed,
    // delegate and userInfo round-trip. Run checks the
    // promised load answering item-unavailable (delegate
    // completion block cannot be minted) while a normally
    // registered string still loads. Edges checks delegate
    // and userInfo clearing and a second promised type.
    // Single guest process only. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-filepromise-app.ipa");
        if !path.is_file() {
            println!("GATE gate-filepromise SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-filepromise", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("filepromise render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Promise Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSFileProviderManager: ready checks domain fields, equality,
    // default manager singleton and storage URL. Run checks the
    // in-process registry add/list and scoped storage URL.
    // Edges checks signal answering server-unreachable
    // (no daemon here), replace-in-place, and remove then
    // remove-again answering noSuchItem.
    // Single guest process only. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-fileprovider-app.ipa");
        if !path.is_file() {
            println!("GATE gate-fileprovider SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-fileprovider", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("fileprovider render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Provider Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // NSFileProviderService: ready checks name round-trip,
    // equality and hash by name, plain init with nil name.
    // Run checks the connection request answering nil plus
    // server-unreachable (no daemon or extension host
    // here, none faked). Edges checks copy keeping the
    // name and a second request answering the same.
    // Single guest process only. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-fileservice-app.ipa");
        if !path.is_file() {
            println!("GATE gate-fileservice SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-fileservice", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("fileservice render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Service Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSMetadataQuery: ready checks property round-trips
    // and defaults. Run checks start gathering nothing
    // (no Spotlight index or metadata daemon here, none
    // faked) with empty results. Edges checks
    // enumeration never calling its block and stop
    // then restart.
    // Single guest process only. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-metadataquery-app.ipa");
        if !path.is_file() {
            println!("GATE gate-metadataquery SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-metadataquery", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("metadataquery render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Query Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // NSMetadataItem: ready checks real filesystem
    // attributes of a written file. Run checks content
    // type tree, modification date and indexed
    // attributes answering nil (no Spotlight index or
    // metadata daemon here, none faked). Edges checks
    // a missing file, plain init and equality by path.
    // Single guest process only. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-metadataitem-app.ipa");
        if !path.is_file() {
            println!("GATE gate-metadataitem SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-metadataitem", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("metadataitem render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Item Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // NSMetadataQueryResultGroup + Tuple: ready checks
    // attribute/value/results/count held in-process.
    // Run checks nested subgroup resultCount. Edges
    // checks plain init nil/empty/zero and equality
    // and copy. No Spotlight index or metadata daemon
    // here, none faked; query never vends either.
    // Single guest process only. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-metadatagroup-app.ipa");
        if !path.is_file() {
            println!("GATE gate-metadatagroup SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-metadatagroup", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("metadatagroup render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Group Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // NSNotificationQueue: ready checks defaultQueue
    // singleton and ASAP coalescing with nothing
    // posted before the run loop runs. Run checks
    // run-loop delivery, PostNow and dequeue. Edges
    // checks custom modes and center isolation. No
    // cross-process notification service here, none
    // faked.
    // Single guest process only. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-notifyqueue-app.ipa");
        if !path.is_file() {
            println!("GATE gate-notifyqueue SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-notifyqueue", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("notifyqueue render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Queue Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // NSBackgroundActivityScheduler: ready checks
    // identifier and defaults. Run checks setter
    // round-trips and a scheduled block recorded
    // in-process, never invoked, shouldDefer true.
    // Edges checks invalidate dropping it. No
    // background-activity daemon here, none faked.
    // Single guest process only. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-bgactivity-app.ipa");
        if !path.is_file() {
            println!("GATE gate-bgactivity SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-bgactivity", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("bgactivity render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Activity Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSException: ready checks name, reason and
    // userInfo held values. Run checks initWithName:,
    // empty call stacks and description. Edges checks
    // copy, plain init and nil reason/userInfo. Raise
    // is proven in the foundation unit test; an
    // uncaught raise ends the guest call here.
    // Single guest process only. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-exception-app.ipa");
        if !path.is_file() {
            println!("GATE gate-exception SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-exception", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("exception render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Exception Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSProcessInfo: ready checks the singleton and
    // non-empty process name, arguments, environment,
    // pid, host and user. Run checks held processName,
    // fresh copies, guest OS 18.0.0, host readings and
    // an activity token ended once. Edges checks plain
    // init identity sharing process state and the
    // automatic termination flag. Invalid input is
    // proven in the foundation unit test; it raises on
    // the host here. Single guest process only. Swatch
    // at 20,180,350,120 is red ready, green run, blue
    // edges.
    {
        let path = fixture("gate-processinfo-app.ipa");
        if !path.is_file() {
            println!("GATE gate-processinfo SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-processinfo", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("processinfo render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ProcessInfo Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSCachedURLResponse: ready checks held response,
    // data, userInfo and storagePolicy
    // AllowedInMemoryOnly. Run checks copy equality,
    // hash and description, and the two-argument init
    // nil userInfo with policy Allowed. Edges checks
    // plain init nil response/data/userInfo policy
    // Allowed and nil userInfo NotAllowed. Invalid
    // input is proven in the foundation unit test; it
    // raises on the host here. Swatch at 20,180,350,120
    // is red ready, green run, blue edges.
    {
        let path = fixture("gate-cachedresponse-app.ipa");
        if !path.is_file() {
            println!("GATE gate-cachedresponse SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-cachedresponse", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("cachedresponse render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CachedResponse Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSClassDescription: ready checks
    // plain init no described class no
    // registration, empty key arrays,
    // inverse nil. Run checks
    // initWithForClass:/initWithFor: and
    // register:for: hold values, identity
    // equality. Edges checks invalidate
    // clears registration, re-init clears
    // described, hash differs.
    // Invalid values proven in foundation
    // unit test. Swatch red/green/blue.
    {
        let path = fixture("gate-classdescription-app.ipa");
        if !path.is_file() {
            println!("GATE gate-classdescription SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-classdescription", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("classdescription render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ClassDescription Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSScriptClassDescription: ready
    // checks plain init no names no
    // dictionary, event code 0, empty key
    // arrays. Run checks
    // initWithSuiteName:className:dictionary:
    // holds values and key, code and
    // command queries read the held
    // dictionary. Edges checks re-init
    // clears names and dictionary, hash
    // differs. Invalid values proven in
    // foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-scriptclassdescription-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scriptclassdescription SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scriptclassdescription", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("scriptclassdescription render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ScriptClassDescription Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSScriptCoercionHandler: ready
    // checks shared singleton, plain init
    // no coercers, built-in NSString to
    // NSNumber. Run checks registered
    // host coercer dispatch, NSURL and
    // NSArray built-ins, guest coercer
    // opaque. Edges checks re-init clears
    // registrations, hash differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-scriptcoercionhandler-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scriptcoercionhandler SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scriptcoercionhandler", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("scriptcoercionhandler render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ScriptCoercionHandler Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSScriptCommand: ready checks plain
    // init nothing held, not well formed,
    // empty evaluations, current nil. Run
    // checks description, arguments,
    // direct parameter, receivers and
    // script error held, execute nil,
    // suspend and resume. Edges checks
    // nil clears, re-init clears, hash
    // differs. Invalid values proven in
    // foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-scriptcommand-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scriptcommand SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scriptcommand", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("scriptcommand render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ScriptCommand Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSExistsCommand: ready checks
    // plain init holds none exists
    // false. Run checks held receivers
    // specifier exists true, well
    // formed with description.
    // Edges checks error number,
    // suspend/resume, re-init
    // clears exists false, hash
    // differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-existscommand-app.ipa");
        if !path.is_file() {
            println!("GATE gate-existscommand SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-existscommand", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("existscommand render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ExistsCommand Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSCreateCommand: ready checks
    // plain init holds none,
    // resolved dictionary empty,
    // execution nil. Run checks
    // CreateClassDescription and
    // KeyDictionary arguments held
    // for real, well formed.
    // Edges checks error number,
    // suspend/resume, re-init
    // clears arguments, hash
    // differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-createcommand-app.ipa");
        if !path.is_file() {
            println!("GATE gate-createcommand SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-createcommand", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("createcommand render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CreateCommand Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSQuitCommand: ready checks
    // plain init holds none,
    // saveOptions Ask, execution nil. Run checks
    // SaveOptions argument held
    // for real (Yes then No),
    // well formed with description.
    // Edges checks error number,
    // suspend/resume, re-init
    // clears arguments to Ask, hash
    // differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-quitcommand-app.ipa");
        if !path.is_file() {
            println!("GATE gate-quitcommand SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-quitcommand", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("quitcommand render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "QuitCommand Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSCloseCommand: ready checks
    // plain init holds none,
    // saveOptions Ask, execution nil. Run checks
    // SaveOptions argument held
    // for real (Yes then No),
    // well formed with description.
    // Edges checks error number,
    // suspend/resume, re-init
    // clears arguments to Ask, hash
    // differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-closecommand-app.ipa");
        if !path.is_file() {
            println!("GATE gate-closecommand SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-closecommand", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("closecommand render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CloseCommand Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSSetCommand: ready checks
    // plain init holds none,
    // execution nil. Run checks
    // setReceiversSpecifier: splits
    // child specifier into parent
    // receivers and child key, well
    // formed with description.
    // Edges checks error number,
    // suspend/resume, re-init
    // clears receivers and key, hash
    // differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-setcommand-app.ipa");
        if !path.is_file() {
            println!("GATE gate-setcommand SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-setcommand", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("setcommand render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SetCommand Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSMoveCommand: ready checks
    // plain init holds none,
    // execution nil. Run checks
    // setReceiversSpecifier: splits
    // child specifier into parent
    // receivers and child key, well
    // formed with description.
    // Edges checks error number,
    // suspend/resume, re-init
    // clears receivers and key, hash
    // differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-movecommand-app.ipa");
        if !path.is_file() {
            println!("GATE gate-movecommand SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-movecommand", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("movecommand render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "MoveCommand Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSDeleteCommand: ready checks
    // plain init holds none,
    // execution nil. Run checks
    // setReceiversSpecifier: splits
    // child specifier into parent
    // receivers and child key, well
    // formed with description.
    // Edges checks error number,
    // suspend/resume, re-init
    // clears receivers and key, hash
    // differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-deletecommand-app.ipa");
        if !path.is_file() {
            println!("GATE gate-deletecommand SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-deletecommand", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("deletecommand render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DeleteCommand Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSCloneCommand: ready checks
    // plain init holds none,
    // execution nil. Run checks
    // setReceiversSpecifier: splits
    // child specifier into parent
    // receivers and child key, well
    // formed with description.
    // Edges checks error number,
    // suspend/resume, re-init
    // clears receivers and key, hash
    // differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-clonecommand-app.ipa");
        if !path.is_file() {
            println!("GATE gate-clonecommand SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-clonecommand", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("clonecommand render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CloneCommand Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSGetCommand: ready checks
    // plain init holds none get
    // empty. Run checks held receivers
    // specifier get one entry, well
    // formed with description.
    // Edges checks error number,
    // suspend/resume, re-init
    // clears get empty, hash
    // differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-getcommand-app.ipa");
        if !path.is_file() {
            println!("GATE gate-getcommand SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-getcommand", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("getcommand render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "GetCommand Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSCountCommand: ready checks
    // plain init holds none counts
    // 0. Run checks held receivers
    // specifier counts 1, well
    // formed with description.
    // Edges checks error number,
    // suspend/resume, re-init
    // clears counts 0, hash
    // differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-countcommand-app.ipa");
        if !path.is_file() {
            println!("GATE gate-countcommand SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-countcommand", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("countcommand render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CountCommand Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSPositionalSpecifier: ready
    // checks plain init position 0
    // no specifier. Run checks before
    // position holds the index
    // specifier, insertion container
    // key and index derived, evaluate
    // nil. Edges checks after,
    // replace and end indices,
    // re-init clears, hash differs.
    // Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-positionalspecifier-app.ipa");
        if !path.is_file() {
            println!("GATE gate-positionalspecifier SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-positionalspecifier", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("positionalspecifier render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PositionalSpecifier Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSMorphologyCustomPronoun:
    // ready checks plain init all
    // forms nil, en supported with
    // five required keys, ja not.
    // Run checks held five forms.
    // Edges checks copy value
    // equality, nil setter and
    // re-init clear, hash. Invalid
    // values proven in foundation
    // unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-morphologycustompronoun-app.ipa");
        if !path.is_file() {
            println!("GATE gate-morphologycustompronoun SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-morphologycustompronoun", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("morphologycustompronoun render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "MorphologyCustomPronoun Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSPresentationIntent: ready
    // checks plain init paragraph
    // identity 0 no parent. Run
    // checks header nested in block
    // quote, list ordinal, code
    // hint, table alignments.
    // Edges checks equivalence
    // ignoring identity and parent,
    // copy equality, row and
    // column, re-init paragraph.
    // Invalid values proven in
    // foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-presentationintent-app.ipa");
        if !path.is_file() {
            println!("GATE gate-presentationintent SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-presentationintent", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("presentationintent render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PresentationIntent Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSProxy: ready checks root
    // class, nil superclass,
    // isProxy, weak references,
    // identity equality. Run checks
    // responds only to its own
    // selectors and no signature
    // invented. Edges checks second
    // proxy unequal, identity hash,
    // re-init, finalize. Forwarding
    // raises in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-proxy-app.ipa");
        if !path.is_file() {
            println!("GATE gate-proxy SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-proxy", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("proxy render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Proxy Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSURLHandle: ready checks
    // plain init notLoaded and
    // canInit data yes http no.
    // Run checks cached data URL
    // load, properties, clients,
    // flush and background load.
    // Edges checks http failure,
    // begin and cancel, byte
    // hooks, failure reason,
    // writeData, registration.
    // Invalid values proven in
    // foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-urlhandle-app.ipa");
        if !path.is_file() {
            println!("GATE gate-urlhandle SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-urlhandle", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("urlhandle render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "URLHandle Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSUserNotification: ready
    // checks defaults undelivered.
    // Run checks writable fields
    // round-trip. Edges checks
    // copy fields, identity
    // equality, nil clears,
    // re-init defaults. Invalid
    // values proven in foundation
    // unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-usernotification-app.ipa");
        if !path.is_file() {
            println!("GATE gate-usernotification SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-usernotification", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("usernotification render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "UserNotification Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSUserNotificationAction:
    // ready checks plain init
    // nils. Run checks designated
    // init holds identifier and
    // title. Edges checks copy
    // fields, identity equality,
    // re-init clears. Invalid
    // values proven in foundation
    // unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-usernotificationaction-app.ipa");
        if !path.is_file() {
            println!("GATE gate-usernotificationaction SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-usernotificationaction", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("usernotificationaction render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "UserNotificationAction Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSUserNotificationCenter:
    // ready checks default center
    // shared, delegate nil, lists
    // empty. Run checks delegate,
    // schedule dedupe, deliver
    // presented. Edges checks
    // remove delivered and
    // scheduled, remove all,
    // delegate nil. Invalid
    // values proven in foundation
    // unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-usernotificationcenter-app.ipa");
        if !path.is_file() {
            println!("GATE gate-usernotificationcenter SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-usernotificationcenter", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("usernotificationcenter render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "UserNotificationCenter Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSXPCCoder: ready checks
    // plain init connection and
    // userInfo nil, keyed coding.
    // Run checks userInfo, XPC
    // object and keyed fields. Edges
    // checks replace, absent nil,
    // clear, re-init. Invalid values
    // proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-xpccoder-app.ipa");
        if !path.is_file() {
            println!("GATE gate-xpccoder SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-xpccoder", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("xpccoder render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "XPCCoder Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSUserScriptTask: ready
    // checks plain init scriptURL
    // nil. Run checks designated
    // init holds URL, execute
    // records. Edges checks re-init
    // clears, init again, identity.
    // Invalid values proven in
    // foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-userscripttask-app.ipa");
        if !path.is_file() {
            println!("GATE gate-userscripttask SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-userscripttask", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("userscripttask render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "UserScriptTask Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSUserUnixTask: ready
    // checks plain init scriptURL
    // and standard handles nil.
    // Run checks designated init
    // holds URL and handles,
    // execute with arguments
    // records. Edges checks nil
    // handle clears, re-init
    // clears, identity. Invalid
    // values proven in foundation
    // unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-userunixtask-app.ipa");
        if !path.is_file() {
            println!("GATE gate-userunixtask SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-userunixtask", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("userunixtask render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "UserUnixTask Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSUserAppleScriptTask: ready
    // checks plain init scriptURL
    // nil. Run checks designated
    // init holds URL, execute with
    // Apple event records. Edges
    // checks re-init clears, nil
    // event, identity. Invalid
    // values proven in foundation
    // unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-userapplescripttask-app.ipa");
        if !path.is_file() {
            println!("GATE gate-userapplescripttask SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-userapplescripttask", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("userapplescripttask render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "UserAppleScriptTask Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSUserAutomatorTask: ready
    // checks plain init scriptURL
    // and variables nil. Run checks
    // designated init holds URL and
    // empty variables, execute with
    // input records. Edges checks
    // re-init clears, nil input,
    // identity. Invalid values
    // proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-userautomatortask-app.ipa");
        if !path.is_file() {
            println!("GATE gate-userautomatortask SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-userautomatortask", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("userautomatortask render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "UserAutomatorTask Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSSpellServer: ready checks
    // plain init delegate nil. Run
    // checks delegate held,
    // register and word check
    // record and answer NO, run
    // records. Edges checks nil
    // delegate clears, re-init
    // clears, identity. Invalid
    // values proven in foundation
    // unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-spellserver-app.ipa");
        if !path.is_file() {
            println!("GATE gate-spellserver SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-spellserver", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("spellserver render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SpellServer Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSInflectionRule: ready
    // checks plain init not
    // automatic, preferred NO.
    // Run checks automaticRule
    // fresh automatic,
    // can-inflect records NO.
    // Edges checks re-init
    // clears, identity. Invalid
    // values proven in foundation
    // unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-inflectionrule-app.ipa");
        if !path.is_file() {
            println!("GATE gate-inflectionrule SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-inflectionrule", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("inflectionrule render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "InflectionRule Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSInflectionRuleExplicit:
    // ready checks plain init
    // morphology nil. Run checks
    // designated init holds
    // morphology, can-inflect
    // records NO. Edges checks
    // re-init clears, identity.
    // Invalid values proven in
    // foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-inflectionruleexplicit-app.ipa");
        if !path.is_file() {
            println!("GATE gate-inflectionruleexplicit SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-inflectionruleexplicit", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("inflectionruleexplicit render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "InflectionExplicit Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSTermOfAddress: ready
    // checks plain init kind
    // none, nils. Run checks
    // class kinds fresh,
    // currentUser no profile,
    // localized holds language
    // and pronouns. Edges checks
    // other kinds, re-init
    // clears, identity. Invalid
    // values proven in foundation
    // unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-termofaddress-app.ipa");
        if !path.is_file() {
            println!("GATE gate-termofaddress SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-termofaddress", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("termofaddress render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TermOfAddress Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSLocalizedNumberFormatRule:
    // ready checks plain init not
    // automatic. Run checks
    // automatic fresh automatic
    // instances. Edges checks
    // re-init clears, identity.
    // Invalid values proven in
    // foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-localizednumberformatrule-app.ipa");
        if !path.is_file() {
            println!("GATE gate-localizednumberformatrule SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-localizednumberformatrule", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("localizednumberformatrule render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "NumberFormatRule Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSFileSecurity: ready
    // checks plain init
    // initialized and
    // supportsSecureCoding. Run
    // checks copy fresh carrying
    // initialized. Edges checks
    // re-init, identity. Invalid
    // values proven in foundation
    // unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-filesecurity-app.ipa");
        if !path.is_file() {
            println!("GATE gate-filesecurity SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-filesecurity", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("filesecurity render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "FileSecurity Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSKeyValueObservation:
    // ready checks plain init
    // valid. Run checks
    // invalidate flips once,
    // second observation
    // independent. Edges checks
    // invalidate idempotent,
    // re-init resets, identity.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-keyvalueobservation-app.ipa");
        if !path.is_file() {
            println!("GATE gate-keyvalueobservation SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-keyvalueobservation", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("keyvalueobservation render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "KVOObservation Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // NSKeyValueSharedObserversSnapshot:
    // ready checks plain init
    // initialized and empty. Run
    // checks a second snapshot
    // independent. Edges checks
    // re-init, identity. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-keyvaluesharedobserverssnapshot-app.ipa");
        if !path.is_file() {
            println!("GATE gate-keyvaluesharedobserverssnapshot SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-keyvaluesharedobserverssnapshot", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-keyvaluesharedobserverssnapshot render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "KVOSnapshot Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSPurgeableData:
    // ready checks initWithLength
    // accessed at count one. Run
    // checks append and discard
    // while accessed doing
    // nothing. Edges checks
    // discard at zero access
    // dropping bytes, begin NO
    // after. Invalid values
    // proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-purgeabledata-app.ipa");
        if !path.is_file() {
            println!("GATE gate-purgeabledata SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-purgeabledata", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-purgeabledata render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PurgeableData Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UICubicTimingParameters:
    // ready checks plain init
    // ease-in-out points, type,
    // self or nil. Run checks
    // named curves. Edges checks
    // custom points and copy.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-cubictimingparameters-app.ipa");
        if !path.is_file() {
            println!("GATE gate-cubictimingparameters SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-cubictimingparameters", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-cubictimingparameters render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CubicTiming Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UISpringTimingParameters:
    // ready checks plain init
    // zero velocity, type, self
    // or nil. Run checks damping
    // ratio and duration/bounce.
    // Edges checks physics init
    // and copy. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-springtimingparameters-app.ipa");
        if !path.is_file() {
            println!("GATE gate-springtimingparameters SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-springtimingparameters", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-springtimingparameters render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SpringTiming Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UIAcceleration: ready checks
    // plain init zero sample. Run
    // checks timestamp and x/y/z
    // held. Edges checks second
    // sample independence. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-acceleration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-acceleration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-acceleration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-acceleration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Acceleration Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UIAccelerometer: ready checks
    // shared singleton, nil delegate,
    // zero interval. Run checks
    // delegate/interval held, no
    // fake event. Edges checks
    // clearing and re-set. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-accelerometer-app.ipa");
        if !path.is_file() {
            println!("GATE gate-accelerometer SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-accelerometer", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-accelerometer render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Accelerometer Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UIScreenMode: ready checks
    // plain init zero size, square
    // pixels. Run checks size and
    // ratio held. Edges checks
    // invalid refused, old stays.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-screenmode-app.ipa");
        if !path.is_file() {
            println!("GATE gate-screenmode SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-screenmode", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-screenmode render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ScreenMode Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UIDictationPhrase: ready
    // checks plain init empty text.
    // Run checks text and
    // alternatives held. Edges
    // checks nil text refused.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-dictationphrase-app.ipa");
        if !path.is_file() {
            println!("GATE gate-dictationphrase SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-dictationphrase", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-dictationphrase render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DictationPhrase Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UILexiconEntry: ready checks
    // plain init empty strings. Run
    // checks user input and
    // document text held. Edges
    // checks nil refused, old
    // stays. Swatch red/green/blue.
    {
        let path = fixture("gate-lexiconentry-app.ipa");
        if !path.is_file() {
            println!("GATE gate-lexiconentry SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-lexiconentry", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-lexiconentry render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "LexiconEntry Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSStringDrawingContext: ready
    // checks untouched defaults.
    // Run checks scale factor and
    // tracking held. Edges checks
    // invalid refused and copy.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-stringdrawingcontext-app.ipa");
        if !path.is_file() {
            println!("GATE gate-stringdrawingcontext SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-stringdrawingcontext", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-stringdrawingcontext render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "StringDrawingContext Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSDataAsset: ready checks
    // plain init empty name, no
    // data. Run checks name, data
    // and type held. Edges checks
    // nil refused, old stays.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-dataasset-app.ipa");
        if !path.is_file() {
            println!("GATE gate-dataasset SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-dataasset", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-dataasset render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DataAsset Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UIMenuItem: ready checks
    // plain init empty title, no
    // action. Run checks title and
    // action held. Edges checks
    // nil refused, old stays.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-menuitem-app.ipa");
        if !path.is_file() {
            println!("GATE gate-menuitem SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-menuitem", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-menuitem render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "MenuItem Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UIAccessibilityCustomRotor: ready checks
    // ready checks plain init no
    // name, type zero, no block.
    // Run checks name, block and
    // system type held. Edges checks
    // nil and negative refused.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-customrotor-app.ipa");
        if !path.is_file() {
            println!("GATE gate-customrotor SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-customrotor", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-customrotor render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CustomRotor Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UIBarButtonItemGroup: ready checks
    // ready checks plain init no
    // items, flags off. Run checks
    // items, representative, flags
    // and menu held. Edges checks
    // nil items refused, old stays.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-barbuttongroup-app.ipa");
        if !path.is_file() {
            println!("GATE gate-barbuttongroup SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-barbuttongroup", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-barbuttongroup render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "BarButtonGroup Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UIAccessibilityCustomRotorItemResult: ready checks
    // ready checks plain init no
    // target element or range.
    // Run checks handles held,
    // setters move, nil clears.
    // Edges checks nil held real.
    // nil items refused, old stays.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-rotorresult-app.ipa");
        if !path.is_file() {
            println!("GATE gate-rotorresult SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-rotorresult", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-rotorresult render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "RotorResult Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UIAccessibilityCustomRotorSearchPredicate: ready checks
    // ready checks plain init no
    // current item, direction 0.
    // Run checks item and
    // direction held. Edges checks
    // bad direction refused.
    // nil items refused, old stays.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-rotorpredicate-app.ipa");
        if !path.is_file() {
            println!("GATE gate-rotorpredicate SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-rotorpredicate", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-rotorpredicate render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "RotorPredicate Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UIAccessibilityLocationDescriptor: ready checks
    // ready checks plain init no
    // name, zero point, no view.
    // Run checks name, point and
    // view held. Edges checks
    // nil name refused.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-locationdescriptor-app.ipa");
        if !path.is_file() {
            println!("GATE gate-locationdescriptor SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-locationdescriptor", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-locationdescriptor render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "LocationDescriptor Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UIBarMinimization: ready checks
    // ready checks plain init all
    // behaviors automatic.
    // Run checks behaviors held.
    // Edges checks unknown
    // behavior refused, old stays.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-barminimization-app.ipa");
        if !path.is_file() {
            println!("GATE gate-barminimization SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-barminimization", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-barminimization render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "BarMinimization Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UIActivityItemsConfiguration: ready checks
    // plain init no providers, no
    // objects, no local object.
    // Run checks providers, local
    // object, interactions held.
    // Edges checks nil array and
    // unknown interaction refused.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-activityitemsconfig-app.ipa");
        if !path.is_file() {
            println!("GATE gate-activityitemsconfig SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-activityitemsconfig", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-activityitemsconfig render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ActivityItemsConfig Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // UIBarButtonItemBadge: ready checks
    // plain init no string, no
    // colors, no font.
    // Run checks count badge,
    // colors and font held.
    // Edges checks negative count
    // and nil string refused.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-barbuttonbadge-app.ipa");
        if !path.is_file() {
            println!("GATE gate-barbuttonbadge SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-barbuttonbadge", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-barbuttonbadge render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "BarButtonBadge Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // UIBandSelectionInteraction: ready checks
    // plain init enabled, state
    // possible, zero rect, no
    // handlers.
    // Run checks handler,
    // disabling and should-begin
    // handler held.
    // Edges checks nil handler
    // refused.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-bandselection-app.ipa");
        if !path.is_file() {
            println!("GATE gate-bandselection SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-bandselection", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-bandselection render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "BandSelection Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // UIArrangementViewState: ready checks
    // plain init visible,
    // horizontal axis, z zero.
    // Run checks hidden,
    // vertical axis, z index
    // held.
    // Edges checks unknown split
    // axis refused.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-arrangementviewstate-app.ipa");
        if !path.is_file() {
            println!("GATE gate-arrangementviewstate SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-arrangementviewstate", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-arrangementviewstate render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ArrangementViewState Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // UICalendarSelection: ready checks
    // plain init no updates.
    // Run checks each update
    // adds one, second counts
    // on its own.
    // Edges checks identity and
    // description count.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-calendarselection-app.ipa");
        if !path.is_file() {
            println!("GATE gate-calendarselection SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-calendarselection", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-calendarselection render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CalendarSelection Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // UICalendarViewDecoration: ready
    // checks plain init kind
    // none, no handles.
    // Run checks color, image
    // and custom view factories
    // hold values.
    // Edges checks nil and
    // unknown size refused.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-calendarviewdecoration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-calendarviewdecoration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-calendarviewdecoration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-calendarviewdecoration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CalendarViewDecoration Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // UICanvasFeedbackGenerator:
    // ready checks plain init
    // no counts.
    // Run checks prepare,
    // alignment and path counts
    // and last points.
    // Edges checks non-finite
    // points refused.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-canvasfeedback-app.ipa");
        if !path.is_file() {
            println!("GATE gate-canvasfeedback SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-canvasfeedback", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-canvasfeedback render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CanvasFeedback Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }






    // UICellAccessory: ready
    // checks plain init always
    // displayed, automatic.
    // Run checks setters hold
    // values, tint and width.
    // Edges checks unknown
    // state and invalid width
    // refused.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-cellaccessory-app.ipa");
        if !path.is_file() {
            println!("GATE gate-cellaccessory SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-cellaccessory", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-cellaccessory render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CellAccessory Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }






    // UICollectionLayoutListConfiguration:
    // ready checks plain init
    // plain, separators shown.
    // Run checks appearance
    // init and setters hold
    // values and handles.
    // Edges checks unknown
    // appearance and modes and
    // invalid padding refused.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-listconfiguration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-listconfiguration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-listconfiguration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-listconfiguration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ListConfiguration Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }






    // UICollectionLayoutSectionOrthogonalScrollingProperties:
    // ready checks plain init
    // automatic bounce, rate.
    // Run checks bounce and
    // rate init and setters.
    // Edges checks unknown
    // bounce and rate refused.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-orthogonalscrolling-app.ipa");
        if !path.is_file() {
            println!("GATE gate-orthogonalscrolling SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-orthogonalscrolling", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-orthogonalscrolling render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "OrthogonalScrolling Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }







    // UICollectionViewCellRegistration:
    // ready checks plain init
    // no class, nib, handler.
    // Run checks class and nib
    // Swatch red/green/blue.
    {
        let path = fixture("gate-cellregistration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-cellregistration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-cellregistration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-cellregistration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CellRegistration Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }





    // UICollectionViewCompositionalLayoutConfiguration:
    // ready checks plain init
    // vertical, zero spacing.
    // Run checks setters; Edges
    // Swatch red/green/blue.
    {
        let path = fixture("gate-compositionallayoutconfiguration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-compositionallayoutconfiguration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-compositionallayoutconfiguration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-compositionallayoutconfiguration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CompositionalConfig Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }





    // UICollectionViewDiffableDataSource:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-diffabledatasource-app.ipa");
        if !path.is_file() {
            println!("GATE gate-diffabledatasource SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-diffabledatasource", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-diffabledatasource render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DiffableDS Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // UICollectionViewDiffableDataSourceReference:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-diffabledatasourcereference-app.ipa");
        if !path.is_file() {
            println!("GATE gate-diffabledatasourcereference SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-diffabledatasourcereference", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-diffabledatasourcereference render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DiffableDSRef Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // UICollectionViewDiffableDataSourceReorderingHandlers:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-reorderinghandlers-app.ipa");
        if !path.is_file() {
            println!("GATE gate-reorderinghandlers SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-reorderinghandlers", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-reorderinghandlers render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Reordering Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // UICollectionViewDiffableDataSourceSectionSnapshotHandlers:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-sectionsnapshothandlers-app.ipa");
        if !path.is_file() {
            println!("GATE gate-sectionsnapshothandlers SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-sectionsnapshothandlers", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-sectionsnapshothandlers render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SectionSnap Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // UICollectionViewPlaceholder:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-collectionviewplaceholder-app.ipa");
        if !path.is_file() {
            println!("GATE gate-collectionviewplaceholder SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-collectionviewplaceholder", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-collectionviewplaceholder render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Placeholder Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // UICollectionViewSupplementaryRegistration:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-supplementaryregistration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-supplementaryregistration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-supplementaryregistration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-supplementaryregistration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Supplementary Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // UICollectionViewUpdateItem:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-collectionviewupdateitem-app.ipa");
        if !path.is_file() {
            println!("GATE gate-collectionviewupdateitem SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-collectionviewupdateitem", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-collectionviewupdateitem render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "UpdateItem Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // UICollectionViewDropPlaceholder:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-dropplaceholder-app.ipa");
        if !path.is_file() {
            println!("GATE gate-dropplaceholder SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-dropplaceholder", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-dropplaceholder render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DropPlaceholder Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // UICollectionViewDropProposal:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-dropproposal-app.ipa");
        if !path.is_file() {
            println!("GATE gate-dropproposal SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-dropproposal", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-dropproposal render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DropProposal Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // UICollectionViewFlowLayoutInvalidationContext:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-flowlayoutinvalidation-app.ipa");
        if !path.is_file() {
            println!("GATE gate-flowlayoutinvalidation SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-flowlayoutinvalidation", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-flowlayoutinvalidation render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "FlowInvalidation Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // UICollectionViewFocusUpdateContext:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-focusupdatecontext-app.ipa");
        if !path.is_file() {
            println!("GATE gate-focusupdatecontext SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-focusupdatecontext", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-focusupdatecontext render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "FocusUpdate Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // UICollectionViewListCell:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-listcell-app.ipa");
        if !path.is_file() {
            println!("GATE gate-listcell SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-listcell", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-listcell render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ListCell Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // UICollectionViewTransitionLayout:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-transitionlayout-app.ipa");
        if !path.is_file() {
            println!("GATE gate-transitionlayout SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-transitionlayout", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-transitionlayout render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TransitionLayout Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // UICollisionBehavior:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-collisionbehavior-app.ipa");
        if !path.is_file() {
            println!("GATE gate-collisionbehavior SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-collisionbehavior", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-collisionbehavior render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CollisionBehavior Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // UIColorEffect:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-coloreffect-app.ipa");
        if !path.is_file() {
            println!("GATE gate-coloreffect SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-coloreffect", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-coloreffect render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ColorEffect Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // UIColorPickerViewController:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-colorpicker-app.ipa");
        if !path.is_file() {
            println!("GATE gate-colorpicker SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-colorpicker", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-colorpicker render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ColorPicker Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // UIGravityBehavior:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-gravitybehavior-app.ipa");
        if !path.is_file() {
            println!("GATE gate-gravitybehavior SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-gravitybehavior", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-gravitybehavior render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "GravityBehavior Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // UIPushBehavior:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-pushbehavior-app.ipa");
        if !path.is_file() {
            println!("GATE gate-pushbehavior SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-pushbehavior", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-pushbehavior render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PushBehavior Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }
    // ColorWell:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-colorwell-app.ipa");
        if !path.is_file() {
            println!("GATE gate-colorwell SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-colorwell", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-colorwell render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ColorWell Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // CommandAlternate:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-commandalternate-app.ipa");
        if !path.is_file() {
            println!("GATE gate-commandalternate SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-commandalternate", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-commandalternate render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CommandAlternate Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }








    // ButtonProps:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-contentunavailablebuttonproperties-app.ipa");
        if !path.is_file() {
            println!("GATE gate-contentunavailablebuttonproperties SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-contentunavailablebuttonproperties", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-contentunavailablebuttonproperties render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ButtonProps Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // ContentConfig:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-contentunavailableconfiguration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-contentunavailableconfiguration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-contentunavailableconfiguration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-contentunavailableconfiguration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ContentConfig Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // ConfigState:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-contentunavailableconfigurationstate-app.ipa");
        if !path.is_file() {
            println!("GATE gate-contentunavailableconfigurationstate SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-contentunavailableconfigurationstate", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-contentunavailableconfigurationstate render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ConfigState Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // ImageProps:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-contentunavailableimageproperties-app.ipa");
        if !path.is_file() {
            println!("GATE gate-contentunavailableimageproperties SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-contentunavailableimageproperties", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-contentunavailableimageproperties render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ImageProps Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }





    // TextProps:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-contentunavailabletextproperties-app.ipa");
        if !path.is_file() {
            println!("GATE gate-contentunavailabletextproperties SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-contentunavailabletextproperties", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-contentunavailabletextproperties render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TextProps Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }





    // ContextMenu:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-contextmenuinteraction-app.ipa");
        if !path.is_file() {
            println!("GATE gate-contextmenuinteraction SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-contextmenuinteraction", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-contextmenuinteraction render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ContextMenu Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }





    // MenuSystem:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-contextmenusystem-app.ipa");
        if !path.is_file() {
            println!("GATE gate-contextmenusystem SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-contextmenusystem", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-contextmenusystem render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "MenuSystem Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // SwipeAction:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-contextualaction-app.ipa");
        if !path.is_file() {
            println!("GATE gate-contextualaction SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-contextualaction", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-contextualaction render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SwipeAction Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Conversation:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-conversationcontext-app.ipa");
        if !path.is_file() {
            println!("GATE gate-conversationcontext SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-conversationcontext", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-conversationcontext render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Conversation Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // CornerConfig:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-cornerconfiguration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-cornerconfiguration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-cornerconfiguration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-cornerconfiguration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CornerConfig Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // CornerRadius:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-cornerradius-app.ipa");
        if !path.is_file() {
            println!("GATE gate-cornerradius SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-cornerradius", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-cornerradius render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CornerRadius Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // DocumentProps:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-documentproperties-app.ipa");
        if !path.is_file() {
            println!("GATE gate-documentproperties SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-documentproperties", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-documentproperties render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DocumentProps Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // DocumentVC:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-documentviewcontroller-app.ipa");
        if !path.is_file() {
            println!("GATE gate-documentviewcontroller SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-documentviewcontroller", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-documentviewcontroller render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DocumentVC Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // DragPreview:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-dragpreview-app.ipa");
        if !path.is_file() {
            println!("GATE gate-dragpreview SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-dragpreview", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-dragpreview render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DragPreview Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // DragPreviewParameters:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-dragpreviewparameters-app.ipa");
        if !path.is_file() {
            println!("GATE gate-dragpreviewparameters SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-dragpreviewparameters", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-dragpreviewparameters render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DragPreviewParameters Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // DragPreviewTarget:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-dragpreviewtarget-app.ipa");
        if !path.is_file() {
            println!("GATE gate-dragpreviewtarget SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-dragpreviewtarget", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-dragpreviewtarget render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DragPreviewTarget Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // DynamicAnimator:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-dynamicanimator-app.ipa");
        if !path.is_file() {
            println!("GATE gate-dynamicanimator SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-dynamicanimator", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-dynamicanimator render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DynamicAnimator Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // DynamicItemBehavior:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-dynamicitembehavior-app.ipa");
        if !path.is_file() {
            println!("GATE gate-dynamicitembehavior SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-dynamicitembehavior", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-dynamicitembehavior render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DynamicItemBehavior Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // DynamicItemGroup:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-dynamicitemgroup-app.ipa");
        if !path.is_file() {
            println!("GATE gate-dynamicitemgroup SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-dynamicitemgroup", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-dynamicitemgroup render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DynamicItemGroup Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // EditMenuConfiguration:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-editmenuconfiguration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-editmenuconfiguration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-editmenuconfiguration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-editmenuconfiguration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "EditMenuConfiguration Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // EventAttribution:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-eventattribution-app.ipa");
        if !path.is_file() {
            println!("GATE gate-eventattribution SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-eventattribution", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-eventattribution render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "EventAttribution Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // FieldBehavior:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-fieldbehavior-app.ipa");
        if !path.is_file() {
            println!("GATE gate-fieldbehavior SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-fieldbehavior", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-fieldbehavior render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "FieldBehavior Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // FocusEffect:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-focuseffect-app.ipa");
        if !path.is_file() {
            println!("GATE gate-focuseffect SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-focuseffect", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-focuseffect render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "FocusEffect Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // FocusHaloEffect:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-focushaloeffect-app.ipa");
        if !path.is_file() {
            println!("GATE gate-focushaloeffect SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-focushaloeffect", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-focushaloeffect render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "FocusHaloEffect Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // FocusMovementHint:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-focusmovementhint-app.ipa");
        if !path.is_file() {
            println!("GATE gate-focusmovementhint SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-focusmovementhint", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-focusmovementhint render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "FocusMovementHint Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Hinge:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-hinge-app.ipa");
        if !path.is_file() {
            println!("GATE gate-hinge SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-hinge", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-hinge render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Hinge Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // HoverAutomaticEffect:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-hoverautomaticeffect-app.ipa");
        if !path.is_file() {
            println!("GATE gate-hoverautomaticeffect SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-hoverautomaticeffect", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-hoverautomaticeffect render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "HoverAutomaticEffect Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // HoverHighlightEffect:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-hoverhighlighteffect-app.ipa");
        if !path.is_file() {
            println!("GATE gate-hoverhighlighteffect SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-hoverhighlighteffect", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-hoverhighlighteffect render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "HoverHighlightEffect Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // HoverLiftEffect:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-hoverlifteffect-app.ipa");
        if !path.is_file() {
            println!("GATE gate-hoverlifteffect SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-hoverlifteffect", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-hoverlifteffect render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "HoverLiftEffect Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // HoverStyle:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-hoverstyle-app.ipa");
        if !path.is_file() {
            println!("GATE gate-hoverstyle SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-hoverstyle", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-hoverstyle render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "HoverStyle Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // HoverEffectLayer:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-hovereffectlayer-app.ipa");
        if !path.is_file() {
            println!("GATE gate-hovereffectlayer SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-hovereffectlayer", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-hovereffectlayer render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "HoverEffectLayer Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PencilHoverPose:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-pencilhoverpose-app.ipa");
        if !path.is_file() {
            println!("GATE gate-pencilhoverpose SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-pencilhoverpose", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-pencilhoverpose render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PencilHoverPose Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // FocusGuide:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-focusguide-app.ipa");
        if !path.is_file() {
            println!("GATE gate-focusguide SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-focusguide", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-focusguide render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "FocusGuide Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PointerHoverEffect:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-pointerhovereffect-app.ipa");
        if !path.is_file() {
            println!("GATE gate-pointerhovereffect SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-pointerhovereffect", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-pointerhovereffect render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PointerHoverEffect Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PointerHighlightEffect:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-pointerhighlighteffect-app.ipa");
        if !path.is_file() {
            println!("GATE gate-pointerhighlighteffect SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-pointerhighlighteffect", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-pointerhighlighteffect render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PointerHighlightEffect Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PointerLiftEffect:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-pointerlifteffect-app.ipa");
        if !path.is_file() {
            println!("GATE gate-pointerlifteffect SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-pointerlifteffect", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-pointerlifteffect render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PointerLiftEffect Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PointerShape:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-pointershape-app.ipa");
        if !path.is_file() {
            println!("GATE gate-pointershape SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-pointershape", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-pointershape render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PointerShape Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PointerStyle:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-pointerstyle-app.ipa");
        if !path.is_file() {
            println!("GATE gate-pointerstyle SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-pointerstyle", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-pointerstyle render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PointerStyle Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PopoverBackgroundView:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-popoverbackgroundview-app.ipa");
        if !path.is_file() {
            println!("GATE gate-popoverbackgroundview SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-popoverbackgroundview", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-popoverbackgroundview render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PopoverBackgroundView Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PopoverController:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-popovercontroller-app.ipa");
        if !path.is_file() {
            println!("GATE gate-popovercontroller SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-popovercontroller", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-popovercontroller render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PopoverController Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PressesEvent:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-pressesevent-app.ipa");
        if !path.is_file() {
            println!("GATE gate-pressesevent SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-pressesevent", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-pressesevent render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PressesEvent Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PreviewAction:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-previewaction-app.ipa");
        if !path.is_file() {
            println!("GATE gate-previewaction SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-previewaction", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-previewaction render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PreviewAction Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PreviewActionGroup:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-previewactiongroup-app.ipa");
        if !path.is_file() {
            println!("GATE gate-previewactiongroup SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-previewactiongroup", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-previewactiongroup render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PreviewActionGroup Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PreviewInteraction:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-previewinteraction-app.ipa");
        if !path.is_file() {
            println!("GATE gate-previewinteraction SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-previewinteraction", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-previewinteraction render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PreviewInteraction Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PrintPageRenderer:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-printpagerenderer-app.ipa");
        if !path.is_file() {
            println!("GATE gate-printpagerenderer SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-printpagerenderer", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-printpagerenderer render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PrintPageRenderer Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PrintPaper:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-printpaper-app.ipa");
        if !path.is_file() {
            println!("GATE gate-printpaper SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-printpaper", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-printpaper render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PrintPaper Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PrintServiceExtension:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-printserviceextension-app.ipa");
        if !path.is_file() {
            println!("GATE gate-printserviceextension SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-printserviceextension", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-printserviceextension render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PrintServiceExtension Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Printer:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-printer-app.ipa");
        if !path.is_file() {
            println!("GATE gate-printer SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-printer", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-printer render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Printer Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PrinterDestination:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-printerdestination-app.ipa");
        if !path.is_file() {
            println!("GATE gate-printerdestination SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-printerdestination", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-printerdestination render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PrinterDestination Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // PrinterPickerController:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-printerpickercontroller-app.ipa");
        if !path.is_file() {
            println!("GATE gate-printerpickercontroller SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-printerpickercontroller", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-printerpickercontroller render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PrinterPickerController Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Region:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-region-app.ipa");
        if !path.is_file() {
            println!("GATE gate-region SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-region", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-region render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Region Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // ResolvedShape:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-resolvedshape-app.ipa");
        if !path.is_file() {
            println!("GATE gate-resolvedshape SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-resolvedshape", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-resolvedshape render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ResolvedShape Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SceneAccessory:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-sceneaccessory-app.ipa");
        if !path.is_file() {
            println!("GATE gate-sceneaccessory SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-sceneaccessory", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-sceneaccessory render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SceneAccessory Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // AccessoryRegistration:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-sceneaccessoryregistration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-sceneaccessoryregistration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-sceneaccessoryregistration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-sceneaccessoryregistration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "AccessoryRegistration Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // ActivationOptions:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-sceneactivationrequestoptions-app.ipa");
        if !path.is_file() {
            println!("GATE gate-sceneactivationrequestoptions SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-sceneactivationrequestoptions", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-sceneactivationrequestoptions render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ActivationOptions Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // ClosureConfirmation:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-sceneclosureconfirmation-app.ipa");
        if !path.is_file() {
            println!("GATE gate-sceneclosureconfirmation SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-sceneclosureconfirmation", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-sceneclosureconfirmation render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ClosureConfirmation Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // DestructionCondition:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-scenedestructioncondition-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scenedestructioncondition SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scenedestructioncondition", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-scenedestructioncondition render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DestructionCondition Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // DestructionOptions:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-scenedestructionrequestoptions-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scenedestructionrequestoptions SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scenedestructionrequestoptions", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-scenedestructionrequestoptions render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DestructionOptions Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // OpenExternalURL:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-sceneopenexternalurloptions-app.ipa");
        if !path.is_file() {
            println!("GATE gate-sceneopenexternalurloptions SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-sceneopenexternalurloptions", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-sceneopenexternalurloptions render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "OpenExternalURL Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // OpenURLOptions:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-sceneopenurloptions-app.ipa");
        if !path.is_file() {
            println!("GATE gate-sceneopenurloptions SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-sceneopenurloptions", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-sceneopenurloptions render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "OpenURLOptions Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // SizeRestrictions:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-scenesizerestrictions-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scenesizerestrictions SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scenesizerestrictions", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-scenesizerestrictions render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SizeRestrictions Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // WindowingBehaviors:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-scenewindowingbehaviors-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scenewindowingbehaviors SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scenewindowingbehaviors", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-scenewindowingbehaviors render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "WindowingBehaviors Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // ScreenshotService:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-screenshotservice-app.ipa");
        if !path.is_file() {
            println!("GATE gate-screenshotservice SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-screenshotservice", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-screenshotservice render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ScreenshotService Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // ScribbleInteraction:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-scribbleinteraction-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scribbleinteraction SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scribbleinteraction", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-scribbleinteraction render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ScribbleInteraction Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // ScrollEdgeEffect:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-scrolledgeeffect-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scrolledgeeffect SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scrolledgeeffect", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-scrolledgeeffect render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ScrollEdgeEffect Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // ScrollEdgeElementContainerInteraction:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-scrolledgeelementcontainerinteraction-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scrolledgeelementcontainerinteraction SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scrolledgeelementcontainerinteraction", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-scrolledgeelementcontainerinteraction render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ScrollEdgeElementContainerInteraction Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // SearchContainerViewController:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-searchcontainerviewcontroller-app.ipa");
        if !path.is_file() {
            println!("GATE gate-searchcontainerviewcontroller SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-searchcontainerviewcontroller", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-searchcontainerviewcontroller render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SearchContainerViewController Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // SearchDisplayController:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-searchdisplaycontroller-app.ipa");
        if !path.is_file() {
            println!("GATE gate-searchdisplaycontroller SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-searchdisplaycontroller", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-searchdisplaycontroller render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SearchDisplayController Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // NSXPCListenerEndpoint:
    // ready checks plain init
    // initialized and secure
    // coding. Run checks a second
    // endpoint independent. Edges
    // checks re-init, identity.
    // Invalid coder proven in
    // foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-xpclistenerendpoint-app.ipa");
        if !path.is_file() {
            println!("GATE gate-xpclistenerendpoint SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-xpclistenerendpoint", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-xpclistenerendpoint render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "XPCEndpoint Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // SearchSuggestionItem:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-searchsuggestionitem-app.ipa");
        if !path.is_file() {
            println!("GATE gate-searchsuggestionitem SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-searchsuggestionitem", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-searchsuggestionitem render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SearchSuggestionItem Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // NSXPCListenerEndpoint:
    // ready checks plain init
    // initialized and secure
    // coding. Run checks a second
    // endpoint independent. Edges
    // checks re-init, identity.
    // Invalid coder proven in
    // foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-xpclistenerendpoint-app.ipa");
        if !path.is_file() {
            println!("GATE gate-xpclistenerendpoint SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-xpclistenerendpoint", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-xpclistenerendpoint render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "XPCEndpoint Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // SearchTab:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-searchtab-app.ipa");
        if !path.is_file() {
            println!("GATE gate-searchtab SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-searchtab", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-searchtab render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SearchTab Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // NSXPCListenerEndpoint:
    // ready checks plain init
    // initialized and secure
    // coding. Run checks a second
    // endpoint independent. Edges
    // checks re-init, identity.
    // Invalid coder proven in
    // foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-xpclistenerendpoint-app.ipa");
        if !path.is_file() {
            println!("GATE gate-xpclistenerendpoint SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-xpclistenerendpoint", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-xpclistenerendpoint render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "XPCEndpoint Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSMorphologyPronoun: ready
    // checks plain init nils. Run
    // checks designated init holds
    // pronoun and morphologies.
    // Edges checks copy value
    // equality, nil dependent,
    // re-init clears, hash. Invalid
    // values proven in foundation
    // unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-morphologypronoun-app.ipa");
        if !path.is_file() {
            println!("GATE gate-morphologypronoun SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-morphologypronoun", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("morphologypronoun render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "MorphologyPronoun Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSMorphology: ready checks
    // plain init unspecified, all
    // enum values notSet, fresh
    // userMorphology. Run checks
    // held gender number part of
    // speech and custom pronoun by
    // language. Edges checks copy
    // value equality, re-init
    // clears, hash. Invalid values
    // proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-morphology-app.ipa");
        if !path.is_file() {
            println!("GATE gate-morphology SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-morphology", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("morphology render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Morphology Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSGarbageCollector: ready
    // checks plain init disabled,
    // not collecting, nil zone,
    // shared default collector.
    // Run checks enable, collect
    // counts and disabled pointers
    // record only. Edges checks
    // disable, pointer re-enable,
    // re-init clears, hash differs.
    // Invalid values proven in
    // foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-garbagecollector-app.ipa");
        if !path.is_file() {
            println!("GATE gate-garbagecollector SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-garbagecollector", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("garbagecollector render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "GarbageCollector Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSExtensionContext: ready
    // checks plain init no items,
    // compact widget mode, zero
    // hosted sizes, no intent. Run
    // checks held input items,
    // completion, cancel, open and
    // widget mode. Edges checks
    // notification and media calls
    // record only, re-init clears,
    // hash differs. Invalid values
    // proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-extensioncontext-app.ipa");
        if !path.is_file() {
            println!("GATE gate-extensioncontext SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-extensioncontext", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("extensioncontext render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ExtensionContext Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSCalendarDate: ready checks
    // known UTC wall time
    // components, description,
    // held format and zone. Run
    // checks formatting, parsing
    // round trip, adding and the
    // component difference through
    // guest out pointers. Edges
    // checks failing parse nil with
    // old values staying, month-end
    // clamp, re-init clears held
    // format. Invalid values proven
    // in foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-calendardate-app.ipa");
        if !path.is_file() {
            println!("GATE gate-calendardate SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-calendardate", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("calendardate render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CalendarDate Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSAppleScript: ready checks
    // plain init no source, not
    // compiled, no error. Run checks
    // source and rich text held,
    // compile NO, execute nil. Edges
    // checks missing-file init nil
    // with source staying, re-init
    // clears, hash differs. Invalid
    // values proven in foundation
    // unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-applescript-app.ipa");
        if !path.is_file() {
            println!("GATE gate-applescript SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-applescript", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("applescript render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "AppleScript Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSAppleEventManager: ready
    // checks shared singleton, no
    // current or reply event. Run
    // checks handler register/remove,
    // dispatchRaw NO, suspend/resume
    // IDs. Edges checks re-init
    // clears, hash differs. Invalid
    // values proven in foundation
    // unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-appleeventmanager-app.ipa");
        if !path.is_file() {
            println!("GATE gate-appleeventmanager SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-appleeventmanager", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("appleeventmanager render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "AppleEventManager Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSAppleEventDescriptor: ready
    // checks plain init null descriptor.
    // Run checks string int list record
    // event values held, send nil.
    // Edges checks typed bytes date file
    // URL coercion, re-init clears,
    // hash differs. Invalid values
    // proven in foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-appleeventdescriptor-app.ipa");
        if !path.is_file() {
            println!("GATE gate-appleeventdescriptor SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-appleeventdescriptor", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("appleeventdescriptor render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "AppleEventDescriptor Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSRandomSpecifier: ready checks
    // plain init no key. Run checks
    // container init holds the key,
    // parent child linked, evaluation
    // nil with error text. Edges checks
    // second key, specifier-test use,
    // re-init clears, hash differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-randomspecifier-app.ipa");
        if !path.is_file() {
            println!("GATE gate-randomspecifier SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-randomspecifier", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("randomspecifier render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "RandomSpecifier Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSMiddleSpecifier: ready checks
    // plain init no key. Run checks
    // container init holds the key,
    // parent child linked, evaluation
    // nil with error text. Edges checks
    // second key, specifier-test use,
    // re-init clears, hash differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-middlespecifier-app.ipa");
        if !path.is_file() {
            println!("GATE gate-middlespecifier SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-middlespecifier", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("middlespecifier render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "MiddleSpecifier Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSWhoseSpecifier: ready checks
    // plain init no whose test. Run
    // checks whose init holds the
    // test and zero subelement values,
    // parent child linked, evaluation
    // nil with error text. Edges checks
    // second whose test, specifier-test
    // use, re-init clears, hash differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-whosespecifier-app.ipa");
        if !path.is_file() {
            println!("GATE gate-whosespecifier SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-whosespecifier", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("whosespecifier render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "WhoseSpecifier Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSRelativeSpecifier: ready checks
    // plain init no base specifier. Run
    // checks relative init holds the
    // relative position and base,
    // parent child linked, evaluation
    // nil with error text. Edges checks
    // second relative position, specifier-test
    // use, re-init clears, hash differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-relativespecifier-app.ipa");
        if !path.is_file() {
            println!("GATE gate-relativespecifier SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-relativespecifier", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("relativespecifier render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "RelativeSpecifier Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSUniqueIDSpecifier: ready checks
    // plain init no unique ID. Run
    // checks unique ID init holds the
    // unique ID,
    // parent child linked, evaluation
    // nil with error text. Edges checks
    // second unique ID, specifier-test
    // use, re-init clears, hash differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-uniqueidspecifier-app.ipa");
        if !path.is_file() {
            println!("GATE gate-uniqueidspecifier SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-uniqueidspecifier", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("uniqueidspecifier render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "UniqueIDSpecifier Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSRangeSpecifier: ready checks
    // plain init no start or end. Run
    // checks range init holds start
    // and end specifiers,
    // parent child linked, evaluation
    // nil with error text. Edges checks
    // swapped range, specifier-test
    // use, re-init clears, hash differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-rangespecifier-app.ipa");
        if !path.is_file() {
            println!("GATE gate-rangespecifier SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-rangespecifier", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("rangespecifier render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "RangeSpecifier Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSPropertySpecifier: ready checks
    // plain init no property. Run
    // checks container init holds
    // property key,
    // parent child linked, evaluation
    // nil with error text. Edges checks
    // new property, specifier-test
    // use, re-init clears, hash differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-propertyspecifier-app.ipa");
        if !path.is_file() {
            println!("GATE gate-propertyspecifier SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-propertyspecifier", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("propertyspecifier render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PropertySpecifier Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSNameSpecifier: ready checks
    // plain init no name or key. Run
    // checks name init holds values,
    // parent child linked, evaluation
    // nil with error text. Edges checks
    // renamed value, specifier-test
    // use, re-init clears, hash differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-namespecifier-app.ipa");
        if !path.is_file() {
            println!("GATE gate-namespecifier SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-namespecifier", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("namespecifier render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "NameSpecifier Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSIndexSpecifier: ready checks
    // plain init no index or key. Run
    // checks index init holds values,
    // parent child linked, evaluation
    // nil with error text. Edges checks
    // negative index, specifier-test
    // use, re-init clears, hash differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-indexspecifier-app.ipa");
        if !path.is_file() {
            println!("GATE gate-indexspecifier SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-indexspecifier", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("indexspecifier render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "IndexSpecifier Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // NSSpecifierTest: ready checks
    // plain init nothing held. Run
    // checks held specifier/equalTo/test
    // object, isTrue false counted.
    // Edges checks contains form, not-of
    // logical subtest true, re-init
    // clears, hash differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-specifiertest-app.ipa");
        if !path.is_file() {
            println!("GATE gate-specifiertest SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-specifiertest", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("specifiertest render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SpecifierTest Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSLogicalTest: ready checks plain
    // init no operator or subtests. Run
    // checks plain false, not of false
    // base true evaluated and counted.
    // Edges checks and/or arrays, empty
    // and/or, single forms, re-init
    // clears, hash differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-logicaltest-app.ipa");
        if !path.is_file() {
            println!("GATE gate-logicaltest SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-logicaltest", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("logicaltest render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "LogicalTest Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSScriptWhoseTest: ready checks
    // plain init no evaluations. Run
    // checks isTrue false with
    // evaluations counted, object being
    // tested read. Edges checks re-init
    // clears, hash differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-scriptwhosetest-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scriptwhosetest SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scriptwhosetest", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("scriptwhosetest render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ScriptWhoseTest Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSScriptSuiteRegistry: ready
    // checks plain init no suites,
    // shared singleton. Run checks suite
    // dictionary parsed real, codes,
    // bundle, cached descriptions.
    // Edges checks register folds into
    // suite, setShared:, re-init clears,
    // hash differs. Invalid values
    // proven in foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-scriptsuitereregistry-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scriptsuitereregistry SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scriptsuitereregistry", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("scriptsuitereregistry render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ScriptSuiteRegistry Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSScriptObjectSpecifier: ready
    // checks plain init nothing held.
    // Run checks container class
    // description, container, key and
    // child link held real, execution
    // context read, evaluation nil with
    // error text. Edges checks
    // descriptor held, re-init clears
    // and unlinks, hash differs.
    // Invalid values proven in
    // foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-scriptobjectspecifier-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scriptobjectspecifier SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scriptobjectspecifier", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("scriptobjectspecifier render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ScriptObjectSpecifier Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSScriptCommandDescription: ready
    // checks plain init nothing held,
    // empty queries. Run checks suite
    // dictionary held and read real,
    // createCommandInstance holding this
    // description. Edges checks re-init
    // clears, hash differs. Invalid values proven in
    // foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-scriptcommanddescription-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scriptcommanddescription SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scriptcommanddescription", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("scriptcommanddescription render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ScriptCommandDescription Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSScriptCommandDescription: ready
    // checks plain init nothing held,
    // empty queries. Run checks suite
    // dictionary held and read real,
    // createCommandInstance holding this
    // description. Edges checks re-init
    // clears, hash differs. Invalid values proven in
    // foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-scriptexecutioncontext-app.ipa");
        if !path.is_file() {
            println!("GATE gate-scriptexecutioncontext SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-scriptexecutioncontext", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("scriptexecutioncontext render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ScriptExecutionContext Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSAttributedStringMarkdownParsingOptions:
    // ready checks plain init Apple defaults
    // flags off policy 0 syntax 0 no language
    // code. Run checks setters hold flags
    // policy syntax and language code,
    // identity equality. Edges checks nil
    // language code clears, re-init restores
    // defaults, hash differs.
    // Invalid values proven in foundation
    // unit test. Swatch red/green/blue.
    {
        let path = fixture("gate-markdownparsingoptions-app.ipa");
        if !path.is_file() {
            println!("GATE gate-markdownparsingoptions SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-markdownparsingoptions", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("markdownparsingoptions render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "MarkdownParsingOptions Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSDistantObjectRequest: ready checks
    // plain init no connection no
    // conversation no invocation, not
    // replied, no exception. Run checks
    // replyWithException: holds an object
    // exception and marks replied,
    // identity equality. Edges checks
    // reply with nil clears exception,
    // re-init clears replied, hash
    // differs.
    // Invalid values proven in foundation
    // unit test. Swatch red/green/blue.
    {
        let path = fixture("gate-distantobjectrequest-app.ipa");
        if !path.is_file() {
            println!("GATE gate-distantobjectrequest SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-distantobjectrequest", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("distantobjectrequest render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DistantObjectRequest Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }





    // NSProtocolChecker: ready checks
    // plain init no target no protocol,
    // description target none protocol
    // none. Run checks target init holds
    // the target and protocol answered
    // back, identity equality. Edges
    // checks factory holds its swapped
    // values, re-init clears both, hash
    // differs.
    // Invalid values proven in foundation
    // unit test. Swatch red/green/blue.
    {
        let path = fixture("gate-protocolchecker-app.ipa");
        if !path.is_file() {
            println!("GATE gate-protocolchecker SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-protocolchecker", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("protocolchecker render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ProtocolChecker Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }





    // NSConnection: ready checks plain
    // init no ports no root object no
    // delegate, default request mode,
    // zero timeouts, valid, description
    // receivePort none valid true. Run
    // checks port init holds the ports,
    // root object delegate timeouts and
    // request modes without duplicates,
    // identity equality. Edges checks
    // factory holds its ports, mode
    // removal, root object clearing,
    // invalidate and re-init, hash
    // differs.
    // Invalid values proven in foundation
    // unit test. Swatch red/green/blue.
    {
        let path = fixture("gate-connection-app.ipa");
        if !path.is_file() {
            println!("GATE gate-connection SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-connection", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("connection render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Connection Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }






    // NSDistantObject: ready checks plain
    // init no target no protocol connection
    // nil, description target none local
    // false. Run checks target init holds
    // the object, setProtocolForProxy holds
    // and clears, identity equality. Edges
    // checks local init and factories hold
    // real values, initWithCoder clears
    // target, hash differs.
    // Invalid values proven in foundation
    // unit test. Swatch red/green/blue.
    {
        let path = fixture("gate-distantobject-app.ipa");
        if !path.is_file() {
            println!("GATE gate-distantobject SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-distantobject", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("distantobject render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DistantObject Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }






    // NSPortCoder: ready checks plain init
    // no ports no components connection nil
    // isBycopy isByref false decode nil,
    // description receivePort none. Run
    // checks init holds ports and components
    // copy, encodePortObject order and
    // decodePortObject FIFO nil when none,
    // identity equality. Edges checks
    // factory holds values, dispatch clears
    // components and encoded ports, hash
    // differs.
    // Invalid values proven in foundation
    // unit test. Swatch red/green/blue.
    {
        let path = fixture("gate-portcoder-app.ipa");
        if !path.is_file() {
            println!("GATE gate-portcoder SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-portcoder", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("portcoder render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "PortCoder Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSDistributedLock: ready checks plain
    // init no path no lock lockDate nil,
    // description path none locked false.
    // Run checks path init unlocked, tryLock
    // holds with NSDate lockDate, second
    // tryLock false, same-path contender
    // false with held date, different path
    // free, identity equality. Edges checks
    // unlock releases and contender wins,
    // breakLock breaks every hold at path,
    // first lock wins again, hash differs.
    // Invalid values proven in foundation
    // unit test. Swatch red/green/blue.
    {
        let path = fixture("gate-distributedlock-app.ipa");
        if !path.is_file() {
            println!("GATE gate-distributedlock SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-distributedlock", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("distributedlock render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "DistributedLock Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // NSSocketPort: ready checks plain init
    // valid TCP-shaped defaults family 2
    // type 1 protocol 0 socket -1 address
    // nil. Run checks initWithTCPPort
    // sockaddr_in bytes, remote TCP port
    // bytes, family/type/protocol/address
    // copied, factory fresh, identity
    // equality. Edges checks nil address
    // none, socket descriptor 42 held as a
    // value only, invalidate idempotent with
    // values staying, hash differs. Invalid
    // values proven in foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-socketport-app.ipa");
        if !path.is_file() {
            println!("GATE gate-socketport SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-socketport", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("socketport render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SocketPort Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // NSSocketPortNameServer: ready checks
    // sharedInstance is one shared empty
    // registry, not the system default, with
    // default port number 0. Run checks set
    // default, register with name-server port
    // number, lookup variants, names list,
    // bootstrap and message registries apart,
    // duplicate refused with old port
    // staying, identity equality. Edges
    // checks remote host nil, nil host the
    // registered port, remove real and absent
    // false, fresh server not equal, hash
    // differs. Invalid values proven in
    // foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-socketportnameserver-app.ipa");
        if !path.is_file() {
            println!("GATE gate-socketportnameserver SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-socketportnameserver", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("socketportnameserver render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SocketPortNameServer Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSMessagePortNameServer: ready checks
    // sharedInstance is one shared empty
    // registry and the system default. Run
    // checks register, lookup, names list,
    // bootstrap registry apart, duplicate
    // refused with old port staying,
    // identity equality. Edges
    // checks remote host nil, nil host the
    // registered port, remove real and absent
    // false, fresh server not equal, hash
    // differs. Invalid values proven in
    // foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-messageportnameserver-app.ipa");
        if !path.is_file() {
            println!("GATE gate-messageportnameserver SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-messageportnameserver", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("messageportnameserver render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "MessagePortNameServer Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSMachBootstrapServer: ready checks
    // sharedInstance is one shared empty
    // registry. Run checks register, lookup,
    // names list, duplicate refused with old
    // port staying, identity equality. Edges
    // checks remote host nil, nil host the
    // registered port, remove real and absent
    // false, fresh server not equal, hash
    // differs. Invalid values proven in
    // foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-machbootstrap-app.ipa");
        if !path.is_file() {
            println!("GATE gate-machbootstrap SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-machbootstrap", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("machbootstrap render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "MachBootstrap Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSMessagePort: ready checks plain
    // init valid, no delegate, no modes,
    // zero reserved space. Run checks
    // delegate held and cleared, scheduled
    // modes dedup and remove, identity
    // equality. Edges checks factory fresh
    // valid port, no transport send,
    // invalidate idempotent, second port
    // not equal, hash differs. Invalid
    // values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-messageport-app.ipa");
        if !path.is_file() {
            println!("GATE gate-messageport SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-messageport", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("messageport render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "MessagePort Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSMachPort: ready checks plain init
    // valid, no mach name, no delegate,
    // zero reserved space. Run checks
    // initWithMachPort and factory with
    // options hold real names, identity
    // equality. Edges checks null name
    // invalid, invalidate idempotent
    // keeping name, no transport send,
    // second port not equal, hash differs.
    // Invalid values proven in foundation
    // unit test. Swatch red/green/blue.
    {
        let path = fixture("gate-machport-app.ipa");
        if !path.is_file() {
            println!("GATE gate-machport SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-machport", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("machport render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "MachPort Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSFileVersion: ready checks plain init
    // holds no item, unresolved, not
    // discardable, no persistent id, no
    // conflict. Run checks current version
    // holds real URL resolved, localized
    // name, resolved/discardable held,
    // identity equality. Edges checks no
    // version store (other/conflict empty,
    // persistent lookup nil), remove marks
    // removed idempotently, second version
    // not equal with different hash.
    // Invalid values proven in foundation
    // unit test. Swatch red/green/blue.
    {
        let path = fixture("gate-fileversion-app.ipa");
        if !path.is_file() {
            println!("GATE gate-fileversion SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-fileversion", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("fileversion render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "FileVersion Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSBundleResourceRequest: ready checks
    // plain init holds no tags, priority 0.5,
    // not accessing, main bundle fallback.
    // Run checks tags deduplicated, priority
    // held, begin/end accessing, progress
    // held, identity equality. Edges checks
    // bundle init holds real bundle,
    // conditionally-begin accessing, second
    // request not equal with different hash.
    // Invalid values proven in foundation
    // unit test. Swatch red/green/blue.
    {
        let path = fixture("gate-bundleresourcerequest-app.ipa");
        if !path.is_file() {
            println!("GATE gate-bundleresourcerequest SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-bundleresourcerequest", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("bundleresourcerequest render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "BundleResourceRequest Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSPort: ready checks plain init holds a
    // valid port with no delegate and no
    // scheduled modes, reserved space zero.
    // Run checks delegate held and cleared,
    // schedule deduplicated, remove clearing
    // the mode, identity equality. Edges
    // checks factory port valid, send with no
    // transport answers false, invalidate
    // idempotent, second port not equal with
    // different hash. Invalid values proven
    // in foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-port-app.ipa");
        if !path.is_file() {
            println!("GATE gate-port SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-port", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("port render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Port Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLDownload: ready checks plain init
    // holds no request, resume data or
    // destination, deletes file upon failure.
    // Run checks no decoded resume, request
    // init holds request, destination and
    // allow-overwrite, deletes flag cleared,
    // identity equality. Edges checks resume
    // init holds data and path with no
    // request, cancel, second download not
    // equal with different hash. Invalid
    // values proven
    // in foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-urldownload-app.ipa");
        if !path.is_file() {
            println!("GATE gate-urldownload SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-urldownload", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("urldownload render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "URLDownload Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLConnection: ready checks plain init
    // holds no original or current request,
    // description request none not started.
    // Run checks request init holds request as
    // original and current, canHandleRequest
    // by scheme, startImmediately false not
    // started then start, schedule and
    // unschedule mode, delegate queue set and
    // cleared, synchronous send no data,
    // identity equality. Edges checks factory
    // starts, async send accepted, cancel,
    // second connection not equal with
    // different hash. Invalid values proven
    // in foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-urlconnection-app.ipa");
        if !path.is_file() {
            println!("GATE gate-urlconnection SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-urlconnection", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("urlconnection render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "URLConnection Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLProtocol: ready checks plain init
    // holds no request, cached response,
    // client or task, description request
    // none. Run checks request init holds
    // request, cached response and client,
    // base class claims nothing, canonical is
    // the request, cache equivalence by URL,
    // properties set, read and removed,
    // register and unregister, identity
    // equality. Edges checks task init holds
    // task with nil cached response and
    // client, canInitWithTask false, start and
    // stop loading, second protocol not equal
    // with different hash. Invalid
    // values proven in foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-urlprotocol-app.ipa");
        if !path.is_file() {
            println!("GATE gate-urlprotocol SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-urlprotocol", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("urlprotocol render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "URLProtocol Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLSession: ready checks plain init
    // default configuration same object each
    // call, no description, delegate or queue,
    // shared session one object. Run checks
    // description setter, session with a
    // configuration holds it, data, download
    // and stream factories record tasks with
    // requests, identity equality and
    // description task count. Edges checks nil
    // description clears, nil configuration
    // holds default, resume-data and websocket
    // factories, second session not equal with
    // different hash. Invalid
    // values proven in foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-urlsession-app.ipa");
        if !path.is_file() {
            println!("GATE gate-urlsession SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-urlsession", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("urlsession render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "URLSession Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLSessionTask: ready checks plain init
    // suspended, identifier 0, no request,
    // response or error, zero counts, unknown
    // expected counts, priority 0.5, no
    // description, begin date or delegate,
    // progress present. Run checks setters hold
    // description, priority and begin date,
    // progress identity, resume and suspend move
    // state, identity equality and description.
    // Edges checks nil clears, priority bounds,
    // second task not equal with different hash,
    // cancel completes with an error. Invalid
    // values proven in foundation unit test.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-sessiontask-app.ipa");
        if !path.is_file() {
            println!("GATE gate-sessiontask SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-sessiontask", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("sessiontask render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SessionTask Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLSessionConfiguration: ready checks
    // default identifier nil, cellular on,
    // timeouts 60 and 604800, connection limit
    // 6, empty headers, storages present,
    // policies and types 0, TLS 771 and 772.
    // Run checks setters hold flags, timeouts,
    // limit, headers, policies, types, TLS,
    // shared container, proxy and protocol
    // classes, copy equality, hash and
    // description. Edges checks background
    // identifier, ephemeral storages, nil
    // clears and plain init equal to default.
    // Invalid values proven in foundation unit
    // test. Swatch red/green/blue.
    {
        let path = fixture("gate-sessionconfiguration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-sessionconfiguration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-sessionconfiguration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("sessionconfiguration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SessionConfiguration Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLSessionTaskTransactionMetrics: ready
    // checks plain init no request or response,
    // no protocol name, no phase dates, fetch
    // type 0. Run checks all flags false, zero
    // byte counts, copy equality, hash and
    // description. Edges checks second plain
    // init equal, same hash, copy distinct and
    // equal. Recorded values proven in
    // foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-transactionmetrics-app.ipa");
        if !path.is_file() {
            println!("GATE gate-transactionmetrics SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-transactionmetrics", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("transactionmetrics render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TransactionMetrics Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLSessionTaskMetrics: ready checks
    // plain init zero redirects, zero interval,
    // no transactions. Run checks copy equality,
    // hash and description. Edges checks fresh
    // interval and transaction array each call,
    // second plain init equal. Recorded values
    // proven in foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-taskmetrics-app.ipa");
        if !path.is_file() {
            println!("GATE gate-taskmetrics SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-taskmetrics", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("taskmetrics render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TaskMetrics Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLSessionWebSocketMessage: ready checks
    // data kind 0, data held, string nil. Run
    // checks string kind 1, string held, data nil,
    // copy equality, hash and description. Edges
    // checks same-bytes equality, empty payloads
    // held, plain init no payload. Invalid input
    // proven in foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-websocketmessage-app.ipa");
        if !path.is_file() {
            println!("GATE gate-websocketmessage SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-websocketmessage", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("websocketmessage render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "WebSocketMessage Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLCache: ready checks capacities held,
    // empty lookup, zero usage and shared
    // singleton. Run checks store/lookup by
    // request, usage, capacity setters, copy
    // equality, hash and description. Edges checks
    // remove and remove-all empty it, plain init
    // defaults, nil disk path. Invalid input proven in
    // foundation unit test. Swatch red/green/blue.
    {
        let path = fixture("gate-urlcache-app.ipa");
        if !path.is_file() {
            println!("GATE gate-urlcache SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-urlcache", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("urlcache render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "URLCache Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLCredentialStorage: ready checks plain
    // init empty, no default, empty allCredentials
    // and shared singleton. Run checks set
    // credential/default held by user key, copy
    // equality, hash and description. Edges checks
    // nil default clears, remove drops, emptied
    // equals plain. Invalid input proven in
    // foundation unit test. Swatch red/green/blue.
    {
        let path = fixture("gate-credentialstorage-app.ipa");
        if !path.is_file() {
            println!("GATE gate-credentialstorage SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-credentialstorage", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("credentialstorage render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CredentialStorage Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLAuthenticationChallenge: ready checks
    // held protectionSpace, proposedCredential,
    // previousFailureCount 2, failureResponse,
    // error and fresh sender. Run checks copy
    // equality, hash and description. Edges checks
    // nil credential/response/error held as none
    // and plain init nils/zero. Invalid input
    // proven in foundation unit test. Swatch
    // red/green/blue.
    {
        let path = fixture("gate-authchallenge-app.ipa");
        if !path.is_file() {
            println!("GATE gate-authchallenge SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-authchallenge", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("authchallenge render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "AuthChallenge Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLProtectionSpace: ready checks held host,
    // port, protocol, realm, authenticationMethod,
    // isProxy NO, proxyType nil, secure https,
    // serverTrust nil, distinguishedNames fresh empty.
    // Run checks copy equality, hash, description and
    // proxy form (protocol nil, proxyType held, nil
    // realm). Edges checks http not secure and plain
    // init defaults. Invalid input proven in
    // foundation unit test. Swatch red/green/blue.
    {
        let path = fixture("gate-protectionspace-app.ipa");
        if !path.is_file() {
            println!("GATE gate-protectionspace SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-protectionspace", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("protectionspace render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ProtectionSpace Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLCredential: ready checks held user,
    // password, hasPassword, persistence ForSession,
    // identity nil and empty certificates. Run checks
    // copy equality, hash, description without the
    // password, and factory nil password holding no
    // password. Edges checks empty password is a
    // password, identity form certificates in a fresh
    // array, and plain init / trust form defaults.
    // Invalid input is proven in the foundation unit
    // test; it raises on the host here. Swatch at
    // 20,180,350,120 is red ready, green run, blue
    // edges.
    {
        let path = fixture("gate-credential-app.ipa");
        if !path.is_file() {
            println!("GATE gate-credential SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-credential", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("credential render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Credential Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // NSHTTPURLResponse: ready checks held statusCode,
    // MIMEType, textEncodingName and
    // expectedContentLength derived from Content-Type
    // and Content-Length, suggestedFilename and
    // case-insensitive header lookup with nil absent.
    // Run checks fresh allHeaderFields,
    // localizedStringForStatusCode known and unknown,
    // copy equality and description. Edges checks bad
    // Content-Length unknown, nil MIME/encoding and
    // nil headerFields empty. Invalid input is proven
    // in the foundation unit test; it raises on the
    // host here. Swatch at 20,180,350,120 is red
    // ready, green run, blue edges.
    {
        let path = fixture("gate-httpresponse-app.ipa");
        if !path.is_file() {
            println!("GATE gate-httpresponse SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-httpresponse", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("httpresponse render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "HTTPResponse Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSURLResponse: ready checks held URL, MIMEType,
    // expectedContentLength, textEncodingName and the
    // percent-decoded suggestedFilename with MIME
    // extension appended. Run checks twin equality,
    // hash, copy, description and nil MIME/encoding
    // with unknown length. Edges checks plain init
    // nils, root URL Unknown and extensionless
    // download.html. Invalid input is proven in the
    // foundation unit test; it raises on the host
    // here. Swatch
    // at 20,180,350,120 is red ready, green run, blue
    // edges.
    {
        let path = fixture("gate-urlresponse-app.ipa");
        if !path.is_file() {
            println!("GATE gate-urlresponse SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-urlresponse", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("urlresponse render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "URLResponse Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSAssertionHandler: ready checks currentHandler
    // stable and held in the thread dictionary. Run
    // checks a custom handler installed under the key
    // returned as-is, then a fresh stable handler after
    // removal. Edges checks plain init identity.
    // handleFailure is proven in the foundation unit
    // test; an uncaught failure ends the guest call
    // here. Single guest process only. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-assertion-app.ipa");
        if !path.is_file() {
            println!("GATE gate-assertion SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-assertion", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("assertion render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Assertion Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    // NSDecimalNumberHandler: ready checks default
    // plain/NSDecimalNoScale and bankers values. Run
    // checks real NSDecimalNumber rounding through
    // bankers and negative-scale handlers. Edges
    // checks copy, plain-init equality and raise-flag
    // off answering the left operand.
    // Single guest process only. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-decimalhandler-app.ipa");
        if !path.is_file() {
            println!("GATE gate-decimalhandler SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-decimalhandler", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("decimalhandler render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Handler Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // NSAttributedStringMarkdownSourcePosition: ready
    // checks held line/column values. Run checks
    // rangeInString: spans across and within lines.
    // Edges checks copy, equality and NSNotFound
    // outside the string. No markdown parser service
    // here, none faked.
    // Single guest process only. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-mdposition-app.ipa");
        if !path.is_file() {
            println!("GATE gate-mdposition SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-mdposition", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("mdposition render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Position Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }




    // NSExtensionItem: ready checks empty item and
    // supportsSecureCoding. Run checks attributed
    // title/content, attachments and userInfo held
    // values. Edges checks copy, equality and nil
    // clearing. No extension host or share-sheet
    // service here, none faked.
    // Single guest process only. Swatch at
    // 20,180,350,120 is red ready, green run, blue edges.
    {
        let path = fixture("gate-extensionitem-app.ipa");
        if !path.is_file() {
            println!("GATE gate-extensionitem SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-extensionitem", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("extensionitem render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Item Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // built with offset-0 synthesized accessors (isa


    // All rows are hard now. audit was soft for a fixture
    // All rows are hard now. audit was soft for a fixture
    // built with offset-0 synthesized accessors (isa
    // overwritten at dispatch 38); rebuilt with offset-8
    // accessors it passes end to end (main CI run
    // 49879313061: audit PASS, main_return=Some(0)) and is
    // promoted. guest-sockets was soft for a UDP loopback
    // bind EPERM under svc seccomp translation; it passes
    // end to end now (main 42, "SOCKETS all ok").
    for (app, ipa_name, hard) in [
        ("audit", "audit-app.ipa", true),
        ("test-app", "test-app.ipa", true),
        ("framework", "framework-app.ipa", true),
        ("guest-containers", "guest-containers-app.ipa", true),
        ("guest-controls", "guest-controls-app.ipa", true),
        ("guest-dotdot", "guest-dotdot-app.ipa", true),
        ("guest-foundation", "guest-foundation-app.ipa", true),
        ("guest-gestures", "guest-gestures-app.ipa", true),
        ("guest-layers", "guest-layers-app.ipa", true),
        ("guest-metal", "guest-metal-app.ipa", true),
        ("guest-nib", "guest-nib-app.ipa", true),
        ("guest-pipe2", "guest-pipe2-app.ipa", true),
        ("guest-player", "guest-player-app.ipa", true),
        ("guest-sockets", "guest-sockets-app.ipa", true),
        ("guest-storyboard", "guest-storyboard-app.ipa", true),
        ("guest-stub", "guest-stub-app.ipa", true),
        ("guest-uikit", "guest-uikit-app.ipa", true),
        ("guest-webview", "guest-webview-app.ipa", true),
    ] {
        gate_wide_app(&mut rows, app, ipa_name, &system, hard);
    }

    // Swift + Combine fixtures on guest components.
    match merged_root() {
        Some(root) => {
            gate_report_app(
                &mut rows,
                "SwiftFixture",
                "SwiftFixture.ipa",
                &root,
                "RESULT 42 2026-12-06 56",
            );
            gate_report_app(
                &mut rows,
                "CombineFixture",
                "CombineFixture.ipa",
                &root,
                "COMBINE squares=4,9 current=10,20 just=5 fail=1 empty=1 compact=1,3 count=7 will=3",
            );
        }
        None => println!("GATE SwiftFixture/CombineFixture SKIP (guest components image absent)"),
    }


    // SearchTextField:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-searchtextfield-app.ipa");
        if !path.is_file() {
            println!("GATE gate-searchtextfield SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-searchtextfield", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-searchtextfield render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SearchTextField Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // SearchToken:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-searchtoken-app.ipa");
        if !path.is_file() {
            println!("GATE gate-searchtoken SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-searchtoken", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-searchtoken render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SearchToken Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // ShadowProperties:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-shadowproperties-app.ipa");
        if !path.is_file() {
            println!("GATE gate-shadowproperties SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-shadowproperties", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-shadowproperties render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ShadowProperties Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Shape:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-shape-app.ipa");
        if !path.is_file() {
            println!("GATE gate-shape SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-shape", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-shape render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "Shape Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // ShapeResolutionContext:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-shaperesolutioncontext-app.ipa");
        if !path.is_file() {
            println!("GATE gate-shaperesolutioncontext SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-shaperesolutioncontext", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-shaperesolutioncontext render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "ShapeResolutionContext Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SliderTick:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-slidertick-app.ipa");
        if !path.is_file() {
            println!("GATE gate-slidertick SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-slidertick", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-slidertick render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SliderTick Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SliderTrackConfiguration:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-slidertrackconfiguration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-slidertrackconfiguration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-slidertrackconfiguration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-slidertrackconfiguration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SliderTrackConfiguration Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SmartReplySuggestion:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-smartreplysuggestion-app.ipa");
        if !path.is_file() {
            println!("GATE gate-smartreplysuggestion SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-smartreplysuggestion", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-smartreplysuggestion render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SmartReplySuggestion Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SnapBehavior:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-snapbehavior-app.ipa");
        if !path.is_file() {
            println!("GATE gate-snapbehavior SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-snapbehavior", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-snapbehavior render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SnapBehavior Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SliderTrackConfiguration:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-slidertrackconfiguration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-slidertrackconfiguration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-slidertrackconfiguration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-slidertrackconfiguration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SliderTrackConfiguration Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SmartReplySuggestion:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-smartreplysuggestion-app.ipa");
        if !path.is_file() {
            println!("GATE gate-smartreplysuggestion SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-smartreplysuggestion", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-smartreplysuggestion render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SmartReplySuggestion Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SplitArrangement:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-splitarrangement-app.ipa");
        if !path.is_file() {
            println!("GATE gate-splitarrangement SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-splitarrangement", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-splitarrangement render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SplitArrangement Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SliderTrackConfiguration:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-slidertrackconfiguration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-slidertrackconfiguration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-slidertrackconfiguration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-slidertrackconfiguration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SliderTrackConfiguration Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SmartReplySuggestion:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-smartreplysuggestion-app.ipa");
        if !path.is_file() {
            println!("GATE gate-smartreplysuggestion SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-smartreplysuggestion", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-smartreplysuggestion render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SmartReplySuggestion Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // SplitArrangementDimension:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-splitarrangementdimension-app.ipa");
        if !path.is_file() {
            println!("GATE gate-splitarrangementdimension SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-splitarrangementdimension", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-splitarrangementdimension render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SplitArrangementDimension Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SplitArrangementDimensionRange:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-splitarrangementdimensionrange-app.ipa");
        if !path.is_file() {
            println!("GATE gate-splitarrangementdimensionrange SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-splitarrangementdimensionrange", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-splitarrangementdimensionrange render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SplitArrangementDimensionRange Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // SplitArrangementViewProperties:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-splitarrangementviewproperties-app.ipa");
        if !path.is_file() {
            println!("GATE gate-splitarrangementviewproperties SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-splitarrangementviewproperties", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-splitarrangementviewproperties render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SplitArrangementViewProperties Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SpringLoadedInteraction:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-springloadedinteraction-app.ipa");
        if !path.is_file() {
            println!("GATE gate-springloadedinteraction SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-springloadedinteraction", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-springloadedinteraction render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SpringLoadedInteraction Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // StandardTextCursorView:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-standardtextcursorview-app.ipa");
        if !path.is_file() {
            println!("GATE gate-standardtextcursorview SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-standardtextcursorview", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-standardtextcursorview render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "StandardTextCursorView Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // StatusBarManager:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-statusbarmanager-app.ipa");
        if !path.is_file() {
            println!("GATE gate-statusbarmanager SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-statusbarmanager", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-statusbarmanager render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "StatusBarManager Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // StoryboardPopoverSegue:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-storyboardpopoversegue-app.ipa");
        if !path.is_file() {
            println!("GATE gate-storyboardpopoversegue SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-storyboardpopoversegue", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-storyboardpopoversegue render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "StoryboardPopoverSegue Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // StoryboardUnwindSegueSource:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-storyboardunwindseguesource-app.ipa");
        if !path.is_file() {
            println!("GATE gate-storyboardunwindseguesource SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-storyboardunwindseguesource", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-storyboardunwindseguesource render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "StoryboardUnwindSegueSource Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SwipeActionsConfiguration:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-swipeactionsconfiguration-app.ipa");
        if !path.is_file() {
            println!("GATE gate-swipeactionsconfiguration SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-swipeactionsconfiguration", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-swipeactionsconfiguration render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SwipeActionsConfiguration Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SymbolContentTransition:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-symbolcontenttransition-app.ipa");
        if !path.is_file() {
            println!("GATE gate-symbolcontenttransition SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-symbolcontenttransition", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-symbolcontenttransition render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SymbolContentTransition Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // SymbolEffectCompletionContext:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-symboleffectcompletioncontext-app.ipa");
        if !path.is_file() {
            println!("GATE gate-symboleffectcompletioncontext SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-symboleffectcompletioncontext", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-symboleffectcompletioncontext render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "SymbolEffectCompletionContext Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // TabAccessory:
    // ready/run/edges checks.
    // Swatch red/green/blue.
    {
        let path = fixture("gate-tabaccessory-app.ipa");
        if !path.is_file() {
            println!("GATE gate-tabaccessory SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-tabaccessory", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-tabaccessory render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TabAccessory Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Swatch red/green/blue.
    {
        let path = fixture("gate-tabgroup-app.ipa");
        if !path.is_file() {
            println!("GATE gate-tabgroup SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-tabgroup", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-tabgroup render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TabGroup Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Swatch red/green/blue.
    {
        let path = fixture("gate-tabsidebaritem-app.ipa");
        if !path.is_file() {
            println!("GATE gate-tabsidebaritem SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-tabsidebaritem", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-tabsidebaritem render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TabSidebarItem Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Swatch red/green/blue.
    {
        let path = fixture("gate-tabsidebarscrolltarget-app.ipa");
        if !path.is_file() {
            println!("GATE gate-tabsidebarscrolltarget SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-tabsidebarscrolltarget", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-tabsidebarscrolltarget render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TabSidebarScrollTarget Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Swatch red/green/blue.
    {
        let path = fixture("gate-tableviewdiffabledatasource-app.ipa");
        if !path.is_file() {
            println!("GATE gate-tableviewdiffabledatasource SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-tableviewdiffabledatasource", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-tableviewdiffabledatasource render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TableViewDiffableDataSource Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // Swatch red/green/blue.
    {
        let path = fixture("gate-tableviewdiffabledatasourcereference-app.ipa");
        if !path.is_file() {
            println!("GATE gate-tableviewdiffabledatasourcereference SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-tableviewdiffabledatasourcereference", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-tableviewdiffabledatasourcereference render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TableViewDiffableDataSourceReference Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Swatch red/green/blue.
    {
        let path = fixture("gate-tableviewdropplaceholder-app.ipa");
        if !path.is_file() {
            println!("GATE gate-tableviewdropplaceholder SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-tableviewdropplaceholder", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-tableviewdropplaceholder render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TableViewDropPlaceholder Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // Swatch red/green/blue.
    {
        let path = fixture("gate-tableviewdropproposal-app.ipa");
        if !path.is_file() {
            println!("GATE gate-tableviewdropproposal SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-tableviewdropproposal", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-tableviewdropproposal render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TableViewDropProposal Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Swatch red/green/blue.
    {
        let path = fixture("gate-tableviewfocusupdatecontext-app.ipa");
        if !path.is_file() {
            println!("GATE gate-tableviewfocusupdatecontext SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-tableviewfocusupdatecontext", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-tableviewfocusupdatecontext render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TableViewFocusUpdateContext Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Swatch red/green/blue.
    {
        let path = fixture("gate-tableviewplaceholder-app.ipa");
        if !path.is_file() {
            println!("GATE gate-tableviewplaceholder SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-tableviewplaceholder", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-tableviewplaceholder render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TableViewPlaceholder Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Swatch red/green/blue.
    {
        let path = fixture("gate-tableviewrowaction-app.ipa");
        if !path.is_file() {
            println!("GATE gate-tableviewrowaction SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-tableviewrowaction", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-tableviewrowaction render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TableViewRowAction Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Swatch red/green/blue.
    {
        let path = fixture("gate-targeteddragpreview-app.ipa");
        if !path.is_file() {
            println!("GATE gate-targeteddragpreview SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-targeteddragpreview", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-targeteddragpreview render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TargetedDragPreview Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }

    // Swatch red/green/blue.
    {
        let path = fixture("gate-targetedpreview-app.ipa");
        if !path.is_file() {
            println!("GATE gate-targetedpreview SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-targetedpreview", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-targetedpreview render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TargetedPreview Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // Swatch red/green/blue.
    {
        let path = fixture("gate-textchecker-app.ipa");
        if !path.is_file() {
            println!("GATE gate-textchecker SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-textchecker", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-textchecker render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "TextChecker Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }


    // Swatch red/green/blue.
    {
        let path = fixture("gate-textcursordroppositionanimator-app.ipa");
        if !path.is_file() {
            println!("GATE gate-textcursordroppositionanimator SKIP (fixture not built)");
        } else {
            let ipa = std::fs::read(&path).expect("gate fixture present");
            gate_session_app(&mut rows, "gate-textcursordroppositionanimator", &ipa, Some(&system), &|s| {
                let expect = |s: &Session, label: &str| -> Result<(), String> {
                    if cfg!(target_arch = "aarch64") && !has_label(s, label) {
                        return Err(format!(
                            "label {label:?} missing: {:?}",
                            s.ui_stats().label_texts
                        ));
                    }
                    Ok(())
                };
                let check_px = |s: &mut Session, want: &str| -> Result<(), String> {
                    if !cfg!(target_arch = "aarch64") {
                        return Ok(());
                    }
                    let (w, h, rgba) = s
                        .render_frame(780, 1688)
                        .ok_or("gate-textcursordroppositionanimator render_frame none")?;
                    let x = (195.0 * w as f32 / 390.0) as usize;
                    let y = (240.0 * h as f32 / 844.0) as usize;
                    let i = (y * w as usize + x) * 4;
                    let px = [rgba[i] as i32, rgba[i + 1] as i32, rgba[i + 2] as i32];
                    let ok = match want {
                        "red" => px[0] > 200 && px[1] < 80 && px[2] < 80,
                        "green" => px[1] > 150 && px[0] < 100 && px[2] < 100,
                        _ => px[2] > 200 && px[0] < 80 && px[1] < 80,
                    };
                    if !ok {
                        return Err(format!("swatch want {want} got {px:?}"));
                    }
                    Ok(())
                };
                expect(s, "CursorAnimator Ready F:0@0")?;
                check_px(s, "red")?;
                if !tap_button(s, "Run") {
                    return Err("tap Run not delivered".into());
                }
                expect(s, "Run Done F:0@0")?;
                check_px(s, "green")?;
                if !tap_button(s, "Edges") {
                    return Err("tap Edges not delivered".into());
                }
                expect(s, "Edges Done F:0@0")?;
                check_px(s, "blue")?;
                Ok(())
            });
        }
    }



    println!("=== APP GATE ===");
    let mut failed = Vec::new();
    let (mut hard_total, mut hard_pass, mut wide_total, mut wide_pass) = (0, 0, 0, 0);
    for row in &rows {
        println!(
            "GATE {} {} {} {}",
            row.app,
            if row.ok { "PASS" } else { "FAIL" },
            if row.hard { "hard" } else { "wide" },
            row.detail
        );
        if row.hard {
            hard_total += 1;
            hard_pass += row.ok as usize;
            if !row.ok {
                failed.push(row.app.clone());
            }
        } else {
            wide_total += 1;
            wide_pass += row.ok as usize;
        }
    }
    println!(
        "=== APP GATE hard {hard_pass}/{hard_total} pass, wide {wide_pass}/{wide_total} pass ==="
    );
    assert!(failed.is_empty(), "app gate failures: {failed:?}");
}
