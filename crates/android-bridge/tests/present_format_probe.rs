//! Present-format policy proof (round 55): Android 16
//! (API 36) never selects a BGRA window or AHB ring, its
//! copy path selects RGBX_8888 with the B/R swap flag,
//! and other levels keep the pre-existing baselines.
//!
//! Drives the full matrix: SDK 34/35/36/37 x every path
//! kind for the default selection, plus every forced
//! format on every level and path.

use android_bridge::present_format::{
    request_present_format, select_present_format, PresentFormat, PresentFormatRefusal,
    PresentPathKind,
};

const SDKS: [u32; 4] = [34, 35, 36, 37];

#[test]
fn default_selection_matrix() {
    use PresentFormat::*;
    use PresentPathKind::*;
    // (sdk, path, format, swap_red_blue, path_enabled)
    let expected: &[(u32, PresentPathKind, PresentFormat, bool, bool)] = &[
        // Off Android 16 the baselines are unchanged:
        // ARGB bitmap copy, BGRA window/AHB/swapchain.
        (34, BitmapCopy, Argb8888, false, true),
        (34, Window, Bgra8888, false, true),
        (34, AhbRing, Bgra8888, false, true),
        (34, VulkanSwapchain, Bgra8888, false, true),
        (35, BitmapCopy, Argb8888, false, true),
        (35, Window, Bgra8888, false, true),
        (35, AhbRing, Bgra8888, false, true),
        (35, VulkanSwapchain, Bgra8888, false, true),
        // Android 16: RGBX copy with B/R swap, RGBX
        // window, AHB ring disabled, swapchain BGRA
        // (VkFormat, not the aborting window format).
        (36, BitmapCopy, Rgbx8888, true, true),
        (36, Window, Rgbx8888, false, true),
        (36, AhbRing, Rgbx8888, false, false),
        (36, VulkanSwapchain, Bgra8888, false, true),
        // API 37 is not assumed broken: baselines return.
        (37, BitmapCopy, Argb8888, false, true),
        (37, Window, Bgra8888, false, true),
        (37, AhbRing, Bgra8888, false, true),
        (37, VulkanSwapchain, Bgra8888, false, true),
    ];
    assert_eq!(expected.len(), SDKS.len() * PresentPathKind::ALL.len());
    for &(sdk, path, format, swap, enabled) in expected {
        let sel = select_present_format(sdk, path);
        assert_eq!(sel.path, path, "sdk {sdk} {path:?}");
        assert_eq!(sel.format, format, "sdk {sdk} {path:?}");
        assert_eq!(sel.swap_red_blue, swap, "sdk {sdk} {path:?}");
        assert_eq!(sel.path_enabled, enabled, "sdk {sdk} {path:?}");
        assert_eq!(
            sel.fallback_path(),
            if enabled { None } else { Some(BitmapCopy) },
            "sdk {sdk} {path:?}"
        );
    }
}

#[test]
fn android_16_never_selects_bgra_window_or_ahb_ring() {
    for path in [PresentPathKind::Window, PresentPathKind::AhbRing] {
        let sel = select_present_format(36, path);
        assert_ne!(sel.format, PresentFormat::Bgra8888, "{path:?}");
    }
    assert!(!select_present_format(36, PresentPathKind::AhbRing).path_enabled);
}

#[test]
fn forced_bgra_refused_on_android_16() {
    for path in [
        PresentPathKind::BitmapCopy,
        PresentPathKind::Window,
        PresentPathKind::AhbRing,
    ] {
        let err = request_present_format(36, path, PresentFormat::Bgra8888)
            .expect_err("forced BGRA on API 36 must be refused");
        assert_eq!(
            err,
            PresentFormatRefusal::BgraOnAndroid16 {
                sdk_level: 36,
                path
            },
            "{path:?}"
        );
        assert!(err.to_string().contains("BGRA_8888"), "{err}");
    }
    // The Vulkan swapchain's BGRA is a VkFormat, not the
    // aborting window PixelFormat: allowed on API 36.
    let sel = request_present_format(
        36,
        PresentPathKind::VulkanSwapchain,
        PresentFormat::Bgra8888,
    )
    .expect("swapchain BGRA stays allowed on API 36");
    assert_eq!(sel.format, PresentFormat::Bgra8888);
    assert!(sel.path_enabled);
    // Forced BGRA is honored on every other level.
    for sdk in [34, 35, 37] {
        for path in PresentPathKind::ALL {
            let sel = request_present_format(sdk, path, PresentFormat::Bgra8888)
                .unwrap_or_else(|e| panic!("sdk {sdk} {path:?}: {e}"));
            assert_eq!(sel.format, PresentFormat::Bgra8888);
            assert!(sel.path_enabled, "sdk {sdk} {path:?}");
        }
    }
}

#[test]
fn forced_safe_formats_honored_on_android_16() {
    for format in [
        PresentFormat::Argb8888,
        PresentFormat::Rgbx8888,
        PresentFormat::Rgba8888,
    ] {
        for path in PresentPathKind::ALL {
            let sel = request_present_format(36, path, format)
                .unwrap_or_else(|e| panic!("{path:?} {format}: {e}"));
            assert_eq!(sel.format, format, "{path:?}");
            // The AHB ring stays disabled on Android 16
            // in any format; every other path runs.
            assert_eq!(
                sel.path_enabled,
                path != PresentPathKind::AhbRing,
                "{path:?} {format}"
            );
        }
    }
}

#[test]
fn swap_flag_only_on_rgbx_copy() {
    // Default selections across the matrix.
    for sdk in SDKS {
        for path in PresentPathKind::ALL {
            let sel = select_present_format(sdk, path);
            assert_eq!(
                sel.swap_red_blue,
                path == PresentPathKind::BitmapCopy && sel.format == PresentFormat::Rgbx8888,
                "default sdk {sdk} {path:?}"
            );
        }
    }
    // Forced requests: every level x path x format.
    for sdk in SDKS {
        for path in PresentPathKind::ALL {
            for format in PresentFormat::ALL {
                let Ok(sel) = request_present_format(sdk, path, format) else {
                    // The only refusal in the matrix.
                    assert_eq!(sdk, 36);
                    assert_eq!(format, PresentFormat::Bgra8888);
                    assert_ne!(path, PresentPathKind::VulkanSwapchain);
                    continue;
                };
                assert_eq!(
                    sel.swap_red_blue,
                    path == PresentPathKind::BitmapCopy && format == PresentFormat::Rgbx8888,
                    "forced sdk {sdk} {path:?} {format}"
                );
            }
        }
    }
    // The one policy-selected swap: Android 16 copy.
    let sel = select_present_format(36, PresentPathKind::BitmapCopy);
    assert_eq!(sel.format, PresentFormat::Rgbx8888);
    assert!(sel.swap_red_blue);
}
