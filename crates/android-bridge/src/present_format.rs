//! Present-format policy by Android SDK level.
//!
//! Android 16 (API 36) SurfaceFlinger aborts compositing a
//! `BGRA_8888` copy-path window ("Unable to generate
//! SkImage", `GL_TEXTURE_EXTERNAL_OES`); the compositor dies
//! and the framework restarts (observed on Samsung S22/S23
//! and Nothing Phone 2; see
//! `docs/reference/asoft-ios-android.md`, round 55). The
//! fix adopted there: the copy path asks `RGBX_8888` (the
//! SurfaceView's own format, B/R swapped in the copy) on
//! every Android 16 device, and the BGRA
//! `AHardwareBuffer` ring is disabled there. Both stay
//! as-is on other Android versions.
//!
//! Our present today is an `ARGB_8888` Bitmap with
//! OPAQUE/TRANSLUCENT windows; no BGRA window or AHB ring
//! exists yet. This module is the policy core that guards
//! the choice when a GPU/AHB present path lands, so the
//! Android 16 rule is decided in one tested place instead
//! of at each call site. Launcher wiring (feeding the
//! device SDK level in and applying the selection) is
//! still owed; nothing here touches a live surface.
//!
//! Policy:
//!
//! - The gate is exactly API 36. Other levels, including
//!   37, keep the pre-existing baselines: `ARGB_8888` for
//!   the bitmap copy path that ships today, `BGRA_8888`
//!   for the planned window, AHB-ring, and Vulkan
//!   swapchain paths. A future level is not assumed
//!   broken (or fixed) without evidence.
//! - On API 36 the bitmap copy path selects `RGBX_8888`
//!   with [`PresentSelection::swap_red_blue`] set: the
//!   copy swaps the red and blue channels per pixel.
//! - On API 36 a window never selects `BGRA_8888`; it
//!   selects `RGBX_8888`. The swap flag stays clear: the
//!   producer writes the selected channel order, and only
//!   the copy conversion swaps.
//! - On API 36 the AHB ring is disabled outright
//!   ([`PresentSelection::path_enabled`] is false), even
//!   for a non-BGRA request: the ring's Android 16
//!   behavior is unproven in any format, so callers fall
//!   back to the bitmap copy path
//!   ([`PresentSelection::fallback_path`]).
//! - The Vulkan swapchain keeps `BGRA_8888` on every
//!   level. That is `VK_FORMAT_B8G8R8A8_*`, the WSI
//!   swapchain format SurfaceFlinger composites natively,
//!   not the `PixelFormat.BGRA_8888` window that aborts;
//!   there is no evidence against it, so it is not
//!   changed on speculation.
//! - Forcing `BGRA_8888` on API 36 for the copy, window,
//!   or AHB-ring path is a typed refusal
//!   ([`PresentFormatRefusal::BgraOnAndroid16`]), never a
//!   silent substitution. Forcing any other format is
//!   honored, subject to the AHB-ring disable above.
//!
//! The swap flag is set in exactly one situation: an
//! `RGBX_8888` bitmap copy, whether selected by policy on
//! API 36 or forced on another level.

use std::fmt;

/// SDK level of Android 16, the only level the BGRA
/// present restriction applies to.
pub const ANDROID_16_SDK_LEVEL: u32 = 36;

/// How a rendered frame reaches the Android compositor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PresentPathKind {
    /// CPU copy of the frame into the present bitmap /
    /// surface. This is the path that ships today
    /// (`ARGB_8888` Bitmap).
    BitmapCopy,
    /// A window surface whose `PixelFormat` the runtime
    /// chooses (planned GPU present path).
    Window,
    /// A ring of `AHardwareBuffer`s queued to the
    /// compositor (planned zero-copy path).
    AhbRing,
    /// A Vulkan WSI swapchain (planned Metal present
    /// path).
    VulkanSwapchain,
}

impl PresentPathKind {
    /// Every path kind, for matrix checks.
    pub const ALL: [PresentPathKind; 4] = [
        PresentPathKind::BitmapCopy,
        PresentPathKind::Window,
        PresentPathKind::AhbRing,
        PresentPathKind::VulkanSwapchain,
    ];
}

