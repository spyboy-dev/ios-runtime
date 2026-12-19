//! Regression: launching an app twice in one process.
//!
//! The launcher loads an IPA at import time and again when
//! the user opens the app. The first session's shipped and
//! system images stay materialized at fixed guest slides, so
//! the second launch used to fail materializing Combine with
//! mmap EEXIST and fall back to the placeholder window. The
//! load path now drops the previous session before launching,
//! unmapping its images. Both loads must produce a guest
//! window. Execution asserts run under qemu-aarch64; the host
//! arch cannot execute guest code.

use std::path::PathBuf;

#[test]
fn second_launch_in_same_process_replaces_session() {
    #[cfg(not(target_arch = "aarch64"))]
    {
        eprintln!("skip: guest execution is aarch64-only");
    }
    #[cfg(target_arch = "aarch64")]
    {
        let guest_system = std::env::var_os("GUEST_SYSTEM_IMAGE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                    .join("../../tools/guest-dylib/guest-system")
            });
        assert!(guest_system.is_dir(), "guest-system tree present");
        let ipa_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../tests/fixtures/guest-uikit-app.ipa");
        let ipa = std::fs::read(&ipa_path).expect("guest-uikit fixture ipa");

        android_bridge::ios_runtime_init();
        android_bridge::set_guest_system_dir(&guest_system.to_string_lossy());
        for attempt in 1..=2 {
            let rc = android_bridge::ios_runtime_load_ipa_bytes(ipa.as_ptr(), ipa.len());
            eprintln!(
                "launch {attempt}: rc={rc} guest_window={} failure={:?}",
                android_bridge::window_is_guest(),
                android_bridge::load_failure()
            );
            assert_eq!(rc, 0, "launch {attempt} succeeds");
            assert!(
                android_bridge::window_is_guest(),
                "launch {attempt} produces a guest window, failure: {}",
                android_bridge::load_failure()
            );
            assert!(
                android_bridge::load_failure().starts_with("guest window live:"),
                "launch {attempt} records live-window diagnostics: {}",
                android_bridge::load_failure()
            );
        }
        android_bridge::set_guest_system_dir("");
    }
}
