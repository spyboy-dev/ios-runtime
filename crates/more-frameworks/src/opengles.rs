//! OpenGLES texture-upload conversion core.
//!
//! iOS games upload texture pixels as `GL_BGRA` (the
//! `GL_BGRA_EXT` format Apple exposes); GLES drivers take
//! `GL_RGBA` for the same texture, so the upload path must swap
//! the red and blue channels or the image renders with red and
//! blue exchanged. This module is the conversion core the first
//! GLES texture path (`glTexImage2D` / `glTexSubImage2D`) will
//! call: given the guest's format, type, and pixel-store state
//! (`GL_UNPACK_ROW_LENGTH`, `GL_UNPACK_ALIGNMENT`) plus the
//! source bytes, it produces tightly packed RGBA bytes and a
//! descriptor naming the pixel-store state the driver must set
//! for the upload (row length 0, alignment 1) before restoring
//! the guest's state. No driver is called from here, and no
//! guest dispatch exists yet; both are later wiring.
//!
//! Memory layouts, little-endian (guest and host are both
//! ARM64): `GL_UNSIGNED_BYTE` and `GL_UNSIGNED_INT_8_8_8_8_REV`
//! store the format's components in order, so BGRA is B,G,R,A
//! bytes. `GL_UNSIGNED_INT_8_8_8_8` packs the first component
//! into the most significant byte, so BGRA is A,R,G,B bytes in
//! memory. The same rule covers RGBA uploads, which pass
//! through unchanged for the first two types and reorder for
//! the packed non-REV type.
//!
//! Semantics follow the i2D64 oracle note
//! (`docs/reference/i2d64.md`, round 65; MPL-2.0, behavior
//! only, no code copied).

use std::fmt;

/// `GL_RGBA`: components in R,G,B,A order.
pub const GL_RGBA: u32 = 0x1908;
/// `GL_BGRA` (`GL_BGRA_EXT` on Apple platforms): B,G,R,A order.
pub const GL_BGRA: u32 = 0x80e1;
/// `GL_UNSIGNED_BYTE`: one byte per component, in format order.
pub const GL_UNSIGNED_BYTE: u32 = 0x1401;
/// `GL_UNSIGNED_INT_8_8_8_8`: first component in the most
/// significant byte of a 32-bit word.
pub const GL_UNSIGNED_INT_8_8_8_8: u32 = 0x8367;
/// `GL_UNSIGNED_INT_8_8_8_8_REV`: first component in the least
/// significant byte of a 32-bit word.
pub const GL_UNSIGNED_INT_8_8_8_8_REV: u32 = 0x8368;
/// `GL_UNPACK_ROW_LENGTH` pixel-store parameter.
pub const GL_UNPACK_ROW_LENGTH: u32 = 0x0cf2;
/// `GL_UNPACK_ALIGNMENT` pixel-store parameter.
pub const GL_UNPACK_ALIGNMENT: u32 = 0x0cf5;

/// ES2-core entry points a GLES forwarder must cover before ES2
/// games can run on the GPU bridge by default (ES1
/// fixed-function stays on a software rasterizer). Checklist
/// only: none of these are implemented or dispatched yet.
pub const ES2_CORE_FORWARDER_ENTRY_POINTS: &[&str] = &[
    "glFrontFace",
    "glCopyTexImage2D",
    "glCopyTexSubImage2D",
    "glBlendEquation",
    "glBlendEquationSeparate",
    "glBlendColor",
    "glLineWidth",
    "glFinish",
    "glGetFloatv",
    "glGetBooleanv",
    "glGetBufferParameteriv",
    "glGetAttachedShaders",
    "glIsEnabled",
    "glIsTexture",
    "glValidateProgram",
];

