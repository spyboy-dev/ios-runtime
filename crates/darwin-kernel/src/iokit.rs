//! IOKit: a mock device registry in the shape of
//! `IORegistryEntry` / `IOService`.
//!
//! Milestone 43. A real IOKit registry is a tree of device
//! objects with properties, parents, and children, matched by
//! class and name. This registry keeps that shape in process:
//! services register with a class name and string properties,
//! children attach to parents, and lookups run by name, by
//! class, or by parent. It is a registry, not a driver: no
//! hardware is probed, and the properties are the ones the
//! caller registered. The well-known service names here
//! (`IOPlatformExpertDevice`, `AppleARMPE`, and the rest) are
//! the names iOS device trees use; the registry only holds
//! entries the runtime or a test put there. The module
//! also carries the IOSurface allocation core: format
//! classification, lossless-format normalization, and the
//! 64-byte aligned plane geometry a linear allocation
//! reports.

use std::collections::HashMap;

/// IOKit class of the kernel network stack service. configd's
/// InterfaceNamer waits for this service before it publishes
/// interface names; without it, `SCNetworkInterfaceCopyAll`
/// callers block until the namer's stack timeout.
pub const IO_NETWORK_STACK_CLASS: &str = "IONetworkStack";

/// User client class the network stack vends to userspace.
pub const IO_NETWORK_STACK_USER_CLIENT: &str = "IONetworkStackUserClient";

/// Provider class the network stack matches against.
pub const IO_RESOURCES_CLASS: &str = "IOResources";

/// IOKit class guest libSMC matches (`IOServiceMatching
/// ("AppleSMC")`). The endpoint we publish is a subclass in
/// the real class chain
/// (AppleSMCKeysEndpoint > AppleSMC > IOService); this
/// registry has no superclass chain, so conformance is a
/// class-name match against either name.
pub const APPLE_SMC_CLASS: &str = "AppleSMC";

/// The keys endpoint published under `IOResources` at boot.
/// It holds no keys: it exists so SMC clients that open the
/// service unconditionally (libSMC, PerfPowerServices) get
/// terminal answers instead of walking key indexes forever.
pub const APPLE_SMC_KEYS_ENDPOINT_CLASS: &str = "AppleSMCKeysEndpoint";

/// User client class the SMC endpoint vends to userspace.
pub const APPLE_SMC_USER_CLIENT: &str = "AppleSMCClient";

/// IOReturn: the call succeeded.
pub const KIO_RETURN_SUCCESS: i32 = 0;

/// IOReturn: the selector is not implemented
/// (`kIOReturnUnsupported`).
pub const KIO_RETURN_UNSUPPORTED: i32 = 0xe000_02c7_u32 as i32;

/// IOReturn: an argument was invalid
/// (`kIOReturnBadArgument`).
pub const KIO_RETURN_BAD_ARGUMENT: i32 = 0xe000_02c2_u32 as i32;

/// IOReturn: the service is not in the registry
/// (`kIOReturnNotFound`).
pub const KIO_RETURN_NOT_FOUND: i32 = 0xe000_02f0_u32 as i32;

/// Size of libSMC's SMC parameter block, in and out.
pub const SMC_PARAM_BLOCK_LEN: usize = 0xa8;

/// Offset of the SMC result byte in the parameter block.
pub const SMC_RESULT_OFFSET: usize = 0x28;

/// Offset of the SMC command byte in the parameter block.
pub const SMC_COMMAND_OFFSET: usize = 0x2a;

/// Offset of the command's key index (little-endian u32)
/// in the parameter block.
pub const SMC_INDEX_OFFSET: usize = 0x2c;

/// SMC command: get the key at an index
/// (`SMCGetKeyFromIndex`).
pub const SMC_CMD_GET_KEY_FROM_INDEX: u8 = 8;

/// SMC result: the named key does not exist
/// (`kSMCKeyNotFound`).
pub const SMC_KEY_NOT_FOUND: u8 = 0x84;

/// SMC result: the key index is out of range
/// (`kSMCKeyIndexRangeError`). Index walks stop on this.
pub const SMC_KEY_INDEX_RANGE_ERROR: u8 = 0xb8;

/// AppleSMCClient selector: open the client.
pub const SMC_SELECTOR_OPEN: u32 = 0;

/// AppleSMCClient selector: close the client.
pub const SMC_SELECTOR_CLOSE: u32 = 1;

/// AppleSMCClient selector: run an SMC command from the
/// parameter block.
pub const SMC_SELECTOR_COMMAND: u32 = 2;

/// One AppleSMCClient connection. The endpoint holds no
/// keys and keeps no per-client state beyond open/closed,
/// so commands answer the same in either state.
#[derive(Debug, Default)]
pub struct SmcClient {
    open: bool,
}

impl SmcClient {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    /// `IOConnectCallMethod` dispatch for AppleSMCClient:
    /// selector 0 opens, 1 closes, 2 runs the SMC command
    /// in `input`. Selector 2 needs the full 0xa8-byte
    /// parameter block in and out; the reply is the full
    /// block with only the result byte rewritten. The
    /// endpoint has no keys, so GetKeyFromIndex answers
    /// out-of-range at every index (index walks terminate
    /// at once) and every keyed command answers not-found.
    pub fn call(
        &mut self,
        selector: u32,
        input: &[u8],
        output_capacity: usize,
    ) -> Result<Vec<u8>, i32> {
        match selector {
            SMC_SELECTOR_OPEN => {
                self.open = true;
                Ok(Vec::new())
            }
            SMC_SELECTOR_CLOSE => {
                self.open = false;
                Ok(Vec::new())
            }
            SMC_SELECTOR_COMMAND => {
                if input.len() < SMC_PARAM_BLOCK_LEN || output_capacity < SMC_PARAM_BLOCK_LEN {
                    return Err(KIO_RETURN_BAD_ARGUMENT);
                }
                let mut reply = input[..SMC_PARAM_BLOCK_LEN].to_vec();
                reply[SMC_RESULT_OFFSET] =
                    if reply[SMC_COMMAND_OFFSET] == SMC_CMD_GET_KEY_FROM_INDEX {
                        SMC_KEY_INDEX_RANGE_ERROR
                    } else {
                        SMC_KEY_NOT_FOUND
                    };
                Ok(reply)
            }
            _ => Err(KIO_RETURN_UNSUPPORTED),
        }
    }
}

/// IOSurface property alignment. Surfaces are handed to
/// the GPU/display path, which requires 64-byte aligned
/// plane offsets and row strides; the alignment masks
/// IOSurface reports for both properties are 63, so
/// `IOSurfaceAlignProperty` rounds to a 64-byte
/// boundary.
pub const IOSURFACE_ALIGN_MASK: usize = 63;

/// Alignment masks for (plane offset, bytes per row).
pub fn iosurface_property_alignment() -> (usize, usize) {
    (IOSURFACE_ALIGN_MASK, IOSURFACE_ALIGN_MASK)
}

/// `IOSurfaceAlignProperty`: round `value` up to the
/// boundary `mask` describes.
pub fn iosurface_align_property(value: usize, mask: usize) -> usize {
    (value + mask) & !mask
}

/// Aligned bytes-per-row for a plane `width` pixels wide
/// with `bytes_per_element` bytes per pixel: always a
/// multiple of 64.
pub fn iosurface_bytes_per_row(width: usize, bytes_per_element: usize) -> usize {
    let (_, row_mask) = iosurface_property_alignment();
    iosurface_align_property(width * bytes_per_element, row_mask)
}

/// Aligned plane offset: always a multiple of 64.
pub fn iosurface_plane_offset(offset: usize) -> usize {
    let (offset_mask, _) = iosurface_property_alignment();
    iosurface_align_property(offset, offset_mask)
}

/// An IOSurface pixel format: an OSType FourCC stored
/// big-endian, so `BGRA` is `0x4247_5241`.
pub const fn iosurface_fourcc(bytes: [u8; 4]) -> u32 {
    u32::from_be_bytes(bytes)
}

/// Apple lossless-compressed IOSurface formats (`&`-led
/// FourCCs; CoreVideo's `Lossless_*` pixel formats). The
/// four named here have known linear equivalents and are
/// served as those equivalents at allocation (see
/// [`iosurface_lossless_linear_equivalent`]): callers that
/// ask for a lossless surface first and give up on refusal
/// (poster snapshots, WebKit GPU) never retry linear, so
/// refusing a format we can back linearly loses the
/// surface outright. The rest of the family shares the
/// `&` lead byte, and classification keys on it, so an
/// unlisted `&`-led code is still refused as lossless:
/// nothing here compresses or decompresses it, and the
/// refusal is the caller's signal to retry linear.
pub const IOSURFACE_FORMAT_LOSSLESS_BGA: u32 = iosurface_fourcc(*b"&BGA");
pub const IOSURFACE_FORMAT_LOSSLESS_W3R: u32 = iosurface_fourcc(*b"&w3r");
pub const IOSURFACE_FORMAT_LOSSLESS_B38: u32 = iosurface_fourcc(*b"&b38");
pub const IOSURFACE_FORMAT_LOSSLESS_RHA: u32 = iosurface_fourcc(*b"&RhA");

