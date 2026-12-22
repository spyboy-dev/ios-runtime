//! Guest components delivery proof: the P2 components
//! image as packaged in the APK overlays the installed
//! guest system root and the runtime resolves it from
//! that device path.
//!
//! The APK carries `assets/guest-components/` (generated
//! at build time from the staged components tree) plus a
//! stamp; the launcher extracts the guest system image,
//! overlays the components tree onto the same installed
//! directory, and points the runtime at it. This probe
//! reproduces that layout: stage the repo guest-system
//! tree as the installed root, overlay the components
//! tree the way the launcher does, then assert the
//! installed root yields both images' entries and still
//! launches the guest UIKit fixture.
//!
//! The components image is a CI artifact, never
//! committed: point `GUEST_COMPONENTS_DIR` at the
//! unpacked root (Build APK staging does this from the
//! guest-components artifact). Without the env var the
//! probe falls back to the workspace-local image and
//! skips when that is absent too; with the env var set
//! but missing it panics, matching the Swift probes.

use std::path::{Path, PathBuf};

fn components_dir() -> (PathBuf, bool) {
    match std::env::var_os("GUEST_COMPONENTS_DIR") {
        Some(value) => (PathBuf::from(value), true),
        None => (
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../../../guest-components-image/guest-image"),
            false,
        ),
    }
}

fn repo_guest_system() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/guest-dylib/guest-system")
}

fn fixture_ipa() -> Vec<u8> {
    let path =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/guest-uikit-app.ipa");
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
fn components_overlay_resolves_from_installed_root() {
    let (components, required) = components_dir();
    if !components.is_dir() {
        assert!(
            !required,
            "GUEST_COMPONENTS_DIR set but missing at {}",
            components.display()
        );
        eprintln!(
            "guest components image absent at {}; skipping delivery probe",
            components.display()
        );
        return;
    }

    // The components tree itself must carry Combine: the
    // guest-system tree also ships a Combine dylib, so the
    // merged-root labels below cannot tell a components
    // image that dropped it from a complete one.
    assert!(
        components
            .join("System/Library/Frameworks/Combine.framework/Combine")
            .is_file(),
        "components image carries Combine.framework"
    );

    // Installed root: the extracted guest system image,
    // then the components overlay copied over it, the way
    // the launcher extracts the packaged assets on device.
    // Under the workspace target dir, not temp_dir: the
    // Android target's temp_dir falls back to /data/local/tmp,
    // which does not exist under qemu in CI.
    let base = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../target")
        .join(format!("guest-components-delivery-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    let installed = base.join("files/guest-system");
    std::fs::create_dir_all(&installed).expect("files dir");
    let system_files = copy_tree(&repo_guest_system(), &installed);
    let component_files = copy_tree(&components, &installed);
    eprintln!("system files: {system_files}, component files: {component_files}");
    assert!(system_files >= 8, "system image carries its frameworks");
    assert!(component_files >= 8, "components image carries its tree");
    std::fs::write(installed.join(".components-stamp"), "probe-stamp").expect("overlay stamp");

    // The installed root yields both images' entries.
    let entries = android_bridge::guest_image::system_image_entries(&installed)
        .expect("entries from installed image");
    let labels: Vec<&str> = entries.iter().map(|(label, _)| label.as_str()).collect();
    for label in [
        "System/Library/Frameworks/UIKit.framework/UIKit",
        "System/Library/Frameworks/SwiftUI.framework/SwiftUI",
        "System/Library/Frameworks/Combine.framework/Combine",
        "usr/lib/swift/libswiftCore.dylib",
        "usr/lib/swift/libswiftFoundation.dylib",
    ] {
        assert!(labels.contains(&label), "{label} resolves from installed root");
    }
    assert!(
        installed.join("usr/share/icu/icudt76l.dat").is_file(),
        "ICU data overlaid beside the dylibs"
    );

    // The launcher setter round-trips the installed root.
    android_bridge::set_guest_system_dir(&installed.to_string_lossy());
    assert_eq!(
        android_bridge::guest_image::installed_root_path().as_deref(),
        Some(installed.as_path())
    );
    android_bridge::set_guest_system_dir("");

    // The overlay did not break the system image: the
    // guest UIKit fixture still launches and binds clean.
    let ipa = fixture_ipa();
    let report = android_bridge::hle_dispatch::launch_real_ipa_with_system(&ipa, &installed)
        .expect("launch with overlaid image");
    assert!(
        report.guest_classes.iter().any(|c| c == "UIView"),
        "guest UIView registered from packaged UIKit"
    );
    assert!(report.unresolved_symbols.is_empty(), "every import binds");
    assert!(report.fatal.is_none(), "no fatal error: {:?}", report.fatal);

    let _ = std::fs::remove_dir_all(&base);
}