/// One guest texture upload, as `glTexImage2D` /
/// `glTexSubImage2D` present it. For a subimage the caller
/// passes the subimage dimensions and a `pixels` slice already
/// offset to the first source byte; conversion is identical.
#[derive(Debug, Clone, Copy)]
pub struct TextureUploadRequest<'a> {
    pub width: i32,
    pub height: i32,
    /// `GL_RGBA` or `GL_BGRA`.
    pub format: u32,
    /// `GL_UNSIGNED_BYTE`, `GL_UNSIGNED_INT_8_8_8_8`, or
    /// `GL_UNSIGNED_INT_8_8_8_8_REV`.
    pub ty: u32,
    /// Guest `GL_UNPACK_ROW_LENGTH`: pixels per source row, or
    /// 0 for "same as width".
    pub unpack_row_length: i32,
    /// Guest `GL_UNPACK_ALIGNMENT`: 1, 2, 4, or 8.
    pub unpack_alignment: i32,
    pub pixels: &'a [u8],
}

/// A driver-ready upload: tightly packed RGBA bytes plus the
/// pixel-store state to set for the call. The driver sets
/// `GL_UNPACK_ROW_LENGTH` / `GL_UNPACK_ALIGNMENT` from the
/// descriptor, uploads `pixels` as `format`/`ty`, then
/// restores the guest's pixel-store state.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PreparedUpload {
    pub width: i32,
    pub height: i32,
    /// Always `GL_RGBA`.
    pub format: u32,
    /// Always `GL_UNSIGNED_BYTE`.
    pub ty: u32,
    /// Always 0 (tightly packed rows).
    pub unpack_row_length: i32,
    /// Always 1 (no row padding).
    pub unpack_alignment: i32,
    /// `width * height * 4` bytes, R,G,B,A per pixel.
    pub pixels: Vec<u8>,
    /// True when channel order changed (every BGRA upload and
    /// packed non-REV RGBA); false for a plain RGBA repack.
    pub swizzled: bool,
}

/// Why an upload was refused. Nothing is read past the
/// provided source slice on any path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UploadError {
    UnsupportedFormat(u32),
    UnsupportedType(u32),
    InvalidDimensions {
        width: i32,
        height: i32,
    },
    InvalidUnpack {
        row_length: i32,
        alignment: i32,
    },
    /// Source slice shorter than the rows require. `required`
    /// counts full strides for all but the last row, which
    /// needs only its own pixels (no trailing padding).
    Truncated {
        required: usize,
        provided: usize,
    },
    /// Dimensions so large the byte counts overflow.
    Overflow,
}

impl fmt::Display for UploadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnsupportedFormat(format) => {
                write!(f, "unsupported texture format {format:#x}")
            }
            Self::UnsupportedType(ty) => write!(f, "unsupported texture type {ty:#x}"),
            Self::InvalidDimensions { width, height } => {
                write!(f, "invalid texture dimensions {width}x{height}")
            }
            Self::InvalidUnpack {
                row_length,
                alignment,
            } => write!(
                f,
                "invalid unpack state row_length={row_length} alignment={alignment}"
            ),
            Self::Truncated { required, provided } => write!(
                f,
                "truncated texture source: {provided} bytes for {required} required"
            ),
            Self::Overflow => write!(f, "texture size overflows addressable memory"),
        }
    }
}

impl std::error::Error for UploadError {}

/// Channel indices (0=R, 1=G, 2=B, 3=A) in memory order for a
/// format/type pair, or the refusal for an unsupported pair.
fn memory_channel_order(format: u32, ty: u32) -> Result<[usize; 4], UploadError> {
    let components = match format {
        GL_RGBA => [0, 1, 2, 3],
        GL_BGRA => [2, 1, 0, 3],
        other => return Err(UploadError::UnsupportedFormat(other)),
    };
    match ty {
        // Bytes in format order; REV packs the first component
        // into the least significant byte, which is also first
        // in little-endian memory.
        GL_UNSIGNED_BYTE | GL_UNSIGNED_INT_8_8_8_8_REV => Ok(components),
        // First component most significant: memory order is the
        // component order reversed.
        GL_UNSIGNED_INT_8_8_8_8 => Ok([components[3], components[2], components[1], components[0]]),
        other => Err(UploadError::UnsupportedType(other)),
    }
}