/// The lossless formats with a known linear equivalent.
/// The family rule in [`classify_iosurface_format`] covers
/// the rest, which stay refused.
pub const IOSURFACE_LOSSLESS_FORMATS: [u32; 4] = [
    IOSURFACE_FORMAT_LOSSLESS_BGA,
    IOSURFACE_FORMAT_LOSSLESS_W3R,
    IOSURFACE_FORMAT_LOSSLESS_B38,
    IOSURFACE_FORMAT_LOSSLESS_RHA,
];

/// Linear IOSurface formats this runtime allocates. `BGRA`
/// and `RGBA` are the 32-bit FourCCs
/// (`kCVPixelFormatType_32BGRA` / `32RGBA`); metal-compat
/// names the same byte orders `BGRA8Unorm` / `RGBA8Unorm`.
/// `420v` and `x420` are the biplanar video formats
/// metal-compat's `BiplanarFormat` names. `RGhA` is
/// 64-bit RGBA half float (`kCVPixelFormatType_64RGBAHalf`),
/// `w30r` the packed 30-bit wide-gamut RGB
/// (`kCVPixelFormatType_30RGBLEPackedWideGamut`), and
/// `b3a8` its biplanar sibling with a separate 8-bit alpha
/// plane (`kCVPixelFormatType_30RGBLE_8A_BiPlanar`); those
/// three are also the linear equivalents of `&RhA`, `&w3r`,
/// and `&b38`.
pub const IOSURFACE_FORMAT_BGRA: u32 = iosurface_fourcc(*b"BGRA");
pub const IOSURFACE_FORMAT_RGBA: u32 = iosurface_fourcc(*b"RGBA");
pub const IOSURFACE_FORMAT_420V: u32 = iosurface_fourcc(*b"420v");
pub const IOSURFACE_FORMAT_X420: u32 = iosurface_fourcc(*b"x420");
pub const IOSURFACE_FORMAT_RGHA: u32 = iosurface_fourcc(*b"RGhA");
pub const IOSURFACE_FORMAT_W30R: u32 = iosurface_fourcc(*b"w30r");
pub const IOSURFACE_FORMAT_B3A8: u32 = iosurface_fourcc(*b"b3a8");

/// The linear equivalent of a lossless-compressed format,
/// when one is known: `&BGA` is lossless `BGRA`, `&RhA`
/// lossless `RGhA`, `&w3r` lossless `w30r`, and `&b38`
/// lossless `b3a8`. `None` for every other format,
/// including unmapped `&`-led codes, which allocation
/// refuses so the caller retries linear itself.
pub fn iosurface_lossless_linear_equivalent(pixel_format: u32) -> Option<u32> {
    match pixel_format {
        IOSURFACE_FORMAT_LOSSLESS_BGA => Some(IOSURFACE_FORMAT_BGRA),
        IOSURFACE_FORMAT_LOSSLESS_RHA => Some(IOSURFACE_FORMAT_RGHA),
        IOSURFACE_FORMAT_LOSSLESS_W3R => Some(IOSURFACE_FORMAT_W30R),
        IOSURFACE_FORMAT_LOSSLESS_B38 => Some(IOSURFACE_FORMAT_B3A8),
        _ => None,
    }
}

/// `kIOReturnUnsupported` (`IOKit/IOReturn.h`): the refusal
/// a user-client caller surfaces for a format it cannot
/// back.
pub const IO_RETURN_UNSUPPORTED: i32 = 0xe000_02c7u32 as i32;
/// `kIOReturnBadArgument`.
pub const IO_RETURN_BAD_ARGUMENT: i32 = 0xe000_02c2u32 as i32;
/// `kIOReturnNoMemory`.
pub const IO_RETURN_NO_MEMORY: i32 = 0xe000_02bdu32 as i32;

/// What an IOSurface pixel format is to this runtime.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IOSurfaceFormatClass {
    /// An Apple lossless-compressed format (`&`-led
    /// FourCC). One with a known linear equivalent is
    /// allocated as that equivalent; the rest are refused
    /// at allocation and the caller retries linear.
    Lossless,
    /// A linear format [`iosurface_allocate`] allocates
    /// with 64-byte aligned geometry.
    Linear,
    /// Anything else. Refused typed rather than allocated
    /// blank.
    Unknown,
}

/// Classify an IOSurface pixel format. The lossless family
/// is every `&`-led FourCC (see
/// [`IOSURFACE_LOSSLESS_FORMATS`]); the linear set is the
/// formats this runtime allocates.
pub fn classify_iosurface_format(pixel_format: u32) -> IOSurfaceFormatClass {
    if pixel_format.to_be_bytes()[0] == b'&' {
        return IOSurfaceFormatClass::Lossless;
    }
    match pixel_format {
        IOSURFACE_FORMAT_BGRA
        | IOSURFACE_FORMAT_RGBA
        | IOSURFACE_FORMAT_420V
        | IOSURFACE_FORMAT_X420
        | IOSURFACE_FORMAT_RGHA
        | IOSURFACE_FORMAT_W30R
        | IOSURFACE_FORMAT_B3A8 => IOSurfaceFormatClass::Linear,
        _ => IOSurfaceFormatClass::Unknown,
    }
}

/// One plane of an allocated surface: its geometry and its
/// place in the allocation. In the derived layout
/// `bytes_per_row` and `offset` are 64-byte aligned and
/// `size` is the plane's full extent. In a caller layout
/// (see [`iosurface_allocate_with_caller_layout`]) `offset`
/// is where visible pixel (0, 0) sits, `size` is the full
/// extended plane measured from `base`, and `base` is the
/// start of that extended backing: `Some(0)` when the
/// caller supplied an explicit zero base, `None` when it
/// supplied none. The two are not interchangeable: an
/// absent base defaults to `offset` (no border before the
/// visible pixels), an explicit zero anchors the extended
/// range at the start of the allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IOSurfacePlane {
    pub index: usize,
    pub width: usize,
    pub height: usize,
    pub bytes_per_element: usize,
    pub bytes_per_row: usize,
    pub base: Option<usize>,
    pub offset: usize,
    pub size: usize,
}

impl IOSurfacePlane {
    /// Start of the plane's backing range: the explicit
    /// base when supplied, otherwise the visible offset.
    pub fn effective_base(&self) -> usize {
        self.base.unwrap_or(self.offset)
    }
}

/// A surface allocation: the geometry a caller backs with
/// memory. This core computes geometry only; it owns no
/// pixel storage.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IOSurfaceAllocation {
    pub width: usize,
    pub height: usize,
    pub pixel_format: u32,
    pub planes: Vec<IOSurfacePlane>,
    /// Derived layout: end of the last plane. Caller
    /// layout: the caller's `alloc_size`, borders included.
    pub total_size: usize,
}

impl IOSurfaceAllocation {
    pub fn plane_count(&self) -> usize {
        self.planes.len()
    }

    pub fn plane(&self, index: usize) -> Option<&IOSurfacePlane> {
        self.planes.get(index)
    }

    /// Bytes per row of plane 0.
    pub fn bytes_per_row(&self) -> usize {
        self.planes[0].bytes_per_row
    }

    /// Direct present reads the backing from byte 0, so it
    /// requires visible pixel (0, 0) of plane 0 at offset 0.
    /// An extended-border surface (visible pixels behind a
    /// motion-compensation border) must go through a path
    /// that honours the offset instead.
    pub fn validate_presentable(&self) -> Result<(), IOSurfaceAllocError> {
        let offset = self.planes[0].offset;
        if offset != 0 {
            return Err(IOSurfaceAllocError::PresentOffsetNonZero { offset });
        }
        Ok(())
    }
}

/// Why an IOSurface allocation was refused. Each refusal is
/// typed so a caller can tell a lossless format it should
/// retry linear from geometry it must fix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IOSurfaceAllocError {
    /// A lossless-compressed format with no known linear
    /// equivalent. Refused at allocation, before geometry
    /// validation, so the caller takes its linear retry
    /// instead of receiving blank tiles.
    LosslessUnsupported { pixel_format: u32 },
    /// A format outside the linear set this runtime
    /// allocates.
    UnknownFormat { pixel_format: u32 },
    /// Zero width or height.
    InvalidGeometry { width: usize, height: usize },
    /// The caller's bytes-per-element does not match the
    /// format's first plane.
    BytesPerElementMismatch {
        pixel_format: u32,
        expected: usize,
        got: usize,
    },
    /// A caller layout named a different number of planes
    /// than the format has.
    CallerPlaneCountMismatch { expected: usize, got: usize },
    /// A caller bytes-per-row cannot hold one visible row.
    BytesPerRowTooSmall {
        index: usize,
        minimum: usize,
        got: usize,
    },
    /// A caller plane's extended range
    /// `[base, base + size)` does not cover the visible
    /// range `[offset, offset + min_extent)`.
    PlaneLayoutNotCovering {
        index: usize,
        base: Option<usize>,
        offset: usize,
        size: usize,
        min_extent: usize,
    },
    /// A caller plane reaches past `alloc_size`: either its
    /// extended range ends beyond it, or (single-plane) its
    /// visible range does.
    PlaneExceedsAllocSize {
        index: usize,
        end: usize,
        alloc_size: usize,
    },
    /// Two caller planes' extended ranges overlap. Checked
    /// over `[base, base + size)`, borders included, not
    /// just the visible ranges.
    PlanesOverlap { first: usize, second: usize },
    /// Direct present of a surface whose visible pixel
    /// (0, 0) is not at offset 0.
    PresentOffsetNonZero { offset: usize },
    /// The geometry's byte size overflows `usize`.
    Overflow {
        width: usize,
        height: usize,
        bytes_per_element: usize,
    },
}