/// A 32-bit present pixel format, named by channel order
/// in memory.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PresentFormat {
    /// `ARGB_8888`: today's bitmap copy format
    /// (`Bitmap.Config.ARGB_8888`).
    Argb8888,
    /// `RGBX_8888`: opaque RGB, padding byte ignored.
    /// The Android 16 copy/window format.
    Rgbx8888,
    /// `BGRA_8888`: the format Android 16 SurfaceFlinger
    /// aborts compositing as a window, and the baseline
    /// for the planned window/AHB/swapchain paths on
    /// other levels.
    Bgra8888,
    /// `RGBA_8888`.
    Rgba8888,
}

impl PresentFormat {
    /// Every format, for matrix checks.
    pub const ALL: [PresentFormat; 4] = [
        PresentFormat::Argb8888,
        PresentFormat::Rgbx8888,
        PresentFormat::Bgra8888,
        PresentFormat::Rgba8888,
    ];

    /// Android-style format name, for logs.
    pub fn name(self) -> &'static str {
        match self {
            PresentFormat::Argb8888 => "ARGB_8888",
            PresentFormat::Rgbx8888 => "RGBX_8888",
            PresentFormat::Bgra8888 => "BGRA_8888",
            PresentFormat::Rgba8888 => "RGBA_8888",
        }
    }

    /// `android.graphics.PixelFormat` constant for this
    /// format, when one exists. `ARGB_8888` is a
    /// `Bitmap.Config`, not a `PixelFormat`, so it has
    /// none.
    pub fn android_pixel_format(self) -> Option<i32> {
        match self {
            PresentFormat::Argb8888 => None,
            PresentFormat::Rgba8888 => Some(1),
            PresentFormat::Rgbx8888 => Some(2),
            PresentFormat::Bgra8888 => Some(5),
        }
    }

    /// Whether this is the BGRA format Android 16
    /// restricts.
    pub fn is_bgra(self) -> bool {
        self == PresentFormat::Bgra8888
    }
}

impl fmt::Display for PresentFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// The policy decision for one present path.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PresentSelection {
    /// Path the decision applies to.
    pub path: PresentPathKind,
    /// Format to present in.
    pub format: PresentFormat,
    /// The copy must swap red and blue per pixel. Set
    /// only for an `RGBX_8888` bitmap copy.
    pub swap_red_blue: bool,
    /// Whether the path may run at all. False only for
    /// the AHB ring on Android 16.
    pub path_enabled: bool,
}

impl PresentSelection {
    /// Path to use instead when this one is disabled:
    /// the bitmap copy path, whose own selection carries
    /// the format and swap flag for the fallback.
    pub fn fallback_path(self) -> Option<PresentPathKind> {
        if self.path_enabled {
            None
        } else {
            Some(PresentPathKind::BitmapCopy)
        }
    }
}

/// A forced format request the policy refuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PresentFormatRefusal {
    /// `BGRA_8888` was forced on Android 16 (API 36) for
    /// a copy, window, or AHB-ring path, where
    /// SurfaceFlinger aborts compositing it. The Vulkan
    /// swapchain is exempt: its BGRA is a `VkFormat`, not
    /// a window `PixelFormat`.
    BgraOnAndroid16 {
        /// SDK level the request was made for.
        sdk_level: u32,
        /// Path the BGRA format was forced on.
        path: PresentPathKind,
    },
}

impl fmt::Display for PresentFormatRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PresentFormatRefusal::BgraOnAndroid16 { sdk_level, path } => write!(
                f,
                "BGRA_8888 present refused on Android 16 (API {sdk_level}) \
                 for {path:?}: SurfaceFlinger aborts compositing it"
            ),
        }
    }
}

impl std::error::Error for PresentFormatRefusal {}

/// Whether `sdk_level` is Android 16, the restricted
/// level. Exactly API 36; see the module docs.
pub fn is_android_16(sdk_level: u32) -> bool {
    sdk_level == ANDROID_16_SDK_LEVEL
}

