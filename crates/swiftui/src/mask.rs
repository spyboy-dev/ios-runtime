//! Alpha-mask compositing core for `View.mask(alignment:)`.
//!
//! Semantics (OpenSwiftUI `7ae6b53`, MIT; see
//! `docs/reference/openswiftui.md` round 55): the mask is the
//! alpha channel of the mask view, `alignment` positions the
//! mask against the content, and layout outputs come from the
//! content (`outputsFromMask` is false) — the mask never
//! changes the laid-out size, and mask pixels outside the
//! content bounds are clipped away. Content pixels the mask
//! does not cover sample mask alpha 0 and become transparent.
//!
//! This module is the pixel core only: the caller renders the
//! content view and the mask view into buffers and hands them
//! here. Guest render wiring (producing those buffers from a
//! live view tree) is not part of this slice.
//!
//! Buffers are tightly packed, row-major, top to bottom.
//! Content is RGBA bytes (4 per pixel); a mask is one alpha
//! byte per pixel ([`AlphaMask::from_rgba`] extracts it from a
//! rendered mask view, discarding its color).
//!
//! Premultiplication: [`apply_alpha_mask`] assumes the content
//! is premultiplied RGBA (color channels already scaled by
//! alpha, as CoreGraphics-style buffers are), so scaling the
//! alpha by the mask alpha scales R, G and B by the same
//! factor to keep the premultiplied invariant (`channel <=
//! alpha`). [`apply_alpha_mask_straight`] is for straight
//! (non-premultiplied) content: only the alpha byte changes
//! and color is preserved exactly, including under a zero
//! mask. Both round to nearest: `(v * m + 127) / 255`.

use std::fmt;

/// Where the mask sits against the content, mirroring
/// SwiftUI's `Alignment` cases. `Center` is the
/// `View.mask(alignment:)` default.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MaskAlignment {
    TopLeading,
    Top,
    TopTrailing,
    Leading,
    #[default]
    Center,
    Trailing,
    BottomLeading,
    Bottom,
    BottomTrailing,
}

impl MaskAlignment {
    /// Offset of the mask's top-left pixel in content
    /// coordinates. Negative when the mask is larger than the
    /// content on that axis; the overhang is clipped by
    /// sampling. Centered axes use floor division, so an odd
    /// size difference leaves the extra pixel on the
    /// trailing/bottom side.
    pub fn offset(
        &self,
        content_width: usize,
        content_height: usize,
        mask_width: usize,
        mask_height: usize,
    ) -> (i32, i32) {
        let dx = content_width as i32 - mask_width as i32;
        let dy = content_height as i32 - mask_height as i32;
        let x = match self {
            Self::TopLeading | Self::Leading | Self::BottomLeading => 0,
            Self::Top | Self::Center | Self::Bottom => dx.div_euclid(2),
            Self::TopTrailing | Self::Trailing | Self::BottomTrailing => dx,
        };
        let y = match self {
            Self::TopLeading | Self::Top | Self::TopTrailing => 0,
            Self::Leading | Self::Center | Self::Trailing => dy.div_euclid(2),
            Self::BottomLeading | Self::Bottom | Self::BottomTrailing => dy,
        };
        (x, y)
    }
}

/// The laid-out size of a masked view: always the content
/// size, whatever the mask size (`outputsFromMask` is false).
pub fn mask_layout_size(
    content_width: usize,
    content_height: usize,
    _mask_width: usize,
    _mask_height: usize,
) -> (usize, usize) {
    (content_width, content_height)
}

/// A mask: one alpha byte per pixel, row-major.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AlphaMask {
    pub width: usize,
    pub height: usize,
    pub alpha: Vec<u8>,
}