/// Convert a guest texture upload to tightly packed RGBA.
///
/// Reads source rows at the stride implied by
/// `unpack_row_length` (0 = width) and `unpack_alignment`,
/// never past `pixels.len()`. RGBA uploads in byte order pass
/// through with only the stride repack; BGRA uploads swap R
/// and B.
pub fn prepare_texture_upload(
    request: TextureUploadRequest<'_>,
) -> Result<PreparedUpload, UploadError> {
    let TextureUploadRequest {
        width,
        height,
        format,
        ty,
        unpack_row_length,
        unpack_alignment,
        pixels,
    } = request;

    if width <= 0 || height <= 0 {
        return Err(UploadError::InvalidDimensions { width, height });
    }
    if unpack_row_length < 0 || !matches!(unpack_alignment, 1 | 2 | 4 | 8) {
        return Err(UploadError::InvalidUnpack {
            row_length: unpack_row_length,
            alignment: unpack_alignment,
        });
    }
    let order = memory_channel_order(format, ty)?;

    let width = width as usize;
    let height = height as usize;
    let row_pixels = if unpack_row_length == 0 {
        width
    } else {
        unpack_row_length as usize
    };
    let alignment = unpack_alignment as usize;
    let row_bytes = width.checked_mul(4).ok_or(UploadError::Overflow)?;
    let stride = row_pixels
        .checked_mul(4)
        .and_then(|bytes| bytes.checked_add(alignment - 1))
        .map(|bytes| bytes & !(alignment - 1))
        .ok_or(UploadError::Overflow)?;
    // Every row but the last occupies a full stride; the last
    // row needs only its own pixels.
    let required = stride
        .checked_mul(height - 1)
        .and_then(|bytes| bytes.checked_add(row_bytes))
        .ok_or(UploadError::Overflow)?;
    if pixels.len() < required {
        return Err(UploadError::Truncated {
            required,
            provided: pixels.len(),
        });
    }

    let out_len = row_bytes.checked_mul(height).ok_or(UploadError::Overflow)?;
    let mut out: Vec<u8> = Vec::new();
    out.try_reserve_exact(out_len)
        .map_err(|_| UploadError::Overflow)?;

    // Source byte offset of each output channel within a pixel.
    let mut source_offset = [0usize; 4];
    for (offset, &channel) in order.iter().enumerate() {
        source_offset[channel] = offset;
    }
    let swizzled = source_offset != [0, 1, 2, 3];

    for row in 0..height {
        let row_start = row * stride;
        for col in 0..width {
            let px = &pixels[row_start + col * 4..row_start + col * 4 + 4];
            out.push(px[source_offset[0]]);
            out.push(px[source_offset[1]]);
            out.push(px[source_offset[2]]);
            out.push(px[source_offset[3]]);
        }
    }

    Ok(PreparedUpload {
        width: width as i32,
        height: height as i32,
        format: GL_RGBA,
        ty: GL_UNSIGNED_BYTE,
        unpack_row_length: 0,
        unpack_alignment: 1,
        pixels: out,
        swizzled,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request<'a>(
        width: i32,
        height: i32,
        format: u32,
        ty: u32,
        pixels: &'a [u8],
    ) -> TextureUploadRequest<'a> {
        TextureUploadRequest {
            width,
            height,
            format,
            ty,
            unpack_row_length: 0,
            unpack_alignment: 1,
            pixels,
        }
    }

    #[test]
    fn bgra_unsigned_byte_swaps_red_and_blue() {
        // Two pixels stored B,G,R,A.
        let src = [10, 20, 30, 40, 50, 60, 70, 80];
        let up = prepare_texture_upload(request(2, 1, GL_BGRA, GL_UNSIGNED_BYTE, &src)).unwrap();
        assert_eq!(up.pixels, [30, 20, 10, 40, 70, 60, 50, 80]);
        assert!(up.swizzled);
        assert_eq!(up.format, GL_RGBA);
        assert_eq!(up.ty, GL_UNSIGNED_BYTE);
        assert_eq!(up.unpack_row_length, 0);
        assert_eq!(up.unpack_alignment, 1);
    }

    #[test]
    fn unpack_row_length_skips_padding_pixels() {
        // 2x2 image inside rows of 4 pixels; padding is 0xee.
        let mut src = Vec::new();
        for row in 0..2u8 {
            for col in 0..4u8 {
                if col < 2 {
                    // B,G,R,A with distinct values per pixel.
                    let base = row * 40 + col * 10;
                    src.extend_from_slice(&[base + 1, base + 2, base + 3, base + 4]);
                } else {
                    src.extend_from_slice(&[0xee; 4]);
                }
            }
        }
        let mut req = request(2, 2, GL_BGRA, GL_UNSIGNED_BYTE, &src);
        req.unpack_row_length = 4;
        let up = prepare_texture_upload(req).unwrap();
        assert_eq!(
            up.pixels,
            [3, 2, 1, 4, 13, 12, 11, 14, 43, 42, 41, 44, 53, 52, 51, 54]
        );
    }

    #[test]
    fn unpack_alignment_pads_rows_and_last_row_needs_no_padding() {
        // Width 1, alignment 8: stride 8. Two rows need
        // 8 + 4 = 12 bytes; trailing padding is not required.
        let src = [
            1, 2, 3, 4, 0xee, 0xee, 0xee, 0xee, // row 0 + padding
            5, 6, 7, 8, // row 1, no trailing padding
        ];
        let mut req = request(1, 2, GL_BGRA, GL_UNSIGNED_BYTE, &src);
        req.unpack_alignment = 8;
        let up = prepare_texture_upload(req).unwrap();
        assert_eq!(up.pixels, [3, 2, 1, 4, 7, 6, 5, 8]);

        // One byte short of the second row is truncated.
        let short = &src[..11];
        let mut req = request(1, 2, GL_BGRA, GL_UNSIGNED_BYTE, short);
        req.unpack_alignment = 8;
        assert_eq!(
            prepare_texture_upload(req),
            Err(UploadError::Truncated {
                required: 12,
                provided: 11
            })
        );
    }

    #[test]
    fn packed_rev_bgra_is_bgra_bytes() {
        // GL_UNSIGNED_INT_8_8_8_8_REV + BGRA: B,G,R,A in memory,
        // same bytes as GL_UNSIGNED_BYTE.
        let src = [10, 20, 30, 40];
        let up = prepare_texture_upload(request(1, 1, GL_BGRA, GL_UNSIGNED_INT_8_8_8_8_REV, &src))
            .unwrap();
        assert_eq!(up.pixels, [30, 20, 10, 40]);
        assert!(up.swizzled);
    }

    #[test]
    fn packed_8888_bgra_is_argb_bytes() {
        // GL_UNSIGNED_INT_8_8_8_8 + BGRA: A,R,G,B in memory.
        let src = [40, 30, 20, 10];
        let up =
            prepare_texture_upload(request(1, 1, GL_BGRA, GL_UNSIGNED_INT_8_8_8_8, &src)).unwrap();
        assert_eq!(up.pixels, [30, 20, 10, 40]);
        assert!(up.swizzled);
    }

    #[test]
    fn rgba_unsigned_byte_passes_through_with_stride_repack() {
        // 1x2 RGBA, row length 2: second pixel of each row is
        // padding and must not appear in the output.
        let src = [
            1, 2, 3, 4, 0xee, 0xee, 0xee, 0xee, //
            5, 6, 7, 8, 0xee, 0xee, 0xee, 0xee,
        ];
        let mut req = request(1, 2, GL_RGBA, GL_UNSIGNED_BYTE, &src);
        req.unpack_row_length = 2;
        let up = prepare_texture_upload(req).unwrap();
        assert_eq!(up.pixels, [1, 2, 3, 4, 5, 6, 7, 8]);
        assert!(!up.swizzled);
    }

    #[test]
    fn rgba_packed_types_follow_the_same_layout_rule() {
        // REV + RGBA is R,G,B,A bytes: passthrough.
        let src = [1, 2, 3, 4];
        let up = prepare_texture_upload(request(1, 1, GL_RGBA, GL_UNSIGNED_INT_8_8_8_8_REV, &src))
            .unwrap();
        assert_eq!(up.pixels, [1, 2, 3, 4]);
        assert!(!up.swizzled);

        // 8_8_8_8 + RGBA is A,B,G,R bytes: reorders.
        let src = [4, 3, 2, 1];
        let up =
            prepare_texture_upload(request(1, 1, GL_RGBA, GL_UNSIGNED_INT_8_8_8_8, &src)).unwrap();
        assert_eq!(up.pixels, [1, 2, 3, 4]);
        assert!(up.swizzled);
    }

    #[test]
    fn subimage_shaped_upload_converts_identically() {
        // Caller offsets into a larger buffer for a 2x1 subimage
        // at (1, 1) of a 4-wide BGRA source; conversion and the
        // descriptor carry only the subimage dimensions.
        let mut src = vec![0xee; 4 * 4 * 4];
        let offset = (4 + 1) * 4;
        src[offset..offset + 8].copy_from_slice(&[10, 20, 30, 40, 50, 60, 70, 80]);
        let up = prepare_texture_upload(request(2, 1, GL_BGRA, GL_UNSIGNED_BYTE, &src[offset..]))
            .unwrap();
        assert_eq!((up.width, up.height), (2, 1));
        assert_eq!(up.pixels, [30, 20, 10, 40, 70, 60, 50, 80]);
    }

    #[test]
    fn refusals_are_typed() {
        let src = [0u8; 16];
        // GL_RGB (0x1907) is not handled by this core.
        assert_eq!(
            prepare_texture_upload(request(1, 1, 0x1907, GL_UNSIGNED_BYTE, &src)),
            Err(UploadError::UnsupportedFormat(0x1907))
        );
        // GL_UNSIGNED_SHORT (0x1403) likewise.
        assert_eq!(
            prepare_texture_upload(request(1, 1, GL_BGRA, 0x1403, &src)),
            Err(UploadError::UnsupportedType(0x1403))
        );
        for (width, height) in [(0, 1), (1, 0), (-2, 2), (2, -1)] {
            assert_eq!(
                prepare_texture_upload(request(width, height, GL_BGRA, GL_UNSIGNED_BYTE, &src)),
                Err(UploadError::InvalidDimensions { width, height })
            );
        }
        // Truncated: 2x2 BGRA needs 16 bytes.
        assert_eq!(
            prepare_texture_upload(request(2, 2, GL_BGRA, GL_UNSIGNED_BYTE, &src[..15])),
            Err(UploadError::Truncated {
                required: 16,
                provided: 15
            })
        );
        for alignment in [0, 3, 16, -4] {
            let mut req = request(1, 1, GL_BGRA, GL_UNSIGNED_BYTE, &src);
            req.unpack_alignment = alignment;
            assert_eq!(
                prepare_texture_upload(req),
                Err(UploadError::InvalidUnpack {
                    row_length: 0,
                    alignment
                })
            );
        }
        let mut req = request(1, 1, GL_BGRA, GL_UNSIGNED_BYTE, &src);
        req.unpack_row_length = -1;
        assert_eq!(
            prepare_texture_upload(req),
            Err(UploadError::InvalidUnpack {
                row_length: -1,
                alignment: 1
            })
        );
    }

    #[test]
    fn huge_dimensions_refuse_without_overflow_panic() {
        let src = [0u8; 4];
        // Largest i32 dimensions: byte counts still fit a 64-bit
        // usize, so the refusal is Truncated with the exact
        // required count, never a wrap or a panic. (Overflow is
        // the same guard on 32-bit usize.)
        assert_eq!(
            prepare_texture_upload(request(i32::MAX, i32::MAX, GL_BGRA, GL_UNSIGNED_BYTE, &src)),
            Err(UploadError::Truncated {
                required: 18_446_744_056_529_682_436,
                provided: 4
            })
        );
        // Large but computable: truncated, with exact counts.
        assert_eq!(
            prepare_texture_upload(request(100_000, 100_000, GL_RGBA, GL_UNSIGNED_BYTE, &src)),
            Err(UploadError::Truncated {
                required: 40_000_000_000,
                provided: 4
            })
        );
    }

    #[test]
    fn es2_forwarder_checklist_is_complete_and_unique() {
        assert_eq!(ES2_CORE_FORWARDER_ENTRY_POINTS.len(), 15);
        let mut sorted = ES2_CORE_FORWARDER_ENTRY_POINTS.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 15);
        assert!(ES2_CORE_FORWARDER_ENTRY_POINTS.contains(&"glValidateProgram"));
    }
}