impl IOSurfaceAllocError {
    /// True for the lossless refusal: the one a caller
    /// answers by retrying the same geometry in a linear
    /// format.
    pub fn is_lossless_refusal(&self) -> bool {
        matches!(self, Self::LosslessUnsupported { .. })
    }

    /// The `IOReturn` a user-client caller surfaces for
    /// this refusal.
    pub fn io_return(&self) -> i32 {
        match self {
            Self::LosslessUnsupported { .. } | Self::UnknownFormat { .. } => IO_RETURN_UNSUPPORTED,
            Self::InvalidGeometry { .. }
            | Self::BytesPerElementMismatch { .. }
            | Self::CallerPlaneCountMismatch { .. }
            | Self::BytesPerRowTooSmall { .. }
            | Self::PlaneLayoutNotCovering { .. }
            | Self::PlaneExceedsAllocSize { .. }
            | Self::PlanesOverlap { .. }
            | Self::PresentOffsetNonZero { .. } => IO_RETURN_BAD_ARGUMENT,
            Self::Overflow { .. } => IO_RETURN_NO_MEMORY,
        }
    }
}

impl std::fmt::Display for IOSurfaceAllocError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LosslessUnsupported { pixel_format } => write!(
                f,
                "lossless IOSurface format {:#010x} is not supported; retry with a linear format",
                pixel_format
            ),
            Self::UnknownFormat { pixel_format } => {
                write!(f, "unknown IOSurface format {:#010x}", pixel_format)
            }
            Self::InvalidGeometry { width, height } => {
                write!(f, "invalid IOSurface geometry {}x{}", width, height)
            }
            Self::BytesPerElementMismatch {
                pixel_format,
                expected,
                got,
            } => write!(
                f,
                "IOSurface format {:#010x} takes {} bytes per element, got {}",
                pixel_format, expected, got
            ),
            Self::CallerPlaneCountMismatch { expected, got } => write!(
                f,
                "IOSurface caller layout names {} planes, format has {}",
                got, expected
            ),
            Self::BytesPerRowTooSmall {
                index,
                minimum,
                got,
            } => write!(
                f,
                "IOSurface plane {} bytes per row {} is below the {} a visible row needs",
                index, got, minimum
            ),
            Self::PlaneLayoutNotCovering {
                index,
                base,
                offset,
                size,
                min_extent,
            } => write!(
                f,
                "IOSurface plane {} extended range from base {:?} of {} bytes does not cover visible offset {} plus {} bytes",
                index, base, size, offset, min_extent
            ),
            Self::PlaneExceedsAllocSize {
                index,
                end,
                alloc_size,
            } => write!(
                f,
                "IOSurface plane {} ends at {}, past alloc size {}",
                index, end, alloc_size
            ),
            Self::PlanesOverlap { first, second } => write!(
                f,
                "IOSurface planes {} and {} extended ranges overlap",
                first, second
            ),
            Self::PresentOffsetNonZero { offset } => write!(
                f,
                "IOSurface present requires visible offset 0, got {}",
                offset
            ),
            Self::Overflow {
                width,
                height,
                bytes_per_element,
            } => write!(
                f,
                "IOSurface geometry {}x{} at {} bytes per element overflows",
                width, height, bytes_per_element
            ),
        }
    }
}

impl std::error::Error for IOSurfaceAllocError {}

/// Plane geometry of a linear format as
/// (width, height, bytes-per-element) per plane. `420v`
/// and `x420` carry full-resolution luma and
/// half-resolution chroma (rounded up), with the
/// bytes-per-texel metal-compat's `BiplanarFormat` gives
/// them (R8/RG8 and R16/RG16). `RGhA` is one 8-byte
/// half-float plane, `w30r` one packed 4-byte plane, and
/// `b3a8` that packed plane plus a full-resolution 8-bit
/// alpha plane.
fn iosurface_plane_specs(
    pixel_format: u32,
    width: usize,
    height: usize,
) -> Vec<(usize, usize, usize)> {
    match pixel_format {
        IOSURFACE_FORMAT_BGRA | IOSURFACE_FORMAT_RGBA | IOSURFACE_FORMAT_W30R => {
            vec![(width, height, 4)]
        }
        IOSURFACE_FORMAT_RGHA => vec![(width, height, 8)],
        IOSURFACE_FORMAT_B3A8 => vec![(width, height, 4), (width, height, 1)],
        IOSURFACE_FORMAT_420V => vec![
            (width, height, 1),
            (width.div_ceil(2), height.div_ceil(2), 2),
        ],
        IOSURFACE_FORMAT_X420 => vec![
            (width, height, 2),
            (width.div_ceil(2), height.div_ceil(2), 4),
        ],
        _ => Vec::new(),
    }
}

/// Allocate a surface of `width`×`height` in
/// `pixel_format`. `bytes_per_element` is the first
/// plane's bytes per element and must match the format.
///
/// The format is classified first, before geometry is
/// considered. A lossless format with a known linear
/// equivalent (see
/// [`iosurface_lossless_linear_equivalent`]) is served as
/// that equivalent: the allocation reports the linear
/// format and derives plane count, element size, and
/// strides from it alone, stripping whatever compressed
/// tile geometry the caller attached (tile planes, a
/// compressed element size or alloc size), because layout
/// derived from tile geometry produces tiled strides the
/// GPU host refuses. The caller's `bytes_per_element` is
/// therefore normalized, not validated, for those formats.
/// A lossless format with no equivalent is refused with
/// [`IOSurfaceAllocError::LosslessUnsupported`] and an
/// unknown one with
/// [`IOSurfaceAllocError::UnknownFormat`], both before
/// geometry validation, so the refusal lands at the point
/// where the caller can still choose a linear format (and
/// reads as retry-as-linear, not bad argument). A linear
/// allocation carries 64-byte aligned bytes-per-row and
/// plane offsets, computed with the alignment helpers
/// above under checked arithmetic.
/// Shared front half of both allocation forms: classify
/// and normalize the format, refuse zero geometry, and
/// check the caller's bytes-per-element. Returns the
/// effective (linear) format, its plane specs, and the
/// first plane's bytes per element.
fn iosurface_resolve(
    width: usize,
    height: usize,
    pixel_format: u32,
    bytes_per_element: usize,
) -> Result<(u32, Vec<(usize, usize, usize)>, usize), IOSurfaceAllocError> {
    let (effective_format, normalized) = match classify_iosurface_format(pixel_format) {
        IOSurfaceFormatClass::Lossless => {
            match iosurface_lossless_linear_equivalent(pixel_format) {
                Some(linear) => (linear, true),
                None => {
                    return Err(IOSurfaceAllocError::LosslessUnsupported { pixel_format });
                }
            }
        }
        IOSurfaceFormatClass::Unknown => {
            return Err(IOSurfaceAllocError::UnknownFormat { pixel_format });
        }
        IOSurfaceFormatClass::Linear => (pixel_format, false),
    };
    if width == 0 || height == 0 {
        return Err(IOSurfaceAllocError::InvalidGeometry { width, height });
    }
    let specs = iosurface_plane_specs(effective_format, width, height);
    let Some(&(_, _, expected_bpe)) = specs.first() else {
        // Unreachable while classification and the plane
        // table name the same linear set; refuse typed
        // rather than guess geometry if they drift.
        return Err(IOSurfaceAllocError::UnknownFormat {
            pixel_format: effective_format,
        });
    };
    if !normalized && bytes_per_element != expected_bpe {
        return Err(IOSurfaceAllocError::BytesPerElementMismatch {
            pixel_format: effective_format,
            expected: expected_bpe,
            got: bytes_per_element,
        });
    }
    Ok((effective_format, specs, expected_bpe))
}

pub fn iosurface_allocate(
    width: usize,
    height: usize,
    pixel_format: u32,
    bytes_per_element: usize,
) -> Result<IOSurfaceAllocation, IOSurfaceAllocError> {
    let (effective_format, specs, expected_bpe) =
        iosurface_resolve(width, height, pixel_format, bytes_per_element)?;
    let overflow = IOSurfaceAllocError::Overflow {
        width,
        height,
        bytes_per_element: expected_bpe,
    };
    let mut planes = Vec::with_capacity(specs.len());
    let mut offset = 0usize;
    for (index, (plane_width, plane_height, plane_bpe)) in specs.into_iter().enumerate() {
        // Prove the alignment helpers cannot overflow before
        // calling them: both add the 63 mask internally.
        let raw_row = plane_width.checked_mul(plane_bpe).ok_or(overflow)?;
        raw_row.checked_add(IOSURFACE_ALIGN_MASK).ok_or(overflow)?;
        offset.checked_add(IOSURFACE_ALIGN_MASK).ok_or(overflow)?;
        let bytes_per_row = iosurface_bytes_per_row(plane_width, plane_bpe);
        let size = bytes_per_row.checked_mul(plane_height).ok_or(overflow)?;
        let plane_offset = iosurface_plane_offset(offset);
        let end = plane_offset.checked_add(size).ok_or(overflow)?;
        planes.push(IOSurfacePlane {
            index,
            width: plane_width,
            height: plane_height,
            bytes_per_element: plane_bpe,
            bytes_per_row,
            base: None,
            offset: plane_offset,
            size,
        });
        offset = end;
    }
    Ok(IOSurfaceAllocation {
        width,
        height,
        // The reported format is the linear one actually
        // backed, never the lossless code requested.
        pixel_format: effective_format,
        planes,
        total_size: offset,
    })
}