impl AlphaMask {
    /// Wraps raw alpha bytes; `alpha.len()` must be
    /// `width * height`.
    pub fn new(width: usize, height: usize, alpha: Vec<u8>) -> Result<Self, MaskError> {
        if alpha.len() != width * height {
            return Err(MaskError::MaskSize {
                expected: width * height,
                actual: alpha.len(),
            });
        }
        Ok(Self {
            width,
            height,
            alpha,
        })
    }

    /// A mask of one alpha value everywhere.
    pub fn solid(width: usize, height: usize, alpha: u8) -> Self {
        Self {
            width,
            height,
            alpha: vec![alpha; width * height],
        }
    }

    /// Extracts the alpha channel of a rendered mask view
    /// (RGBA bytes); its color is discarded.
    pub fn from_rgba(width: usize, height: usize, rgba: &[u8]) -> Result<Self, MaskError> {
        if rgba.len() != width * height * 4 {
            return Err(MaskError::MaskSize {
                expected: width * height * 4,
                actual: rgba.len(),
            });
        }
        Ok(Self {
            width,
            height,
            alpha: rgba.chunks_exact(4).map(|px| px[3]).collect(),
        })
    }

    /// Mask alpha at mask coordinates; 0 outside the mask.
    pub fn sample(&self, x: i32, y: i32) -> u8 {
        if x < 0 || y < 0 || x as usize >= self.width || y as usize >= self.height {
            return 0;
        }
        self.alpha[y as usize * self.width + x as usize]
    }
}

/// A buffer whose length does not match its stated size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MaskError {
    ContentSize { expected: usize, actual: usize },
    MaskSize { expected: usize, actual: usize },
}

impl fmt::Display for MaskError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ContentSize { expected, actual } => {
                write!(f, "content buffer is {actual} bytes, expected {expected}")
            }
            Self::MaskSize { expected, actual } => {
                write!(f, "mask buffer is {actual} bytes, expected {expected}")
            }
        }
    }
}

impl std::error::Error for MaskError {}

/// `v * m / 255`, rounded to nearest.
fn scale(v: u8, m: u8) -> u8 {
    ((v as u32 * m as u32 + 127) / 255) as u8
}

fn apply(
    content: &mut [u8],
    content_width: usize,
    content_height: usize,
    mask: &AlphaMask,
    alignment: MaskAlignment,
    premultiplied: bool,
) -> Result<(usize, usize), MaskError> {
    if content.len() != content_width * content_height * 4 {
        return Err(MaskError::ContentSize {
            expected: content_width * content_height * 4,
            actual: content.len(),
        });
    }
    let (ox, oy) = alignment.offset(content_width, content_height, mask.width, mask.height);
    for y in 0..content_height {
        for x in 0..content_width {
            let m = mask.sample(x as i32 - ox, y as i32 - oy);
            if m == 255 {
                continue;
            }
            let px = &mut content[(y * content_width + x) * 4..][..4];
            if premultiplied {
                for channel in px.iter_mut() {
                    *channel = scale(*channel, m);
                }
            } else {
                px[3] = scale(px[3], m);
            }
        }
    }
    Ok(mask_layout_size(
        content_width,
        content_height,
        mask.width,
        mask.height,
    ))
}

/// Multiplies premultiplied RGBA content by the mask alpha
/// sampled at the alignment offset, in place. Returns the
/// laid-out size, which is the content size.
pub fn apply_alpha_mask(
    content: &mut [u8],
    content_width: usize,
    content_height: usize,
    mask: &AlphaMask,
    alignment: MaskAlignment,
) -> Result<(usize, usize), MaskError> {
    apply(
        content,
        content_width,
        content_height,
        mask,
        alignment,
        true,
    )
}