/// Default present selection for `path` at `sdk_level`.
///
/// Off Android 16 this preserves the pre-existing
/// baselines; on Android 16 it applies the round 55
/// rule. See the module docs for the full matrix.
pub fn select_present_format(sdk_level: u32, path: PresentPathKind) -> PresentSelection {
    if !is_android_16(sdk_level) {
        let format = match path {
            PresentPathKind::BitmapCopy => PresentFormat::Argb8888,
            PresentPathKind::Window
            | PresentPathKind::AhbRing
            | PresentPathKind::VulkanSwapchain => PresentFormat::Bgra8888,
        };
        return PresentSelection {
            path,
            format,
            swap_red_blue: false,
            path_enabled: true,
        };
    }
    match path {
        PresentPathKind::BitmapCopy => PresentSelection {
            path,
            format: PresentFormat::Rgbx8888,
            swap_red_blue: true,
            path_enabled: true,
        },
        PresentPathKind::Window => PresentSelection {
            path,
            format: PresentFormat::Rgbx8888,
            swap_red_blue: false,
            path_enabled: true,
        },
        PresentPathKind::AhbRing => PresentSelection {
            path,
            format: PresentFormat::Rgbx8888,
            swap_red_blue: false,
            path_enabled: false,
        },
        PresentPathKind::VulkanSwapchain => PresentSelection {
            path,
            format: PresentFormat::Bgra8888,
            swap_red_blue: false,
            path_enabled: true,
        },
    }
}

/// Selection for a caller-forced `requested` format.
///
/// Honored as asked, except: forcing `BGRA_8888` on
/// Android 16 for the copy, window, or AHB-ring path is
/// refused with [`PresentFormatRefusal::BgraOnAndroid16`],
/// and the AHB ring stays disabled on Android 16 in any
/// format. The swap flag follows the format: set only
/// for an `RGBX_8888` bitmap copy.
pub fn request_present_format(
    sdk_level: u32,
    path: PresentPathKind,
    requested: PresentFormat,
) -> Result<PresentSelection, PresentFormatRefusal> {
    if is_android_16(sdk_level) && requested.is_bgra() && path != PresentPathKind::VulkanSwapchain {
        return Err(PresentFormatRefusal::BgraOnAndroid16 { sdk_level, path });
    }
    Ok(PresentSelection {
        path,
        format: requested,
        swap_red_blue: path == PresentPathKind::BitmapCopy && requested == PresentFormat::Rgbx8888,
        path_enabled: !(is_android_16(sdk_level) && path == PresentPathKind::AhbRing),
    })
}

/// Swap red and blue in place in tightly packed 4-byte
/// pixels: the copy conversion an `RGBX_8888` bitmap
/// copy selection asks for. A trailing partial pixel is
/// left untouched.
pub fn swap_red_blue_in_place(pixels: &mut [u8]) {
    for pixel in pixels.chunks_exact_mut(4) {
        pixel.swap(0, 2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn android_16_gate_is_exactly_api_36() {
        assert!(is_android_16(36));
        for sdk in [34, 35, 37] {
            assert!(!is_android_16(sdk), "sdk {sdk}");
        }
    }

    #[test]
    fn swap_red_blue_swaps_channels_and_ignores_tail() {
        let mut pixels = [10, 20, 30, 40, 1, 2, 3, 4, 9, 9];
        swap_red_blue_in_place(&mut pixels);
        assert_eq!(pixels, [30, 20, 10, 40, 3, 2, 1, 4, 9, 9]);
        // Swapping twice restores the input.
        swap_red_blue_in_place(&mut pixels);
        assert_eq!(pixels, [10, 20, 30, 40, 1, 2, 3, 4, 9, 9]);
    }

    #[test]
    fn pixel_format_codes_match_android() {
        assert_eq!(PresentFormat::Rgba8888.android_pixel_format(), Some(1));
        assert_eq!(PresentFormat::Rgbx8888.android_pixel_format(), Some(2));
        assert_eq!(PresentFormat::Bgra8888.android_pixel_format(), Some(5));
        assert_eq!(PresentFormat::Argb8888.android_pixel_format(), None);
    }
}