/// One plane of a caller-supplied layout, as CoreVideo
/// describes an extended-border surface: `base` is
/// `IOSurfacePlaneBase`, the start of the plane's extended
/// backing (`None` when the caller supplied no base;
/// `Some(0)` is an explicit zero and is kept distinct);
/// `offset` is `IOSurfacePlaneOffset`, where visible pixel
/// (0, 0) sits; `size` is `IOSurfacePlaneSize`, the full
/// extended plane measured from the base, borders
/// included. `bytes_per_row` is the caller's stride when
/// it differs from the derived aligned stride (border
/// columns widen it); `None` derives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IOSurfaceCallerPlaneLayout {
    pub base: Option<usize>,
    pub offset: usize,
    pub size: usize,
    pub bytes_per_row: Option<usize>,
}

/// A caller-supplied surface layout: one entry per plane
/// of the format, plus `alloc_size`, the size of the whole
/// backing allocation the planes live in. A single-plane
/// extended surface carries its top-level `IOSurfaceOffset`
/// as plane 0's `offset` with no base.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IOSurfaceCallerLayout {
    pub planes: Vec<IOSurfaceCallerPlaneLayout>,
    pub alloc_size: usize,
}

/// Allocate a surface in a caller-supplied layout instead
/// of deriving one from width and height. 10-bit HEVC
/// VideoToolbox allocates `x420` buffers with extended
/// motion-compensation borders around the visible pixels;
/// deriving layout from geometry alone places the planes
/// as if the borders were visible pixels, which overruns
/// `alloc_size` and trips false plane-overlap refusals, so
/// those creates fail. Here the caller's ranges are taken
/// as given and validated:
///
/// - each plane's extended range `[base, base + size)`
///   covers its visible range
///   `[offset, offset + min_extent)`, where `min_extent`
///   is the smallest backing the visible rows need at the
///   plane's stride (full rows but the last, which needs
///   only its visible bytes). An absent base defaults to
///   `offset`; an explicit `Some(0)` anchors at 0, so the
///   same `offset`/`size` pair can pass with no base and
///   fail with an explicit zero;
/// - no plane's extended range ends past `alloc_size`,
///   and a single-plane surface's visible range satisfies
///   `offset + min_extent <= alloc_size`;
/// - planes' extended ranges do not overlap each other,
///   borders included; merely adjacent ranges are fine.
///
/// Format classification, lossless normalization, geometry
/// and bytes-per-element checks match
/// [`iosurface_allocate`]. The allocation reports the
/// caller's base, offset, size and stride per plane and
/// `alloc_size` as its total size.
pub fn iosurface_allocate_with_caller_layout(
    width: usize,
    height: usize,
    pixel_format: u32,
    bytes_per_element: usize,
    layout: &IOSurfaceCallerLayout,
) -> Result<IOSurfaceAllocation, IOSurfaceAllocError> {
    let (effective_format, specs, expected_bpe) =
        iosurface_resolve(width, height, pixel_format, bytes_per_element)?;
    if layout.planes.len() != specs.len() {
        return Err(IOSurfaceAllocError::CallerPlaneCountMismatch {
            expected: specs.len(),
            got: layout.planes.len(),
        });
    }
    let overflow = IOSurfaceAllocError::Overflow {
        width,
        height,
        bytes_per_element: expected_bpe,
    };
    let single_plane = specs.len() == 1;
    let mut planes = Vec::with_capacity(specs.len());
    for (index, ((plane_width, plane_height, plane_bpe), caller)) in
        specs.into_iter().zip(layout.planes.iter()).enumerate()
    {
        let raw_row = plane_width.checked_mul(plane_bpe).ok_or(overflow)?;
        let bytes_per_row = match caller.bytes_per_row {
            Some(got) => {
                if got < raw_row {
                    return Err(IOSurfaceAllocError::BytesPerRowTooSmall {
                        index,
                        minimum: raw_row,
                        got,
                    });
                }
                got
            }
            None => {
                raw_row.checked_add(IOSURFACE_ALIGN_MASK).ok_or(overflow)?;
                iosurface_bytes_per_row(plane_width, plane_bpe)
            }
        };
        // Visible rows at this stride: every row but the
        // last spans the full stride, the last needs only
        // its visible bytes.
        let min_extent = bytes_per_row
            .checked_mul(plane_height - 1)
            .and_then(|rows| rows.checked_add(raw_row))
            .ok_or(overflow)?;
        let visible_end = caller.offset.checked_add(min_extent).ok_or(overflow)?;
        if single_plane && visible_end > layout.alloc_size {
            return Err(IOSurfaceAllocError::PlaneExceedsAllocSize {
                index,
                end: visible_end,
                alloc_size: layout.alloc_size,
            });
        }
        let effective_base = caller.base.unwrap_or(caller.offset);
        let extended_end = effective_base.checked_add(caller.size).ok_or(overflow)?;
        if effective_base > caller.offset || visible_end > extended_end {
            return Err(IOSurfaceAllocError::PlaneLayoutNotCovering {
                index,
                base: caller.base,
                offset: caller.offset,
                size: caller.size,
                min_extent,
            });
        }
        if extended_end > layout.alloc_size {
            return Err(IOSurfaceAllocError::PlaneExceedsAllocSize {
                index,
                end: extended_end,
                alloc_size: layout.alloc_size,
            });
        }
        planes.push(IOSurfacePlane {
            index,
            width: plane_width,
            height: plane_height,
            bytes_per_element: plane_bpe,
            bytes_per_row,
            base: caller.base,
            offset: caller.offset,
            size: caller.size,
        });
    }
    for first in 0..planes.len() {
        for second in first + 1..planes.len() {
            let a = &planes[first];
            let b = &planes[second];
            let a_end = a.effective_base() + a.size;
            let b_end = b.effective_base() + b.size;
            if a.effective_base() < b_end && b.effective_base() < a_end {
                return Err(IOSurfaceAllocError::PlanesOverlap { first, second });
            }
        }
    }
    Ok(IOSurfaceAllocation {
        width,
        height,
        pixel_format: effective_format,
        planes,
        total_size: layout.alloc_size,
    })
}

/// One registered device: name, IOKit class, string properties,
/// and its place in the tree.
#[derive(Debug, Clone)]
pub struct IOService {
    pub name: String,
    pub class_name: String,
    pub properties: HashMap<String, String>,
    pub parent: Option<String>,
    pub children: Vec<String>,
}

impl IOService {
    pub fn new(name: &str, class_name: &str) -> Self {
        Self {
            name: name.to_string(),
            class_name: class_name.to_string(),
            properties: HashMap::new(),
            parent: None,
            children: Vec::new(),
        }
    }

    pub fn set_property(&mut self, key: &str, value: &str) {
        self.properties.insert(key.to_string(), value.to_string());
    }

    pub fn property(&self, key: &str) -> Option<&str> {
        self.properties.get(key).map(|s| s.as_str())
    }
}

/// The registry: services by name, in registration order.
#[derive(Debug, Default)]
pub struct IORegistry {
    services: HashMap<String, IOService>,
    order: Vec<String>,
}