/// Like [`apply_alpha_mask`] for straight (non-premultiplied)
/// content: only alpha is scaled, color bytes are untouched.
pub fn apply_alpha_mask_straight(
    content: &mut [u8],
    content_width: usize,
    content_height: usize,
    mask: &AlphaMask,
    alignment: MaskAlignment,
) -> Result<(usize, usize), MaskError> {
    apply(
        content,
        content_width,
        content_height,
        mask,
        alignment,
        false,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 2x2 opaque premultiplied content, distinct per pixel.
    fn content2x2() -> Vec<u8> {
        vec![
            255, 0, 0, 255, // red
            0, 200, 0, 255, // green-ish
            0, 0, 128, 128, // half-alpha blue, premultiplied
            64, 64, 64, 64, // quarter-alpha gray, premultiplied
        ]
    }

    #[test]
    fn full_mask_leaves_content_exact() {
        let mut content = content2x2();
        let mask = AlphaMask::solid(2, 2, 255);
        let size = apply_alpha_mask(&mut content, 2, 2, &mask, MaskAlignment::Center).unwrap();
        assert_eq!(size, (2, 2));
        assert_eq!(content, content2x2());
    }

    #[test]
    fn half_alpha_mask_scales_every_channel() {
        let mut content = content2x2();
        let mask = AlphaMask::solid(2, 2, 128);
        apply_alpha_mask(&mut content, 2, 2, &mask, MaskAlignment::Center).unwrap();
        // (v * 128 + 127) / 255: 255->128, 200->100, 128->64, 64->32.
        assert_eq!(
            content,
            vec![
                128, 0, 0, 128, //
                0, 100, 0, 128, //
                0, 0, 64, 64, //
                32, 32, 32, 32,
            ]
        );
    }

    #[test]
    fn zero_mask_clears_premultiplied_but_not_straight_color() {
        let mask = AlphaMask::solid(2, 2, 0);
        let mut content = content2x2();
        apply_alpha_mask(&mut content, 2, 2, &mask, MaskAlignment::Center).unwrap();
        assert_eq!(content, vec![0; 16]);

        let mut content = content2x2();
        apply_alpha_mask_straight(&mut content, 2, 2, &mask, MaskAlignment::Center).unwrap();
        assert_eq!(
            content,
            vec![
                255, 0, 0, 0, //
                0, 200, 0, 0, //
                0, 0, 128, 0, //
                64, 64, 64, 0,
            ]
        );
    }

    #[test]
    fn straight_half_mask_touches_alpha_only() {
        let mut content = content2x2();
        let mask = AlphaMask::solid(2, 2, 128);
        apply_alpha_mask_straight(&mut content, 2, 2, &mask, MaskAlignment::Center).unwrap();
        assert_eq!(
            content,
            vec![
                255, 0, 0, 128, //
                0, 200, 0, 128, //
                0, 0, 128, 64, //
                64, 64, 64, 32,
            ]
        );
    }

    #[test]
    fn offset_mask_covers_only_aligned_corner() {
        // 1x1 opaque mask on 2x2 content: only the aligned
        // pixel survives, the rest sample outside the mask.
        for (alignment, kept) in [
            (MaskAlignment::TopLeading, 0),
            (MaskAlignment::TopTrailing, 1),
            (MaskAlignment::BottomLeading, 2),
            (MaskAlignment::BottomTrailing, 3),
        ] {
            let mut content = content2x2();
            let mask = AlphaMask::solid(1, 1, 255);
            let size = apply_alpha_mask(&mut content, 2, 2, &mask, alignment).unwrap();
            assert_eq!(size, (2, 2), "{alignment:?} layout from content");
            for (i, px) in content.chunks_exact(4).enumerate() {
                let want: &[u8] = if i == kept {
                    &content2x2()[i * 4..i * 4 + 4]
                } else {
                    &[0, 0, 0, 0]
                };
                assert_eq!(px, want, "{alignment:?} pixel {i}");
            }
        }
    }

    #[test]
    fn centered_smaller_mask_offsets_by_floor_half() {
        // 1x1 mask centered on 4x2 content: offset (1, 0),
        // extra column on the trailing side.
        assert_eq!(MaskAlignment::Center.offset(4, 2, 1, 1), (1, 0));
        assert_eq!(MaskAlignment::Center.offset(2, 2, 4, 4), (-1, -1));
        assert_eq!(MaskAlignment::Top.offset(4, 2, 1, 1), (1, 0));
        assert_eq!(MaskAlignment::Leading.offset(4, 2, 1, 1), (0, 0));
        assert_eq!(MaskAlignment::Trailing.offset(4, 2, 1, 1), (3, 0));
        assert_eq!(MaskAlignment::Bottom.offset(4, 2, 1, 1), (1, 1));
    }

    #[test]
    fn partially_off_bounds_mask_is_clipped() {
        // 2x2 mask centered on 1x2 content: offset (-1, 0), so
        // content samples mask column 1 only; mask column 0
        // hangs off the leading edge and is clipped.
        let mask = AlphaMask::new(2, 2, vec![0, 128, 0, 64]).unwrap();
        let mut content = vec![255, 255, 255, 255, 200, 200, 200, 200];
        let size = apply_alpha_mask(&mut content, 1, 2, &mask, MaskAlignment::Center).unwrap();
        assert_eq!(size, (1, 2));
        // Row 0: 255 * 128 -> 128. Row 1: (200*64+127)/255 = 50.
        assert_eq!(content, vec![128, 128, 128, 128, 50, 50, 50, 50]);
    }

    #[test]
    fn larger_mask_layout_still_from_content() {
        assert_eq!(mask_layout_size(2, 3, 10, 10), (2, 3));
        assert_eq!(mask_layout_size(10, 10, 2, 3), (10, 10));
    }

    #[test]
    fn from_rgba_keeps_only_alpha() {
        let mask = AlphaMask::from_rgba(2, 1, &[255, 0, 0, 10, 0, 255, 0, 20]).unwrap();
        assert_eq!(mask.alpha, vec![10, 20]);
        assert_eq!(mask.sample(0, 0), 10);
        assert_eq!(mask.sample(2, 0), 0);
        assert_eq!(mask.sample(-1, 0), 0);
        assert_eq!(mask.sample(0, 1), 0);
    }

    #[test]
    fn size_mismatches_are_errors_not_panics() {
        assert_eq!(
            AlphaMask::new(2, 2, vec![0; 3]),
            Err(MaskError::MaskSize {
                expected: 4,
                actual: 3
            })
        );
        assert!(AlphaMask::from_rgba(2, 2, &[0; 15]).is_err());
        let mut content = vec![0; 15];
        let mask = AlphaMask::solid(2, 2, 255);
        assert_eq!(
            apply_alpha_mask(&mut content, 2, 2, &mask, MaskAlignment::Center),
            Err(MaskError::ContentSize {
                expected: 16,
                actual: 15
            })
        );
    }

    #[test]
    fn modifier_mask_alignment_defaults_to_center() {
        use crate::Modifier;
        assert_eq!(
            Modifier::Mask("circle".into()).mask_alignment(),
            Some(MaskAlignment::Center)
        );
        assert_eq!(
            Modifier::MaskAligned {
                shape: "circle".into(),
                alignment: MaskAlignment::TopLeading,
            }
            .mask_alignment(),
            Some(MaskAlignment::TopLeading)
        );
        assert_eq!(Modifier::Opacity(0.5).mask_alignment(), None);
        assert_eq!(MaskAlignment::default(), MaskAlignment::Center);
    }

    #[test]
    fn empty_content_and_mask_are_noops() {
        let mut content: Vec<u8> = Vec::new();
        let mask = AlphaMask::solid(0, 0, 255);
        assert_eq!(
            apply_alpha_mask(&mut content, 0, 0, &mask, MaskAlignment::Center),
            Ok((0, 0))
        );
        // Empty mask over real content: everything transparent.
        let mut content = content2x2();
        apply_alpha_mask(&mut content, 2, 2, &mask, MaskAlignment::Center).unwrap();
        assert_eq!(content, vec![0; 16]);
    }
}
