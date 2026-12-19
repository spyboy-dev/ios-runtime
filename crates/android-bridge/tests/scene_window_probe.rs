//! Scene-manifest window proof: the fixture app delegate
//! creates no window and implements no configuration
//! callback; Info.plist UIApplicationSceneManifest names
//! GateSceneDelegate, whose willConnect builds the window.
//! This is the real SwiftUI/UIKit scene shape that fell
//! back to the placeholder window on device.

use std::path::PathBuf;

fn fixture_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/gate-scene-app.ipa")
}

fn system_root() -> PathBuf {
    std::env::var_os("GUEST_SYSTEM_IMAGE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tools/guest-dylib/guest-system")
        })
}

#[test]
fn scene_manifest_connects_window() {
    let ipa = std::fs::read(fixture_path()).expect("gate-scene-app.ipa fixture present");
    let root = system_root();
    #[allow(unused_mut)]
    let mut session =
        android_bridge::hle_dispatch::launch_real_ipa_session_with_system(&ipa, Some(root.as_path()))
            .expect("launch session with system");
    let report = session.report().clone();
    eprintln!("scene reason: {}", report.scene_connect_reason);
    eprintln!("main_return: {:?}", report.main_return);
    eprintln!("fatal: {:?}", report.fatal);
    assert!(report.fatal.is_none(), "no fatal error: {:?}", report.fatal);
    #[cfg(target_arch = "aarch64")]
    {
        assert_eq!(report.main_return, Some(42), "scene guest checks pass");
        assert!(
            report
                .scene_connect_reason
                .contains("UIApplicationSceneManifest"),
            "connected via manifest: {}",
            report.scene_connect_reason
        );
        assert!(session.window_is_guest(), "scene window is key and visible");
        assert!(
            session
                .ui_stats()
                .label_texts
                .iter()
                .any(|t| t == "Scene Window"),
            "root label present: {:?}",
            session.ui_stats().label_texts
        );
    }
}
