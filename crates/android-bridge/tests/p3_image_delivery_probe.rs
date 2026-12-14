//! P3 proof: the guest system image as packaged in the APK
//! loads guest dylibs from the installed on-device path.
//!
//! The APK carries `assets/guest-system/` (generated at
//! build time from `tools/guest-dylib/guest-system`) plus a
//! content stamp; the launcher extracts it to
//! `filesDir/guest-system` and points the runtime at that
//! directory. This probe reproduces that layout: stage the
//! repo tree as APK assets, "extract" it to a files dir,
//! then launch the guest UIKit fixture against the extracted
//! root. Guest IMPs must serve the run, exactly as on
//! device. Host asserts cover packaging shape and binding;
//! execution asserts run under qemu-aarch64.

use std::path::{Path, PathBuf};

fn repo_guest_system() -> PathBuf {
    std::env::var_os("GUEST_SYSTEM_IMAGE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/guest-dylib/guest-system")
        })
}

fn fixture_ipa() -> Vec<u8> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../tests/fixtures/guest-uikit-app.ipa");
    std::fs::read(&path).expect("guest-uikit fixture ipa")
}

fn copy_tree(from: &Path, to: &Path) -> usize {
    let mut files = 0;
    for entry in std::fs::read_dir(from).expect("read tree") {
        let entry = entry.expect("tree entry");
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            std::fs::create_dir_all(&target).expect("mkdir");
            files += copy_tree(&entry.path(), &target);
        } else {
            std::fs::copy(entry.path(), &target).expect("copy file");
            files += 1;
        }
    }
    files
}

#[test]
fn packaged_image_installs_and_serves_guest_dylibs() {
    let source = repo_guest_system();
    assert!(
        source.is_dir(),
        "repo guest-system tree present at {}",
        source.display()
    );

    // APK layout: assets/guest-system/** + stamp, extracted
    // by the launcher to files/guest-system.
    // Under the workspace target dir, not temp_dir: the
    // Android target's temp_dir falls back to /data/local/tmp,
    // which does not exist under qemu in CI.
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(format!("p3-image-delivery-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let assets = base.join("assets/guest-system");
    std::fs::create_dir_all(&assets).expect("assets dir");
    let packaged_files = copy_tree(&source, &assets);
    std::fs::write(base.join("assets/guest-system-stamp.txt"), "probe-stamp\n")
        .expect("stamp asset");
    let installed = base.join("files/guest-system");
    std::fs::create_dir_all(&installed).expect("files dir");
    let extracted_files = copy_tree(&assets, &installed);
    assert_eq!(packaged_files, extracted_files, "extraction is complete");
    assert!(packaged_files >= 8, "image carries its frameworks");

    // The installed root yields every packaged framework.
    let entries = android_bridge::guest_image::system_image_entries(&installed)
        .expect("entries from installed image");
    let labels: Vec<&str> = entries.iter().map(|(label, _)| label.as_str()).collect();
    eprintln!("packaged files: {packaged_files}, image entries: {}", entries.len());
    eprintln!("entries: {labels:?}");
    for framework in [
        "AVFoundation",
        "Combine",
        "Metal",
        "QuartzCore",
        "UIKit",
        "WebKit",
    ] {
        let label = format!("System/Library/Frameworks/{framework}.framework/{framework}");
        assert!(labels.contains(&label.as_str()), "{label} packaged");
    }

    // The launcher setter round-trips the installed root.
    android_bridge::set_guest_system_dir(&installed.to_string_lossy());
    assert_eq!(
        android_bridge::guest_image::installed_root_path().as_deref(),
        Some(installed.as_path())
    );
    android_bridge::set_guest_system_dir("");
    assert!(android_bridge::guest_image::installed_root_path().is_none());

    // Launch the guest UIKit fixture from the installed root.
    let ipa = fixture_ipa();
    let report = android_bridge::hle_dispatch::launch_real_ipa_with_system(&ipa, &installed)
        .expect("launch with installed image");
    eprintln!(
        "guest classes: {}, unresolved: {}, fatal: {:?}",
        report.guest_classes.len(),
        report.unresolved_symbols.len(),
        report.fatal
    );
    assert!(
        report.guest_classes.iter().any(|c| c == "UIView"),
        "guest UIView registered from packaged UIKit"
    );
    assert!(report.unresolved_symbols.is_empty(), "every import binds");
    assert!(report.fatal.is_none(), "no fatal error: {:?}", report.fatal);

    #[cfg(target_arch = "aarch64")]
    {
        let session = android_bridge::hle_dispatch::launch_real_ipa_session_with_system(
            &ipa,
            Some(installed.as_path()),
        )
        .expect("session with installed image");
        let report = session.report();
        eprintln!("main_return: {:?}", report.main_return);
        eprintln!("dispatches: {}", session.dispatch_count());
        eprintln!("guest IMP calls: {}", session.guest_imp_calls());
        eprintln!("unknown: {:?}", session.unknown_dispatches());
        assert_eq!(report.main_return, Some(42), "guest behavior checks pass");
        assert!(session.window_is_guest(), "guest window is key and visible");
        assert!(session.guest_imp_calls() > 0, "guest IMPs served the run");
        assert!(session.unknown_dispatches().is_empty(), "0 unknown dispatches");
    }

    let _ = std::fs::remove_dir_all(&base);
}