impl IORegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a service. Registering the same name twice
    /// replaces the first entry but keeps its position.
    pub fn register(&mut self, service: IOService) {
        if !self.services.contains_key(&service.name) {
            self.order.push(service.name.clone());
        }
        self.services.insert(service.name.clone(), service);
    }

    /// Register a service as a child of an existing parent.
    /// Returns false when the parent is not registered.
    pub fn register_child(&mut self, parent: &str, mut service: IOService) -> bool {
        if !self.services.contains_key(parent) {
            return false;
        }
        service.parent = Some(parent.to_string());
        let name = service.name.clone();
        self.register(service);
        if let Some(p) = self.services.get_mut(parent) {
            if !p.children.contains(&name) {
                p.children.push(name);
            }
        }
        true
    }

    /// Look a service up by name.
    pub fn find_service(&self, name: &str) -> Option<&IOService> {
        self.services.get(name)
    }

    /// Mutable lookup by name.
    pub fn find_service_mut(&mut self, name: &str) -> Option<&mut IOService> {
        self.services.get_mut(name)
    }

    /// Every service whose IOKit class matches, in
    /// registration order.
    pub fn find_by_class(&self, class_name: &str) -> Vec<&IOService> {
        self.order
            .iter()
            .filter_map(|name| self.services.get(name))
            .filter(|s| s.class_name == class_name)
            .collect()
    }

    /// The children of a service, in registration order.
    pub fn children_of(&self, name: &str) -> Vec<&IOService> {
        let Some(service) = self.services.get(name) else {
            return Vec::new();
        };
        service
            .children
            .iter()
            .filter_map(|child| self.services.get(child))
            .collect()
    }

    /// Remove a service and detach it from its parent. Its
    /// children stay registered, orphaned.
    pub fn remove(&mut self, name: &str) -> Option<IOService> {
        let removed = self.services.remove(name)?;
        self.order.retain(|n| n != name);
        if let Some(parent) = removed.parent.as_deref() {
            if let Some(p) = self.services.get_mut(parent) {
                p.children.retain(|c| c != name);
            }
        }
        Some(removed)
    }

    /// How many services are registered.
    pub fn service_count(&self) -> usize {
        self.services.len()
    }

    /// Service names in registration order.
    pub fn service_names(&self) -> &[String] {
        &self.order
    }

    /// The published network stack service, when present.
    pub fn network_stack(&self) -> Option<&IOService> {
        self.find_by_class(IO_NETWORK_STACK_CLASS).into_iter().next()
    }

    /// Publish `IONetworkStack` under `IOResources`, the shape
    /// the kernel publishes at boot so InterfaceNamer can name
    /// interfaces at once. Skipped (returns false) when the
    /// registry already holds a network stack.
    pub fn publish_network_stack(&mut self) -> bool {
        if self.network_stack().is_some() {
            return false;
        }
        if self.find_service(IO_RESOURCES_CLASS).is_none() {
            self.register(IOService::new(IO_RESOURCES_CLASS, IO_RESOURCES_CLASS));
        }
        let mut stack = IOService::new(IO_NETWORK_STACK_CLASS, IO_NETWORK_STACK_CLASS);
        stack.set_property("IOUserClientClass", IO_NETWORK_STACK_USER_CLIENT);
        stack.set_property("IOProviderClass", IO_RESOURCES_CLASS);
        self.register_child(IO_RESOURCES_CLASS, stack)
    }

    /// The published SMC keys endpoint, when present.
    pub fn smc_endpoint(&self) -> Option<&IOService> {
        self.find_by_class(APPLE_SMC_KEYS_ENDPOINT_CLASS)
            .into_iter()
            .next()
    }

    /// Whether any registered service conforms to
    /// `AppleSMC` — in this registry's terms, carries the
    /// class name `AppleSMC` or `AppleSMCKeysEndpoint`.
    pub fn has_smc_service(&self) -> bool {
        !self.find_by_class(APPLE_SMC_CLASS).is_empty() || self.smc_endpoint().is_some()
    }

    /// Publish `AppleSMCKeysEndpoint` under `IOResources`,
    /// the shape the kernel publishes at boot so SMC
    /// clients find the service libSMC matches. Skipped
    /// (returns false) when a service conforming to
    /// `AppleSMC` is already registered.
    pub fn publish_smc_endpoint(&mut self) -> bool {
        if self.has_smc_service() {
            return false;
        }
        if self.find_service(IO_RESOURCES_CLASS).is_none() {
            self.register(IOService::new(IO_RESOURCES_CLASS, IO_RESOURCES_CLASS));
        }
        let mut endpoint =
            IOService::new(APPLE_SMC_KEYS_ENDPOINT_CLASS, APPLE_SMC_KEYS_ENDPOINT_CLASS);
        endpoint.set_property("IOClass", APPLE_SMC_KEYS_ENDPOINT_CLASS);
        endpoint.set_property("IOProviderClass", IO_RESOURCES_CLASS);
        endpoint.set_property("IOUserClientClass", APPLE_SMC_USER_CLIENT);
        self.register_child(IO_RESOURCES_CLASS, endpoint)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry_with_devices() -> IORegistry {
        let mut reg = IORegistry::new();
        let mut root = IOService::new("Root", "IORegistryEntry");
        root.set_property("model", "iPhone15,3");
        reg.register(root);
        let mut pe = IOService::new("AppleARMPE", "IOPlatformExpertDevice");
        pe.set_property("platform-name", "t8112");
        reg.register_child("Root", pe);
        for i in 0..3 {
            let mut dev = IOService::new(&format!("display-{i}"), "IODisplay");
            dev.set_property("width", "1179");
            reg.register_child("AppleARMPE", dev);
        }
        reg
    }

    #[test]
    fn find_by_name_and_class() {
        let reg = registry_with_devices();
        assert_eq!(reg.service_count(), 5);
        let pe = reg.find_service("AppleARMPE").unwrap();
        assert_eq!(pe.class_name, "IOPlatformExpertDevice");
        assert_eq!(pe.property("platform-name"), Some("t8112"));
        assert_eq!(pe.parent.as_deref(), Some("Root"));
        assert!(reg.find_service("Missing").is_none());
        let displays = reg.find_by_class("IODisplay");
        assert_eq!(displays.len(), 3);
        assert_eq!(displays[0].name, "display-0");
        assert!(reg.find_by_class("IONetwork").is_empty());
    }

    #[test]
    fn children_attach_to_parents() {
        let reg = registry_with_devices();
        let children = reg.children_of("AppleARMPE");
        assert_eq!(children.len(), 3);
        assert_eq!(children[2].name, "display-2");
        let root_children = reg.children_of("Root");
        assert_eq!(root_children.len(), 1);
        assert_eq!(root_children[0].name, "AppleARMPE");
        assert!(reg.children_of("Missing").is_empty());
    }

    #[test]
    fn child_of_unknown_parent_is_rejected() {
        let mut reg = IORegistry::new();
        let dev = IOService::new("orphan", "IODisplay");
        assert!(!reg.register_child("Missing", dev));
        assert_eq!(reg.service_count(), 0);
    }

    #[test]
    fn remove_detaches_from_parent() {
        let mut reg = registry_with_devices();
        let removed = reg.remove("display-1").unwrap();
        assert_eq!(removed.name, "display-1");
        assert_eq!(reg.service_count(), 4);
        let pe = reg.find_service("AppleARMPE").unwrap();
        assert_eq!(pe.children, vec!["display-0", "display-2"]);
        assert!(reg.remove("display-1").is_none());
        // Re-registering a removed name appends it at the end.
        reg.register(IOService::new("display-1", "IODisplay"));
        assert_eq!(reg.service_count(), 5);
        assert_eq!(reg.service_names()[4], "display-1");
    }

    #[test]
    fn probe_network_stack_publishes_once_under_ioresources() {
        // Probe gate (verify/network-stack): IONetworkStack is
        // in the registry with provider IOResources and user
        // client IONetworkStackUserClient, and a second publish
        // is skipped.
        let mut reg = IORegistry::new();
        assert!(reg.network_stack().is_none());
        assert!(reg.publish_network_stack());
        let stack = reg.network_stack().unwrap();
        assert_eq!(stack.class_name, "IONetworkStack");
        assert_eq!(stack.parent.as_deref(), Some("IOResources"));
        assert_eq!(
            stack.property("IOUserClientClass"),
            Some("IONetworkStackUserClient")
        );
        assert_eq!(stack.property("IOProviderClass"), Some("IOResources"));
        assert_eq!(reg.children_of("IOResources").len(), 1);
        let count = reg.service_count();
        assert!(!reg.publish_network_stack());
        assert_eq!(reg.service_count(), count);
        assert_eq!(reg.find_by_class("IONetworkStack").len(), 1);
    }

    fn smc_block(command: u8, index: u32) -> Vec<u8> {
        let mut block = vec![0xa5u8; SMC_PARAM_BLOCK_LEN];
        block[SMC_COMMAND_OFFSET] = command;
        block[SMC_INDEX_OFFSET..SMC_INDEX_OFFSET + 4].copy_from_slice(&index.to_le_bytes());
        block
    }

    #[test]
    fn probe_smc_endpoint_publishes_once_under_ioresources() {
        // Probe gate (verify/smc-endpoint): the endpoint is
        // in the registry under IOResources with IOClass,
        // IOProviderClass, and IOUserClientClass set, and a
        // second publish is skipped.
        let mut reg = IORegistry::new();
        assert!(reg.smc_endpoint().is_none());
        assert!(reg.publish_smc_endpoint());
        let endpoint = reg.smc_endpoint().unwrap();
        assert_eq!(endpoint.class_name, "AppleSMCKeysEndpoint");
        assert_eq!(endpoint.parent.as_deref(), Some("IOResources"));
        assert_eq!(endpoint.property("IOClass"), Some("AppleSMCKeysEndpoint"));
        assert_eq!(endpoint.property("IOProviderClass"), Some("IOResources"));
        assert_eq!(
            endpoint.property("IOUserClientClass"),
            Some("AppleSMCClient")
        );
        assert_eq!(reg.children_of("IOResources").len(), 1);
        let count = reg.service_count();
        assert!(!reg.publish_smc_endpoint());
        assert_eq!(reg.service_count(), count);
        assert_eq!(reg.find_by_class("AppleSMCKeysEndpoint").len(), 1);
    }

    #[test]
    fn probe_smc_endpoint_skipped_when_apple_smc_exists() {
        // Probe gate (verify/smc-endpoint): publishing is
        // skipped when a service conforming to AppleSMC is
        // already registered.
        let mut reg = IORegistry::new();
        reg.register(IOService::new("smc", "AppleSMC"));
        assert!(!reg.publish_smc_endpoint());
        assert!(reg.smc_endpoint().is_none());
        assert_eq!(reg.service_count(), 1);
    }

    #[test]
    fn probe_smc_index_walk_terminates_at_first_index() {
        // Probe gate (verify/smc-endpoint): a
        // GetKeyFromIndex walk from index 0 stops at the
        // first index with kSMCKeyIndexRangeError (0xb8),
        // so PerfPowerServices-style walks terminate.
        let mut client = SmcClient::new();
        client.call(SMC_SELECTOR_OPEN, &[], 0).unwrap();
        assert!(client.is_open());
        let mut walked = 0u32;
        loop {
            let reply = client
                .call(
                    SMC_SELECTOR_COMMAND,
                    &smc_block(SMC_CMD_GET_KEY_FROM_INDEX, walked),
                    SMC_PARAM_BLOCK_LEN,
                )
                .unwrap();
            walked += 1;
            if reply[SMC_RESULT_OFFSET] == SMC_KEY_INDEX_RANGE_ERROR {
                break;
            }
            assert!(walked < 1000, "index walk did not terminate");
        }
        assert_eq!(walked, 1);
    }

    #[test]
    fn probe_smc_keyed_command_answers_not_found() {
        // Probe gate (verify/smc-endpoint): a keyed command
        // (read key bytes, command 5) names a key the
        // endpoint does not have and answers
        // kSMCKeyNotFound (0x84).
        let mut client = SmcClient::new();
        let reply = client
            .call(SMC_SELECTOR_COMMAND, &smc_block(5, 0), SMC_PARAM_BLOCK_LEN)
            .unwrap();
        assert_eq!(reply[SMC_RESULT_OFFSET], SMC_KEY_NOT_FOUND);
    }

    #[test]
    fn probe_smc_selector_and_block_refusals() {
        // Probe gate (verify/smc-endpoint): selector above
        // 2 is kIOReturnUnsupported; a block shorter than
        // 0xa8 in or out is kIOReturnBadArgument.
        let mut client = SmcClient::new();
        assert_eq!(
            client.call(3, &smc_block(8, 0), SMC_PARAM_BLOCK_LEN),
            Err(KIO_RETURN_UNSUPPORTED)
        );
        let short = vec![0u8; SMC_PARAM_BLOCK_LEN - 1];
        assert_eq!(
            client.call(SMC_SELECTOR_COMMAND, &short, SMC_PARAM_BLOCK_LEN),
            Err(KIO_RETURN_BAD_ARGUMENT)
        );
        assert_eq!(
            client.call(
                SMC_SELECTOR_COMMAND,
                &smc_block(8, 0),
                SMC_PARAM_BLOCK_LEN - 1
            ),
            Err(KIO_RETURN_BAD_ARGUMENT)
        );
    }

    #[test]
    fn probe_smc_reply_is_full_block_preserved() {
        // Probe gate (verify/smc-endpoint): the reply is
        // the full 0xa8-byte block with every byte but the
        // result preserved.
        let mut client = SmcClient::new();
        let input = smc_block(SMC_CMD_GET_KEY_FROM_INDEX, 7);
        let reply = client
            .call(SMC_SELECTOR_COMMAND, &input, SMC_PARAM_BLOCK_LEN)
            .unwrap();
        assert_eq!(reply.len(), SMC_PARAM_BLOCK_LEN);
        assert_eq!(reply[SMC_RESULT_OFFSET], SMC_KEY_INDEX_RANGE_ERROR);
        for (i, (got, want)) in reply.iter().zip(input.iter()).enumerate() {
            if i != SMC_RESULT_OFFSET {
                assert_eq!(got, want, "byte {i} changed");
            }
        }
        client.call(SMC_SELECTOR_CLOSE, &[], 0).unwrap();
        assert!(!client.is_open());
    }

    #[test]
    fn probe_iosurface_stride_alignment_is_64() {
        // Probe gate (verify/mach-notify): IOSurface
        // answers 64-byte masks for plane offset and
        // bytes-per-row, so aligned strides and offsets
        // are multiples of 64.
        assert_eq!(iosurface_property_alignment(), (63, 63));
        for width in [1usize, 3, 17, 100, 333, 1920] {
            for bpe in [1usize, 2, 4, 8] {
                assert_eq!(iosurface_bytes_per_row(width, bpe) % 64, 0);
                assert!(iosurface_bytes_per_row(width, bpe) >= width * bpe);
            }
        }
        assert_eq!(iosurface_plane_offset(1), 64);
        assert_eq!(iosurface_plane_offset(4096), 4096);
        assert_eq!(iosurface_align_property(65, 63), 128);
    }

    #[test]
    fn probe_iosurface_lossless_mapped_allocates_linear() {
        // Probe gate (verify/lossless-iosurface): each
        // lossless format with a known linear equivalent
        // allocates as that equivalent and reports the
        // linear format, with linear plane geometry and
        // 64-byte aligned strides. Callers that ask first
        // and give up on refusal never retry linear, so
        // the surface must succeed here.
        let cases = [
            (
                IOSURFACE_FORMAT_LOSSLESS_BGA,
                IOSURFACE_FORMAT_BGRA,
                100usize,
                50usize,
                4usize,
                1usize,
                448usize,
            ),
            (
                IOSURFACE_FORMAT_LOSSLESS_RHA,
                IOSURFACE_FORMAT_RGHA,
                256,
                256,
                8,
                1,
                2048,
            ),
            // WebKit's shape at a realistic size.
            (
                IOSURFACE_FORMAT_LOSSLESS_W3R,
                IOSURFACE_FORMAT_W30R,
                1488,
                2266,
                4,
                1,
                5952,
            ),
            (
                IOSURFACE_FORMAT_LOSSLESS_B38,
                IOSURFACE_FORMAT_B3A8,
                640,
                480,
                4,
                2,
                2560,
            ),
        ];
        for (lossless, linear, width, height, bpe, planes, stride) in cases {
            assert_eq!(
                classify_iosurface_format(lossless),
                IOSurfaceFormatClass::Lossless
            );
            assert_eq!(iosurface_lossless_linear_equivalent(lossless), Some(linear));
            let surface = iosurface_allocate(width, height, lossless, bpe).unwrap();
            assert_eq!(surface.pixel_format, linear);
            assert_eq!((surface.width, surface.height), (width, height));
            assert_eq!(surface.plane_count(), planes);
            assert_eq!(surface.bytes_per_row(), stride);
            assert_eq!(surface.plane(0).unwrap().bytes_per_element, bpe);
            for plane in &surface.planes {
                assert_eq!(plane.bytes_per_row % 64, 0);
                assert_eq!(plane.offset % 64, 0);
                assert_eq!(
                    plane.bytes_per_row,
                    iosurface_bytes_per_row(plane.width, plane.bytes_per_element)
                );
            }
            // Identical to allocating the linear format
            // directly.
            assert_eq!(
                surface,
                iosurface_allocate(width, height, linear, bpe).unwrap()
            );
        }
        // &w3r total at 1488x2266, and &b38's alpha plane:
        // full-resolution 8-bit, after the packed plane.
        let surface = iosurface_allocate(1488, 2266, IOSURFACE_FORMAT_LOSSLESS_W3R, 4).unwrap();
        assert_eq!(surface.total_size, 5952 * 2266);
        let surface = iosurface_allocate(640, 480, IOSURFACE_FORMAT_LOSSLESS_B38, 4).unwrap();
        let alpha = surface.plane(1).unwrap();
        assert_eq!(
            (alpha.width, alpha.height, alpha.bytes_per_element),
            (640, 480, 1)
        );
        assert_eq!(alpha.bytes_per_row, 640);
        assert_eq!(alpha.offset, 2560 * 480);
        assert_eq!(surface.total_size, 2560 * 480 + 640 * 480);
    }

    #[test]
    fn probe_iosurface_lossless_tile_geometry_stripped() {
        // Probe gate (verify/lossless-iosurface): the
        // compressed tile geometry a guest attaches (here
        // a 16-byte tile element size in place of the
        // linear one) is stripped, not validated or
        // derived from: layout comes from the linear
        // equivalent alone, so no tiled stride appears
        // and plane count is the linear one.
        let surface = iosurface_allocate(1488, 2266, IOSURFACE_FORMAT_LOSSLESS_W3R, 16).unwrap();
        assert_eq!(surface.pixel_format, IOSURFACE_FORMAT_W30R);
        assert_eq!(surface.plane_count(), 1);
        assert_eq!(surface.plane(0).unwrap().bytes_per_element, 4);
        assert_eq!(surface.bytes_per_row(), 5952);
        assert_eq!(
            surface,
            iosurface_allocate(1488, 2266, IOSURFACE_FORMAT_W30R, 4).unwrap()
        );
        let surface = iosurface_allocate(640, 480, IOSURFACE_FORMAT_LOSSLESS_B38, 16).unwrap();
        assert_eq!(surface.plane_count(), 2);
        assert_eq!(
            surface,
            iosurface_allocate(640, 480, IOSURFACE_FORMAT_B3A8, 4).unwrap()
        );
        // A zero element size normalizes the same way.
        assert_eq!(
            iosurface_allocate(100, 50, IOSURFACE_FORMAT_LOSSLESS_BGA, 0).unwrap(),
            iosurface_allocate(100, 50, IOSURFACE_FORMAT_BGRA, 4).unwrap()
        );
    }

    #[test]
    fn probe_iosurface_lossless_unmapped_refused_typed() {
        // Probe gate (verify/lossless-iosurface): an
        // unmapped `&`-led code is still refused with the
        // typed lossless error surfacing
        // kIOReturnUnsupported, before geometry validation,
        // so it reads as retry-as-linear rather than bad
        // argument. This synthetic code exercises the
        // family rule and claims no real format.
        let unlisted = iosurface_fourcc(*b"&zz9");
        assert_eq!(
            classify_iosurface_format(unlisted),
            IOSurfaceFormatClass::Lossless
        );
        assert_eq!(iosurface_lossless_linear_equivalent(unlisted), None);
        for (width, height, bpe) in [(64usize, 64usize, 4usize), (0, 0, 999)] {
            let err = iosurface_allocate(width, height, unlisted, bpe).unwrap_err();
            assert_eq!(
                err,
                IOSurfaceAllocError::LosslessUnsupported {
                    pixel_format: unlisted
                }
            );
            assert!(err.is_lossless_refusal());
            assert_eq!(err.io_return(), IO_RETURN_UNSUPPORTED);
            assert_ne!(err.io_return(), IO_RETURN_BAD_ARGUMENT);
        }
    }

    #[test]
    fn probe_iosurface_unknown_format_refused_distinct() {
        // Probe gate (verify/iosurface-lossless): a format
        // outside the linear set is refused typed, with a
        // refusal distinct from the lossless one, rather
        // than allocated blank.
        for format in [iosurface_fourcc(*b"ZZZZ"), 0] {
            assert_eq!(
                classify_iosurface_format(format),
                IOSurfaceFormatClass::Unknown
            );
            let err = iosurface_allocate(64, 64, format, 4).unwrap_err();
            assert_eq!(
                err,
                IOSurfaceAllocError::UnknownFormat {
                    pixel_format: format
                }
            );
            assert!(!err.is_lossless_refusal());
            assert_eq!(err.io_return(), IO_RETURN_UNSUPPORTED);
        }
    }

    #[test]
    fn probe_iosurface_linear_geometry_aligned() {
        // Probe gate (verify/iosurface-lossless): linear
        // allocations carry 64-byte aligned bytes-per-row
        // and plane offsets, and a total size consistent
        // with the planes.
        let surface = iosurface_allocate(100, 50, IOSURFACE_FORMAT_BGRA, 4).unwrap();
        assert_eq!(surface.plane_count(), 1);
        assert_eq!(surface.bytes_per_row(), 448);
        assert_eq!(surface.plane(0).unwrap().offset, 0);
        assert_eq!(surface.plane(0).unwrap().size, 448 * 50);
        assert_eq!(surface.total_size, 448 * 50);

        let surface = iosurface_allocate(17, 3, IOSURFACE_FORMAT_RGBA, 4).unwrap();
        assert_eq!(surface.bytes_per_row(), 128);
        assert_eq!(surface.total_size, 128 * 3);

        let surface = iosurface_allocate(1920, 1080, IOSURFACE_FORMAT_BGRA, 4).unwrap();
        assert_eq!(surface.bytes_per_row(), 7680);
        assert_eq!(surface.total_size, 7680 * 1080);

        for (width, height) in [(1usize, 1usize), (3, 7), (333, 111), (1024, 768)] {
            for format in [IOSURFACE_FORMAT_BGRA, IOSURFACE_FORMAT_RGBA] {
                let surface = iosurface_allocate(width, height, format, 4).unwrap();
                assert_eq!(surface.width, width);
                assert_eq!(surface.height, height);
                assert_eq!(surface.pixel_format, format);
                let mut expected_total = 0usize;
                for plane in &surface.planes {
                    assert_eq!(plane.bytes_per_row % 64, 0);
                    assert_eq!(plane.offset % 64, 0);
                    assert_eq!(
                        plane.bytes_per_row,
                        iosurface_bytes_per_row(plane.width, plane.bytes_per_element)
                    );
                    assert!(plane.bytes_per_row >= plane.width * plane.bytes_per_element);
                    assert_eq!(plane.size, plane.bytes_per_row * plane.height);
                    assert_eq!(plane.offset, iosurface_plane_offset(expected_total));
                    expected_total = plane.offset + plane.size;
                }
                assert_eq!(surface.total_size, expected_total);
            }
        }
    }

    #[test]
    fn probe_iosurface_biplanar_geometry() {
        // Probe gate (verify/iosurface-lossless): 420v and
        // x420 allocate two planes, full-resolution luma
        // and half-resolution chroma rounded up, each
        // 64-byte aligned.
        let surface = iosurface_allocate(640, 480, IOSURFACE_FORMAT_420V, 1).unwrap();
        assert_eq!(surface.plane_count(), 2);
        let luma = surface.plane(0).unwrap();
        assert_eq!(
            (luma.width, luma.height, luma.bytes_per_element),
            (640, 480, 1)
        );
        assert_eq!(luma.bytes_per_row, 640);
        assert_eq!(luma.size, 640 * 480);
        let chroma = surface.plane(1).unwrap();
        assert_eq!(
            (chroma.width, chroma.height, chroma.bytes_per_element),
            (320, 240, 2)
        );
        assert_eq!(chroma.offset, luma.size);
        assert_eq!(chroma.offset % 64, 0);
        assert_eq!(surface.total_size, chroma.offset + chroma.size);

        let surface = iosurface_allocate(641, 481, IOSURFACE_FORMAT_420V, 1).unwrap();
        let chroma = surface.plane(1).unwrap();
        assert_eq!((chroma.width, chroma.height), (321, 241));
        assert_eq!(chroma.bytes_per_row % 64, 0);
        assert_eq!(surface.total_size, chroma.offset + chroma.size);

        let surface = iosurface_allocate(640, 480, IOSURFACE_FORMAT_X420, 2).unwrap();
        let luma = surface.plane(0).unwrap();
        assert_eq!(luma.bytes_per_element, 2);
        assert_eq!(luma.bytes_per_row, 1280);
        let chroma = surface.plane(1).unwrap();
        assert_eq!(chroma.bytes_per_element, 4);
        assert_eq!(chroma.bytes_per_row, 1280);
        assert_eq!(surface.total_size, 1280 * 480 + 1280 * 240);
    }

    #[test]
    fn probe_iosurface_invalid_geometry_refused() {
        // Probe gate (verify/iosurface-lossless): zero
        // dimensions, a bytes-per-element that does not
        // match the format, and overflowing geometry are
        // refused typed.
        for (width, height) in [(0usize, 64usize), (64, 0), (0, 0)] {
            let err = iosurface_allocate(width, height, IOSURFACE_FORMAT_BGRA, 4).unwrap_err();
            assert_eq!(err, IOSurfaceAllocError::InvalidGeometry { width, height });
            assert_eq!(err.io_return(), IO_RETURN_BAD_ARGUMENT);
        }
        assert_eq!(
            iosurface_allocate(64, 64, IOSURFACE_FORMAT_BGRA, 3).unwrap_err(),
            IOSurfaceAllocError::BytesPerElementMismatch {
                pixel_format: IOSURFACE_FORMAT_BGRA,
                expected: 4,
                got: 3
            }
        );
        assert_eq!(
            iosurface_allocate(64, 64, IOSURFACE_FORMAT_BGRA, 0).unwrap_err(),
            IOSurfaceAllocError::BytesPerElementMismatch {
                pixel_format: IOSURFACE_FORMAT_BGRA,
                expected: 4,
                got: 0
            }
        );
        assert_eq!(
            iosurface_allocate(64, 64, IOSURFACE_FORMAT_420V, 4).unwrap_err(),
            IOSurfaceAllocError::BytesPerElementMismatch {
                pixel_format: IOSURFACE_FORMAT_420V,
                expected: 1,
                got: 4
            }
        );
        // Row width overflows.
        assert!(matches!(
            iosurface_allocate(usize::MAX / 2, 4, IOSURFACE_FORMAT_BGRA, 4),
            Err(IOSurfaceAllocError::Overflow { .. })
        ));
        // Row fits, plane size overflows.
        assert!(matches!(
            iosurface_allocate(1 << 32, 1 << 32, IOSURFACE_FORMAT_BGRA, 4),
            Err(IOSurfaceAllocError::Overflow { .. })
        ));
        // Alignment of the row overflows.
        assert!(matches!(
            iosurface_allocate(usize::MAX, 1, IOSURFACE_FORMAT_420V, 1),
            Err(IOSurfaceAllocError::Overflow { .. })
        ));
        assert_eq!(
            iosurface_allocate(usize::MAX / 2, 4, IOSURFACE_FORMAT_BGRA, 4)
                .unwrap_err()
                .io_return(),
            IO_RETURN_NO_MEMORY
        );
    }

    #[test]
    fn probe_iosurface_lossless_no_retry_needed() {
        // Probe gate (verify/lossless-iosurface): the
        // shapes that used to need a linear retry now
        // allocate on the first ask. SBRendererService's
        // `&RhA` lands as RGhA; WebKit's `&w3r` as w30r.
        // Plain linear allocation is unchanged, including
        // its bytes-per-element validation.
        let surface = iosurface_allocate(256, 256, IOSURFACE_FORMAT_LOSSLESS_RHA, 8).unwrap();
        assert_eq!(surface.pixel_format, IOSURFACE_FORMAT_RGHA);
        assert_eq!(surface.bytes_per_row(), 2048);
        assert_eq!(surface.total_size, 2048 * 256);
        let surface = iosurface_allocate(1280, 720, IOSURFACE_FORMAT_LOSSLESS_W3R, 4).unwrap();
        assert_eq!(surface.pixel_format, IOSURFACE_FORMAT_W30R);
        assert_eq!(surface.plane_count(), 1);
        assert_eq!(surface.bytes_per_row(), 5120);
        let surface = iosurface_allocate(100, 50, IOSURFACE_FORMAT_BGRA, 4).unwrap();
        assert_eq!(surface.pixel_format, IOSURFACE_FORMAT_BGRA);
        assert_eq!(surface.bytes_per_row(), 448);
        assert_eq!(surface.total_size, 448 * 50);
        assert_eq!(
            iosurface_allocate(64, 64, IOSURFACE_FORMAT_BGRA, 16).unwrap_err(),
            IOSurfaceAllocError::BytesPerElementMismatch {
                pixel_format: IOSURFACE_FORMAT_BGRA,
                expected: 4,
                got: 16
            }
        );
    }

    #[test]
    fn probe_iosurface_extended_x420_two_plane() {
        // Probe gate (verify/iosurface-extended-border):
        // 10-bit HEVC x420 with motion-compensation borders.
        // Each plane's base starts its extended backing,
        // offset is visible pixel (0, 0) behind the border,
        // size spans the whole extended plane, and the
        // stride is wider than the visible row. Adjacent
        // extended ranges are not an overlap.
        let (width, height) = (3840usize, 2160usize);
        let luma_bpr = 8192usize;
        let luma_offset = 32 * luma_bpr + 64 * 2;
        let luma_size = luma_bpr * (height + 64);
        let chroma_base = luma_size;
        let chroma_bpr = 8192usize;
        let chroma_offset = chroma_base + 16 * chroma_bpr + 32 * 4;
        let chroma_size = chroma_bpr * (height / 2 + 32);
        let alloc_size = chroma_base + chroma_size;
        let surface = iosurface_allocate_with_caller_layout(
            width,
            height,
            IOSURFACE_FORMAT_X420,
            2,
            &IOSurfaceCallerLayout {
                planes: vec![
                    IOSurfaceCallerPlaneLayout {
                        base: Some(0),
                        offset: luma_offset,
                        size: luma_size,
                        bytes_per_row: Some(luma_bpr),
                    },
                    IOSurfaceCallerPlaneLayout {
                        base: Some(chroma_base),
                        offset: chroma_offset,
                        size: chroma_size,
                        bytes_per_row: Some(chroma_bpr),
                    },
                ],
                alloc_size,
            },
        )
        .unwrap();
        assert_eq!(surface.plane_count(), 2);
        assert_eq!(surface.total_size, alloc_size);
        let luma = surface.plane(0).unwrap();
        assert_eq!(luma.base, Some(0));
        assert!(luma.effective_base() < luma.offset);
        assert_eq!(luma.bytes_per_row, luma_bpr);
        assert_eq!(luma.size, luma_size);
        let chroma = surface.plane(1).unwrap();
        assert_eq!(chroma.base, Some(chroma_base));
        assert!(chroma.effective_base() < chroma.offset);
        assert_eq!(chroma.width, width / 2);
        // Direct present cannot honour the border offset.
        assert_eq!(
            surface.validate_presentable(),
            Err(IOSurfaceAllocError::PresentOffsetNonZero {
                offset: luma_offset
            })
        );
    }

    #[test]
    fn probe_iosurface_extended_single_plane_offset() {
        // Probe gate (verify/iosurface-extended-border): a
        // single-plane extended surface carries a top-level
        // offset and no base; the visible range sits behind
        // it inside alloc_size.
        let derived = iosurface_allocate(100, 50, IOSURFACE_FORMAT_BGRA, 4).unwrap();
        let min_extent = derived.bytes_per_row() * 49 + 100 * 4;
        let offset = 4096usize;
        let layout = |alloc_size| IOSurfaceCallerLayout {
            planes: vec![IOSurfaceCallerPlaneLayout {
                base: None,
                offset,
                size: min_extent,
                bytes_per_row: None,
            }],
            alloc_size,
        };
        let surface = iosurface_allocate_with_caller_layout(
            100,
            50,
            IOSURFACE_FORMAT_BGRA,
            4,
            &layout(offset + min_extent),
        )
        .unwrap();
        assert_eq!(surface.plane(0).unwrap().base, None);
        assert_eq!(surface.plane(0).unwrap().offset, offset);
        assert_eq!(surface.total_size, offset + min_extent);
        // offset + min_extent past alloc_size is refused.
        assert_eq!(
            iosurface_allocate_with_caller_layout(
                100,
                50,
                IOSURFACE_FORMAT_BGRA,
                4,
                &layout(offset + min_extent - 1),
            ),
            Err(IOSurfaceAllocError::PlaneExceedsAllocSize {
                index: 0,
                end: offset + min_extent,
                alloc_size: offset + min_extent - 1,
            })
        );
        // Present requires offset 0; the derived surface
        // qualifies, the extended one does not.
        assert_eq!(derived.validate_presentable(), Ok(()));
        assert_eq!(
            surface.validate_presentable(),
            Err(IOSurfaceAllocError::PresentOffsetNonZero { offset })
        );
    }

    #[test]
    fn probe_iosurface_extended_explicit_zero_base_distinct() {
        // Probe gate (verify/iosurface-extended-border): an
        // explicit zero base anchors the extended range at
        // 0, so size must cover offset + min_extent; with
        // no base the range starts at the offset and the
        // same size covers. The stored base keeps the two
        // apart.
        let derived = iosurface_allocate(100, 50, IOSURFACE_FORMAT_BGRA, 4).unwrap();
        let min_extent = derived.bytes_per_row() * 49 + 100 * 4;
        let offset = 4096usize;
        let layout = |base, size, alloc_size| IOSurfaceCallerLayout {
            planes: vec![IOSurfaceCallerPlaneLayout {
                base,
                offset,
                size,
                bytes_per_row: None,
            }],
            alloc_size,
        };
        assert!(iosurface_allocate_with_caller_layout(
            100,
            50,
            IOSURFACE_FORMAT_BGRA,
            4,
            &layout(None, min_extent, offset + min_extent),
        )
        .is_ok());
        assert_eq!(
            iosurface_allocate_with_caller_layout(
                100,
                50,
                IOSURFACE_FORMAT_BGRA,
                4,
                &layout(Some(0), min_extent, offset + min_extent),
            ),
            Err(IOSurfaceAllocError::PlaneLayoutNotCovering {
                index: 0,
                base: Some(0),
                offset,
                size: min_extent,
                min_extent,
            })
        );
        let surface = iosurface_allocate_with_caller_layout(
            100,
            50,
            IOSURFACE_FORMAT_BGRA,
            4,
            &layout(Some(0), offset + min_extent, offset + min_extent),
        )
        .unwrap();
        assert_eq!(surface.plane(0).unwrap().base, Some(0));
    }

    #[test]
    fn probe_iosurface_extended_overlap_over_extended_ranges() {
        // Probe gate (verify/iosurface-extended-border):
        // overlap is judged over the extended ranges,
        // borders included. Here the visible ranges are
        // disjoint but plane 1's border starts inside
        // plane 0's extended tail.
        let (width, height) = (640usize, 480usize);
        let luma_bpr = iosurface_bytes_per_row(width, 2);
        let luma_min = luma_bpr * (height - 1) + width * 2;
        let luma_size = luma_min + 8192;
        let chroma_bpr = iosurface_bytes_per_row(width / 2, 4);
        let chroma_min = chroma_bpr * (height / 2 - 1) + (width / 2) * 4;
        let chroma_base = luma_min + 4096;
        let chroma_offset = luma_size + 4096;
        let chroma_size = chroma_offset - chroma_base + chroma_min;
        let layout = IOSurfaceCallerLayout {
            planes: vec![
                IOSurfaceCallerPlaneLayout {
                    base: Some(0),
                    offset: 0,
                    size: luma_size,
                    bytes_per_row: None,
                },
                IOSurfaceCallerPlaneLayout {
                    base: Some(chroma_base),
                    offset: chroma_offset,
                    size: chroma_size,
                    bytes_per_row: None,
                },
            ],
            alloc_size: chroma_base + chroma_size,
        };
        assert_eq!(
            iosurface_allocate_with_caller_layout(width, height, IOSURFACE_FORMAT_X420, 2, &layout,),
            Err(IOSurfaceAllocError::PlanesOverlap {
                first: 0,
                second: 1
            })
        );
        // A base after the visible offset cannot cover it.
        let mut bad = layout.clone();
        bad.planes[0].base = Some(64);
        bad.planes[1].base = Some(luma_size);
        bad.planes[1].offset = luma_size;
        bad.planes[1].size = chroma_min;
        bad.alloc_size = luma_size + chroma_min;
        assert!(matches!(
            iosurface_allocate_with_caller_layout(width, height, IOSURFACE_FORMAT_X420, 2, &bad,),
            Err(IOSurfaceAllocError::PlaneLayoutNotCovering { index: 0, .. })
        ));
        // Plane count and stride are validated typed.
        let mut short = layout.clone();
        short.planes.pop();
        assert_eq!(
            iosurface_allocate_with_caller_layout(width, height, IOSURFACE_FORMAT_X420, 2, &short,),
            Err(IOSurfaceAllocError::CallerPlaneCountMismatch {
                expected: 2,
                got: 1
            })
        );
        let mut tight = layout;
        tight.planes[0].bytes_per_row = Some(width * 2 - 1);
        assert_eq!(
            iosurface_allocate_with_caller_layout(width, height, IOSURFACE_FORMAT_X420, 2, &tight,),
            Err(IOSurfaceAllocError::BytesPerRowTooSmall {
                index: 0,
                minimum: width * 2,
                got: width * 2 - 1,
            })
        );
    }
}
