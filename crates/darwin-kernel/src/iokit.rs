//! IOKit: a mock device registry in the shape of
//! `IORegistryEntry` / `IOService`.
//!
//! Milestone 43. A real IOKit registry is a tree of device
//! objects with properties, parents, and children, matched by
//! class and name. This registry keeps that shape in process:
//! services register with a class name and typed properties
//! (string, boolean, data, number),
//! children attach to parents, and lookups run by name, by
//! class, or by parent. It is a registry, not a driver: no
//! hardware is probed, and the properties are the ones the
//! caller registered. The well-known service names here
//! (`IOPlatformExpertDevice`, `AppleARMPE`, and the rest) are
//! the names iOS device trees use; the registry only holds
//! entries the runtime or a test put there. The registry
//! root is its own entry, distinct from any registered
//! device: device properties stay absent on it, and
//! session properties appear only once a provider sets
//! them. The module
//! also carries the IOSurface allocation core: format
//! classification, lossless-format normalization, and the
//! host-aligned plane geometry a linear allocation
//! reports (64-byte aligned with no host report).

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

/// Name of the registry root entry (`IORegistryGetRootEntry`).
pub const IO_REGISTRY_ROOT_NAME: &str = "Root";

/// Class of the registry root entry. The root is an
/// `IORegistryEntry`, not the root device in `IOService:/`.
pub const IO_REGISTRY_ROOT_CLASS: &str = "IORegistryEntry";

/// Properties a device entry carries that the registry
/// root does not. Measured absent on the root in both
/// the property table and direct reads (ipswrun 9bccc4f,
/// MIT, oracle; semantics only).
pub const IO_DEVICE_ONLY_PROPERTIES: [&str; 3] = [
    "IODeviceMemory",
    "IOInterruptControllers",
    "IOInterruptSpecifiers",
];

/// Properties absent on the registry root until a
/// provider sets them (console/session state and class
/// overrides). Setting one makes it appear; nothing
/// fabricates a value before that.
pub const IO_ROOT_PROVIDER_PROPERTIES: [&str; 4] = [
    "IOClassNameOverride",
    "IOConsoleUsers",
    "IOConsoleLocked",
    "IOUserClasses",
];

/// Every key measured absent on a fresh registry root:
/// the device-only keys plus the provider keys.
pub const IO_ROOT_ABSENT_PROPERTIES: [&str; 7] = [
    "IODeviceMemory",
    "IOInterruptControllers",
    "IOInterruptSpecifiers",
    "IOClassNameOverride",
    "IOConsoleUsers",
    "IOConsoleLocked",
    "IOUserClasses",
];

/// Whether `key` is a device property that never appears
/// on the registry root.
pub fn is_device_only_property(key: &str) -> bool {
    IO_DEVICE_ONLY_PROPERTIES.contains(&key)
}

/// Whether `key` is absent on the registry root until a
/// provider sets it.
pub fn is_root_provider_property(key: &str) -> bool {
    IO_ROOT_PROVIDER_PROPERTIES.contains(&key)
}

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

/// IOReturn: the named property is not on the entry
/// (`kIOReturnNoResources`). This is the missing-property
/// answer of `io_registry_entry_get_property_bytes`
/// (registry MIG routine 2812), not `kIOReturnNotFound`.
pub const KIO_RETURN_NO_RESOURCES: i32 = 0xe000_02be_u32 as i32;

/// IOReturn: the caller's buffer is smaller than the
/// property (`kIOReturnIPCError`). Nothing is copied; the
/// property is never truncated into a success reply.
pub const KIO_RETURN_IPC_ERROR: i32 = 0xe000_02bf_u32 as i32;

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
/// the GPU/display path, whose linear-texture alignment
/// decides where rows and planes may sit: on some hosts
/// that is wider than 64 bytes, and a surface laid out
/// narrower cannot be placed in place on the GPU (oracle:
/// `docs/reference/idroid.md`, round 54). Derived row
/// strides, derived plane offsets, and the limits masks
/// IOSurface reports therefore all follow the host
/// alignment once one is fixed; with no host report the
/// alignment is 64 and both masks are 63, so
/// `IOSurfaceAlignProperty` rounds to a 64-byte boundary
/// exactly as before. A creator-given stride or offset is
/// kept as given either way.
pub const IOSURFACE_ALIGN_MASK: usize = 63;

/// Alignment with no (or no usable) host report.
pub const IOSURFACE_DEFAULT_ALIGNMENT: usize = 64;

/// Widest host alignment accepted.
pub const IOSURFACE_MAX_HOST_ALIGNMENT: usize = 4096;

/// The alignment a host report yields: the report itself
/// only as a power of two above 64 and at most 4096;
/// anything else, or no report, gives 64. A report of 64
/// or below never narrows the default layout.
pub fn effective_iosurface_alignment(host_alignment: Option<usize>) -> usize {
    match host_alignment {
        Some(alignment)
            if alignment > IOSURFACE_DEFAULT_ALIGNMENT
                && alignment <= IOSURFACE_MAX_HOST_ALIGNMENT
                && alignment.is_power_of_two() =>
        {
            alignment
        }
        _ => IOSURFACE_DEFAULT_ALIGNMENT,
    }
}

/// Process-wide host alignment, fixed once. The launcher
/// reports the GPU host's linear-texture alignment before
/// the first guest process forks, so every process lays
/// surfaces out the same way; later reports cannot move a
/// layout other processes already derived from.
static IOSURFACE_HOST_ALIGNMENT: std::sync::OnceLock<usize> = std::sync::OnceLock::new();

fn fix_iosurface_host_alignment(cell: &std::sync::OnceLock<usize>, host_alignment: usize) -> usize {
    *cell.get_or_init(|| effective_iosurface_alignment(Some(host_alignment)))
}

/// Fix the host alignment for this process and return the
/// effective alignment. Set-once: the first report wins
/// (an unusable first report fixes 64), and every later
/// call returns the fixed value unchanged. Call before
/// the first fork / guest spawn, and hand the same report
/// to each child so layouts agree across processes.
pub fn set_iosurface_host_alignment(host_alignment: usize) -> usize {
    fix_iosurface_host_alignment(&IOSURFACE_HOST_ALIGNMENT, host_alignment)
}

/// The fixed host alignment, or 64 when none was reported.
pub fn iosurface_host_alignment() -> usize {
    IOSURFACE_HOST_ALIGNMENT
        .get()
        .copied()
        .unwrap_or(IOSURFACE_DEFAULT_ALIGNMENT)
}

/// Alignment masks for (plane offset, bytes per row) under
/// a host report; both masks describe the same boundary.
pub fn iosurface_property_alignment_for(host_alignment: Option<usize>) -> (usize, usize) {
    let mask = effective_iosurface_alignment(host_alignment) - 1;
    (mask, mask)
}

/// Alignment masks for (plane offset, bytes per row) under
/// the fixed host alignment: (63, 63) with no report.
pub fn iosurface_property_alignment() -> (usize, usize) {
    iosurface_property_alignment_for(Some(iosurface_host_alignment()))
}

/// `IOSurfaceAlignProperty`: round `value` up to the
/// boundary `mask` describes.
pub fn iosurface_align_property(value: usize, mask: usize) -> usize {
    (value + mask) & !mask
}

/// Derived bytes-per-row for a plane `width` pixels wide
/// with `bytes_per_element` bytes per pixel under a host
/// report: a multiple of the effective alignment.
pub fn iosurface_bytes_per_row_for(
    width: usize,
    bytes_per_element: usize,
    host_alignment: Option<usize>,
) -> usize {
    let (_, row_mask) = iosurface_property_alignment_for(host_alignment);
    iosurface_align_property(width * bytes_per_element, row_mask)
}

/// Derived bytes-per-row under the fixed host alignment:
/// a multiple of 64 with no report.
pub fn iosurface_bytes_per_row(width: usize, bytes_per_element: usize) -> usize {
    iosurface_bytes_per_row_for(width, bytes_per_element, Some(iosurface_host_alignment()))
}

/// Derived plane offset under a host report: a multiple
/// of the effective alignment.
pub fn iosurface_plane_offset_for(offset: usize, host_alignment: Option<usize>) -> usize {
    let (offset_mask, _) = iosurface_property_alignment_for(host_alignment);
    iosurface_align_property(offset, offset_mask)
}

/// Derived plane offset under the fixed host alignment:
/// a multiple of 64 with no report.
pub fn iosurface_plane_offset(offset: usize) -> usize {
    iosurface_plane_offset_for(offset, Some(iosurface_host_alignment()))
}

/// Bytes-per-row a surface carries: the creator-given
/// stride kept exactly as given, else the derived stride
/// under the host report.
pub fn iosurface_resolve_bytes_per_row(
    creator_bytes_per_row: Option<usize>,
    width: usize,
    bytes_per_element: usize,
    host_alignment: Option<usize>,
) -> usize {
    creator_bytes_per_row
        .unwrap_or_else(|| iosurface_bytes_per_row_for(width, bytes_per_element, host_alignment))
}

/// Plane offset a surface carries: the creator-given
/// offset kept exactly as given, else the derived offset
/// under the host report.
pub fn iosurface_resolve_plane_offset(
    creator_offset: Option<usize>,
    offset: usize,
    host_alignment: Option<usize>,
) -> usize {
    creator_offset.unwrap_or_else(|| iosurface_plane_offset_for(offset, host_alignment))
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
/// metal-compat's `BiplanarFormat` names. `RGhA` is the
/// RGBA16F format (`kCVPixelFormatType_64RGBAHalf`): four
/// IEEE half-float channels, eight bytes per pixel, the
/// wide-gamut/EDR surface `kCAContentsFormatRGBA16Float`
/// contents allocate.
pub const IOSURFACE_FORMAT_BGRA: u32 = iosurface_fourcc(*b"BGRA");
pub const IOSURFACE_FORMAT_RGBA: u32 = iosurface_fourcc(*b"RGBA");
pub const IOSURFACE_FORMAT_RGHA: u32 = iosurface_fourcc(*b"RGhA");
pub const IOSURFACE_FORMAT_420V: u32 = iosurface_fourcc(*b"420v");
pub const IOSURFACE_FORMAT_X420: u32 = iosurface_fourcc(*b"x420");
/// Packed 30-bit wide-gamut RGB
/// (`kCVPixelFormatType_30RGBLEPackedWideGamut`), the
/// linear equivalent of `&w3r`.
pub const IOSURFACE_FORMAT_W30R: u32 = iosurface_fourcc(*b"w30r");
/// The packed 30-bit plane plus a separate 8-bit alpha
/// plane (`kCVPixelFormatType_30RGBLE_8A_BiPlanar`), the
/// linear equivalent of `&b38`.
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

/// Bytes per pixel of an `RGhA` surface: four half-float
/// channels.
pub const IOSURFACE_RGHA_BYTES_PER_PIXEL: usize = 8;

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
    /// with host-aligned geometry.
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
        | IOSURFACE_FORMAT_RGHA
        | IOSURFACE_FORMAT_420V
        | IOSURFACE_FORMAT_X420
        | IOSURFACE_FORMAT_W30R
        | IOSURFACE_FORMAT_B3A8 => IOSurfaceFormatClass::Linear,
        _ => IOSurfaceFormatClass::Unknown,
    }
}

/// One plane of an allocated surface: its geometry and its
/// place in the allocation. In the derived layout
/// `bytes_per_row` and `offset` follow the host alignment
/// (64-byte aligned with no host report), unless the
/// creator gave the stride, and `size` is the plane's full
/// extent. In a caller layout (see
/// [`iosurface_allocate_with_caller_layout`]) `offset` is
/// where visible pixel (0, 0) sits, `size` is the full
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
    /// A lossless-compressed format. Refused at allocation
    /// so the caller takes its linear retry instead of
    /// receiving blank tiles.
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
/// them (R8/RG8 and R16/RG16).
fn iosurface_plane_specs(
    pixel_format: u32,
    width: usize,
    height: usize,
) -> Vec<(usize, usize, usize)> {
    match pixel_format {
        IOSURFACE_FORMAT_BGRA | IOSURFACE_FORMAT_RGBA | IOSURFACE_FORMAT_W30R => {
            vec![(width, height, 4)]
        }
        IOSURFACE_FORMAT_RGHA => vec![(width, height, IOSURFACE_RGHA_BYTES_PER_PIXEL)],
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
/// tile geometry the caller attached, because layout
/// derived from tile geometry produces tiled strides the
/// GPU host refuses. The caller's `bytes_per_element` is
/// therefore normalized, not validated, for those formats.
/// A lossless format with no equivalent is refused with
/// [`IOSurfaceAllocError::LosslessUnsupported`] and an
/// unknown one with
/// [`IOSurfaceAllocError::UnknownFormat`], both before
/// geometry validation, so the refusal lands at the point
/// where the caller can still choose a linear format. A
/// linear allocation carries bytes-per-row and plane
/// offsets aligned to the fixed host alignment (64 bytes
/// with no report), computed with the alignment helpers
/// above under checked arithmetic.
pub fn iosurface_allocate(
    width: usize,
    height: usize,
    pixel_format: u32,
    bytes_per_element: usize,
) -> Result<IOSurfaceAllocation, IOSurfaceAllocError> {
    iosurface_allocate_with_host_alignment(
        width,
        height,
        pixel_format,
        bytes_per_element,
        Some(iosurface_host_alignment()),
        None,
    )
}

/// [`iosurface_allocate`] under an explicit host report
/// instead of the fixed one. `creator_bytes_per_row`, when
/// given, is plane 0's stride kept exactly as given (the
/// remaining planes still derive theirs); derived strides
/// and plane offsets follow the effective alignment.
pub fn iosurface_allocate_with_host_alignment(
    width: usize,
    height: usize,
    pixel_format: u32,
    bytes_per_element: usize,
    host_alignment: Option<usize>,
    creator_bytes_per_row: Option<usize>,
) -> Result<IOSurfaceAllocation, IOSurfaceAllocError> {
    let (effective_format, specs, expected_bpe) =
        iosurface_resolve(width, height, pixel_format, bytes_per_element)?;
    let overflow = IOSurfaceAllocError::Overflow {
        width,
        height,
        bytes_per_element,
    };
    let mut planes = Vec::with_capacity(specs.len());
    let mut offset = 0usize;
    for (index, (plane_width, plane_height, plane_bpe)) in specs.into_iter().enumerate() {
        // Prove the alignment helpers cannot overflow before
        // calling them: both add the alignment mask internally.
        let (offset_mask, row_mask) = iosurface_property_alignment_for(host_alignment);
        let raw_row = plane_width.checked_mul(plane_bpe).ok_or(overflow)?;
        raw_row.checked_add(row_mask).ok_or(overflow)?;
        offset.checked_add(offset_mask).ok_or(overflow)?;
        let creator_stride = if index == 0 {
            creator_bytes_per_row
        } else {
            None
        };
        let bytes_per_row =
            iosurface_resolve_bytes_per_row(creator_stride, plane_width, plane_bpe, host_alignment);
        let size = bytes_per_row.checked_mul(plane_height).ok_or(overflow)?;
        let plane_offset = iosurface_resolve_plane_offset(None, offset, host_alignment);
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

/// Why a front buffer was refused at scanout. Each refusal
/// is typed so the present path can drop the frame and keep
/// the previous one instead of reading past the allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IOSurfaceFrontBufferError {
    /// Zero width or height.
    InvalidGeometry { width: usize, height: usize },
    /// The surface is planar; scanout takes one plane.
    Planar { plane_count: usize },
    /// The surface element is not 1×1 (a blocked or
    /// subsampled element layout scanout does not walk).
    ElementNot1x1 {
        element_width: usize,
        element_height: usize,
    },
    /// `bytes_per_row` does not cover one visible row.
    RowTooNarrow {
        bytes_per_row: usize,
        required: usize,
    },
    /// The final visible row runs past `alloc_size`.
    Truncated { needed: usize, alloc_size: usize },
    /// The geometry's byte size overflows `usize`.
    Overflow {
        width: usize,
        height: usize,
        bytes_per_element: usize,
        bytes_per_row: usize,
    },
}

impl IOSurfaceFrontBufferError {
    /// The `IOReturn` a user-client caller surfaces for
    /// this refusal.
    pub fn io_return(&self) -> i32 {
        match self {
            Self::Overflow { .. } => IO_RETURN_NO_MEMORY,
            _ => IO_RETURN_BAD_ARGUMENT,
        }
    }
}

impl std::fmt::Display for IOSurfaceFrontBufferError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidGeometry { width, height } => {
                write!(f, "invalid front-buffer geometry {}x{}", width, height)
            }
            Self::Planar { plane_count } => {
                write!(f, "front buffer has {} planes; scanout takes one", plane_count)
            }
            Self::ElementNot1x1 {
                element_width,
                element_height,
            } => write!(
                f,
                "front-buffer element is {}x{}; scanout takes 1x1",
                element_width, element_height
            ),
            Self::RowTooNarrow {
                bytes_per_row,
                required,
            } => write!(
                f,
                "front-buffer bytes_per_row {} does not cover a {}-byte row",
                bytes_per_row, required
            ),
            Self::Truncated { needed, alloc_size } => write!(
                f,
                "front buffer needs {} bytes for its final row; allocation is {}",
                needed, alloc_size
            ),
            Self::Overflow {
                width,
                height,
                bytes_per_element,
                bytes_per_row,
            } => write!(
                f,
                "front-buffer geometry {}x{} at {} bytes per element, {} per row, overflows",
                width, height, bytes_per_element, bytes_per_row
            ),
        }
    }
}

/// A typed registry property value, in the shape of the
/// `OSObject` subclasses a real registry entry holds:
/// `OSString`, `OSBoolean`, `OSData`, `OSNumber`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IOPropertyValue {
    String(String),
    Bool(bool),
    Data(Vec<u8>),
    /// `OSNumber` is an unsigned 64-bit value.
    Number(u64),
}

impl IOPropertyValue {
    /// The string value, when this property is a string.
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::String(value) => Some(value),
            _ => None,
        }
    }

    /// The bytes `io_registry_entry_get_property_bytes`
    /// (registry MIG routine 2812) returns for this value,
    /// or `None` when the type has no byte form.
    ///
    /// String and boolean values carry their NUL
    /// terminator: a string is its UTF-8 bytes plus NUL
    /// (XNU copies `getLength() + 1` bytes of the C
    /// string), and a boolean is `"Yes"` or `"No"` plus
    /// NUL, never a refusal. Data is its raw bytes, no
    /// terminator added. A number has no byte form in
    /// XNU's routine, so it answers `None` here and
    /// `kIOReturnBadArgument` at the accessor.
    pub fn property_bytes(&self) -> Option<Vec<u8>> {
        match self {
            Self::String(value) => {
                let mut bytes = value.as_bytes().to_vec();
                bytes.push(0);
                Some(bytes)
            }
            Self::Bool(value) => {
                let mut bytes = if *value {
                    b"Yes".to_vec()
                } else {
                    b"No".to_vec()
                };
                bytes.push(0);
                Some(bytes)
            }
            Self::Data(bytes) => Some(bytes.clone()),
            Self::Number(_) => None,
        }
    }
}

impl std::error::Error for IOSurfaceFrontBufferError {}

/// A front buffer that passed scanout validation: the
/// visible-row geometry the present path may read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IOSurfaceFrontBuffer {
    pub width: usize,
    pub height: usize,
    pub bytes_per_element: usize,
    pub bytes_per_row: usize,
    /// Bytes of one visible row: `width * bytes_per_element`.
    pub visible_row_bytes: usize,
    /// Bytes through the end of the final visible row:
    /// `(height - 1) * bytes_per_row + visible_row_bytes`.
    /// This is the extent scanout reads; row padding after
    /// the final row is not required to exist.
    pub visible_bytes: usize,
}

/// Validate a surface as a scanout front buffer: non-planar,
/// 1×1 element, `bytes_per_row` covers `width *
/// bytes_per_element`, and the final visible row fits
/// within `alloc_size`. All arithmetic is checked, so a
/// geometry whose byte size overflows is refused typed
/// rather than wrapping into a small in-bounds extent.
#[allow(clippy::too_many_arguments)]
pub fn iosurface_validate_front_buffer(
    width: usize,
    height: usize,
    plane_count: usize,
    element_width: usize,
    element_height: usize,
    bytes_per_element: usize,
    bytes_per_row: usize,
    alloc_size: usize,
) -> Result<IOSurfaceFrontBuffer, IOSurfaceFrontBufferError> {
    if width == 0 || height == 0 {
        return Err(IOSurfaceFrontBufferError::InvalidGeometry { width, height });
    }
    if plane_count != 1 {
        return Err(IOSurfaceFrontBufferError::Planar { plane_count });
    }
    if element_width != 1 || element_height != 1 {
        return Err(IOSurfaceFrontBufferError::ElementNot1x1 {
            element_width,
            element_height,
        });
    }
    let overflow = IOSurfaceFrontBufferError::Overflow {
        width,
        height,
        bytes_per_element,
        bytes_per_row,
    };
    let visible_row_bytes = width.checked_mul(bytes_per_element).ok_or(overflow)?;
    if bytes_per_row < visible_row_bytes {
        return Err(IOSurfaceFrontBufferError::RowTooNarrow {
            bytes_per_row,
            required: visible_row_bytes,
        });
    }
    let visible_bytes = (height - 1)
        .checked_mul(bytes_per_row)
        .and_then(|rows| rows.checked_add(visible_row_bytes))
        .ok_or(overflow)?;
    if visible_bytes > alloc_size {
        return Err(IOSurfaceFrontBufferError::Truncated {
            needed: visible_bytes,
            alloc_size,
        });
    }
    Ok(IOSurfaceFrontBuffer {
        width,
        height,
        bytes_per_element,
        bytes_per_row,
        visible_row_bytes,
        visible_bytes,
    })
}

/// Validate an allocated surface as a scanout front buffer
/// against the `alloc_size` bytes backing it. Allocations
/// from [`iosurface_allocate`] carry 1×1 elements, so the
/// element check is structural here; the plane, row, and
/// final-row checks are the live ones.
pub fn iosurface_validate_allocation_front_buffer(
    allocation: &IOSurfaceAllocation,
    alloc_size: usize,
) -> Result<IOSurfaceFrontBuffer, IOSurfaceFrontBufferError> {
    let plane = allocation.plane(0);
    iosurface_validate_front_buffer(
        allocation.width,
        allocation.height,
        allocation.plane_count(),
        1,
        1,
        plane.map_or(0, |p| p.bytes_per_element),
        plane.map_or(0, |p| p.bytes_per_row),
        alloc_size,
    )
}

/// Decode one IEEE 754 half-float bit pattern to `f32`.
/// Subnormals, infinities, and NaNs decode per the format;
/// the conversion to a display byte decides their fate.
pub fn iosurface_half_to_f32(bits: u16) -> f32 {
    let sign = (bits >> 15) & 1;
    let exponent = (bits >> 10) & 0x1f;
    let mantissa = bits & 0x3ff;
    let value = if exponent == 0x1f {
        if mantissa == 0 {
            f32::INFINITY
        } else {
            f32::NAN
        }
    } else if exponent == 0 {
        // Subnormal (or zero): mantissa / 1024 * 2^-14.
        (mantissa as f32) * (1.0 / 16_777_216.0)
    } else {
        (1.0 + mantissa as f32 / 1024.0) * f32::powi(2.0, exponent as i32 - 15)
    };
    if sign == 1 {
        -value
    } else {
        value
    }
}

/// One half-float channel as an opaque-display byte: NaN
/// reads as 0, values clamp to [0, 1] (HDR headroom above
/// 1.0 saturates, negatives floor), and the clamped value
/// scales by 255 rounded to nearest.
pub fn iosurface_half_to_unorm8(bits: u16) -> u8 {
    let value = iosurface_half_to_f32(bits);
    if value.is_nan() || value <= 0.0 {
        return 0;
    }
    if value >= 1.0 {
        return 255;
    }
    (value * 255.0 + 0.5) as u8
}

/// Read one half-float channel from `bytes` at `offset`.
/// The two bytes are copied out before decoding, so the
/// read is safe at any alignment: scanout rows are not
/// guaranteed half-aligned, and an unaligned `__fp16` load
/// is exactly what this avoids. Callers pass offsets the
/// front-buffer validation already proved in bounds.
fn iosurface_read_half(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

/// Convert one `RGhA` pixel (four little-endian halves,
/// R, G, B, A) to an opaque RGBA8 pixel. The panel link
/// is opaque, so alpha is forced to 255 whatever the
/// surface stored.
pub fn iosurface_rgba16f_pixel_to_rgba8(pixel: &[u8; IOSURFACE_RGHA_BYTES_PER_PIXEL]) -> [u8; 4] {
    [
        iosurface_half_to_unorm8(iosurface_read_half(pixel, 0)),
        iosurface_half_to_unorm8(iosurface_read_half(pixel, 2)),
        iosurface_half_to_unorm8(iosurface_read_half(pixel, 4)),
        255,
    ]
}

/// Convert a validated `RGhA` front buffer to tightly
/// packed RGBA8 rows in `dst` (`width * height * 4`
/// bytes). The source is validated first, against its own
/// length as the allocation size, so a truncated or
/// narrow-row buffer is refused typed and `dst` is left
/// untouched. Source reads go through byte copies, never
/// aligned half loads.
pub fn iosurface_convert_rgba16f_to_rgba8(
    src: &[u8],
    width: usize,
    height: usize,
    bytes_per_row: usize,
    dst: &mut [u8],
) -> Result<(), IOSurfaceFrontBufferError> {
    let front = iosurface_validate_front_buffer(
        width,
        height,
        1,
        1,
        1,
        IOSURFACE_RGHA_BYTES_PER_PIXEL,
        bytes_per_row,
        src.len(),
    )?;
    let dst_row = front.width * 4;
    debug_assert!(dst.len() >= dst_row * front.height);
    for y in 0..front.height {
        let src_row = y * front.bytes_per_row;
        for x in 0..front.width {
            let at = src_row + x * IOSURFACE_RGHA_BYTES_PER_PIXEL;
            let mut pixel = [0u8; IOSURFACE_RGHA_BYTES_PER_PIXEL];
            pixel.copy_from_slice(&src[at..at + IOSURFACE_RGHA_BYTES_PER_PIXEL]);
            let out = y * dst_row + x * 4;
            dst[out..out + 4].copy_from_slice(&iosurface_rgba16f_pixel_to_rgba8(&pixel));
        }
    }
    Ok(())
}

/// One registered device: name, IOKit class, typed
/// properties, and its place in the tree.
#[derive(Debug, Clone)]
pub struct IOService {
    pub name: String,
    pub class_name: String,
    pub properties: HashMap<String, IOPropertyValue>,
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

    /// Set a string property, replacing any typed value
    /// already under `key`.
    pub fn set_property(&mut self, key: &str, value: &str) {
        self.set_property_value(key, IOPropertyValue::String(value.to_string()));
    }

    /// Set a typed property, replacing any value already
    /// under `key`.
    pub fn set_property_value(&mut self, key: &str, value: IOPropertyValue) {
        self.properties.insert(key.to_string(), value);
    }

    pub fn set_bool_property(&mut self, key: &str, value: bool) {
        self.set_property_value(key, IOPropertyValue::Bool(value));
    }

    pub fn set_data_property(&mut self, key: &str, value: Vec<u8>) {
        self.set_property_value(key, IOPropertyValue::Data(value));
    }

    pub fn set_number_property(&mut self, key: &str, value: u64) {
        self.set_property_value(key, IOPropertyValue::Number(value));
    }

    /// The string property under `key`. A typed
    /// non-string property answers `None` here; read it
    /// through [`IOService::typed_property`] or
    /// [`IOService::get_property_bytes`].
    pub fn property(&self, key: &str) -> Option<&str> {
        self.properties.get(key).and_then(IOPropertyValue::as_str)
    }

    /// The typed property under `key`, whatever its type.
    pub fn typed_property(&self, key: &str) -> Option<&IOPropertyValue> {
        self.properties.get(key)
    }

    /// `io_registry_entry_get_property_bytes` (registry
    /// MIG routine 2812) with XNU's three answers:
    ///
    /// - the property exists and fits: its bytes (see
    ///   [`IOPropertyValue::property_bytes`]) are copied
    ///   into `buffer` and the byte count is returned;
    /// - the property is missing:
    ///   `Err(KIO_RETURN_NO_RESOURCES)` (`0xe00002be`),
    ///   not `kIOReturnNotFound`;
    /// - `buffer` is smaller than the property:
    ///   `Err(KIO_RETURN_IPC_ERROR)` (`0xe00002bf`) and
    ///   nothing is copied — the buffer is left untouched,
    ///   never truncated into a success reply.
    ///
    /// A number property has no byte form and answers
    /// `Err(KIO_RETURN_BAD_ARGUMENT)`, buffer untouched.
    pub fn get_property_bytes(&self, key: &str, buffer: &mut [u8]) -> Result<usize, i32> {
        let Some(value) = self.properties.get(key) else {
            return Err(KIO_RETURN_NO_RESOURCES);
        };
        let Some(bytes) = value.property_bytes() else {
            return Err(KIO_RETURN_BAD_ARGUMENT);
        };
        if buffer.len() < bytes.len() {
            return Err(KIO_RETURN_IPC_ERROR);
        }
        buffer[..bytes.len()].copy_from_slice(&bytes);
        Ok(bytes.len())
    }

    /// The whole property table
    /// (`IORegistryEntryCreateCFProperties`). Direct reads
    /// answer from this same table, so the two paths
    /// cannot disagree: a key absent here is absent on a
    /// direct read, never fabricated.
    pub fn property_table(&self) -> HashMap<String, String> {
        self.properties
            .iter()
            .filter_map(|(k, v)| v.as_str().map(|v| (k.clone(), v.to_string())))
            .collect()
    }
}

/// The registry root entry: an `IORegistryEntry` distinct
/// from every registered device, including the root
/// device in `IOService:/`. It is not a service and is
/// not counted or matched as one.
///
/// Device properties (`IO_DEVICE_ONLY_PROPERTIES`) are
/// refused here and stay absent on both read paths.
/// Provider properties (`IO_ROOT_PROVIDER_PROPERTIES`)
/// start absent and appear once a provider sets them.
/// Any other key is absent until set; unknown keys are
/// never fabricated.
#[derive(Debug, Clone)]
pub struct IORegistryRootEntry {
    entry: IOService,
}

impl Default for IORegistryRootEntry {
    fn default() -> Self {
        Self {
            entry: IOService::new(IO_REGISTRY_ROOT_NAME, IO_REGISTRY_ROOT_CLASS),
        }
    }
}

impl IORegistryRootEntry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn name(&self) -> &str {
        &self.entry.name
    }

    pub fn class_name(&self) -> &str {
        &self.entry.class_name
    }

    /// Direct property read
    /// (`IORegistryEntryCreateCFProperty`): `None` for
    /// device-only, unset provider, and unknown keys.
    pub fn property(&self, key: &str) -> Option<&str> {
        if is_device_only_property(key) {
            return None;
        }
        self.entry.property(key)
    }

    /// The root property table. Holds exactly the keys a
    /// provider set; device-only keys are never inserted,
    /// so table and direct reads agree on absence.
    pub fn property_table(&self) -> HashMap<String, String> {
        self.entry.property_table()
    }

    /// Provider write. Returns false, leaving the key
    /// absent, for device-only keys: those belong on a
    /// device entry, not the root. Provider/session keys
    /// (and any other key a provider owns) appear on both
    /// read paths once set.
    pub fn set_property(&mut self, key: &str, value: &str) -> bool {
        if is_device_only_property(key) {
            return false;
        }
        self.entry.set_property(key, value);
        true
    }

    /// Clear a provider-set key, returning it to absent
    /// on both read paths.
    pub fn remove_property(&mut self, key: &str) -> Option<String> {
        self.entry
            .properties
            .remove(key)
            .and_then(|v| v.as_str().map(str::to_string))
    }
}

/// The registry: services by name, in registration order.
#[derive(Debug, Default)]
pub struct IORegistry {
    root: IORegistryRootEntry,
    services: HashMap<String, IOService>,
    order: Vec<String>,
}

impl IORegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// The registry root entry, distinct from every
    /// registered device. It is not in the service map:
    /// `find_service`, class matching, and
    /// `service_count` never see it.
    pub fn root_entry(&self) -> &IORegistryRootEntry {
        &self.root
    }

    /// Mutable root entry, for provider writes.
    pub fn root_entry_mut(&mut self) -> &mut IORegistryRootEntry {
        &mut self.root
    }

    /// Direct read of a root property; absent keys answer
    /// `None`, never a fabricated value.
    pub fn root_property(&self, key: &str) -> Option<&str> {
        self.root.property(key)
    }

    /// The root property table, agreeing with
    /// `root_property` on every key.
    pub fn root_property_table(&self) -> HashMap<String, String> {
        self.root.property_table()
    }

    /// Provider write to the root. False for device-only
    /// keys, which stay absent on the root.
    pub fn set_root_property(&mut self, key: &str, value: &str) -> bool {
        self.root.set_property(key, value)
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

    /// `io_registry_entry_get_property_bytes` by service
    /// name: the answers of
    /// [`IOService::get_property_bytes`], plus
    /// `Err(KIO_RETURN_NOT_FOUND)` when no service carries
    /// `service_name` (a missing property on a present
    /// service stays `KIO_RETURN_NO_RESOURCES`).
    pub fn get_property_bytes(
        &self,
        service_name: &str,
        key: &str,
        buffer: &mut [u8],
    ) -> Result<usize, i32> {
        let Some(service) = self.services.get(service_name) else {
            return Err(KIO_RETURN_NOT_FOUND);
        };
        service.get_property_bytes(key, buffer)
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
    fn probe_iosurface_host_alignment_256() {
        // Probe gate (verify/iosurface-host-alignment): a
        // 256-byte host alignment moves derived strides,
        // derived plane offsets, and the limits masks to
        // 256, while a creator-given stride is kept. The
        // explicit-report helpers carry the gate so the
        // process-wide fixed value stays untouched here.
        assert_eq!(effective_iosurface_alignment(Some(256)), 256);
        assert_eq!(iosurface_property_alignment_for(Some(256)), (255, 255));
        // 1179-wide BGRA: 4716 raw bytes derive to 4864.
        assert_eq!(iosurface_bytes_per_row_for(1179, 4, Some(256)), 4864);
        let surface = iosurface_allocate_with_host_alignment(
            1179,
            10,
            IOSURFACE_FORMAT_BGRA,
            4,
            Some(256),
            None,
        )
        .unwrap();
        assert_eq!(surface.bytes_per_row(), 4864);
        assert_eq!(surface.total_size, 4864 * 10);
        // 420v: both plane strides and the second plane's
        // offset are multiples of 256.
        let surface = iosurface_allocate_with_host_alignment(
            1179,
            101,
            IOSURFACE_FORMAT_420V,
            1,
            Some(256),
            None,
        )
        .unwrap();
        assert_eq!(surface.plane_count(), 2);
        for plane in &surface.planes {
            assert_eq!(plane.bytes_per_row % 256, 0, "plane {}", plane.index);
            assert_eq!(plane.offset % 256, 0, "plane {}", plane.index);
        }
        assert_eq!(iosurface_plane_offset_for(4716, Some(256)), 4864);
        // Creator-given stride 2080 (not a multiple of 256)
        // is kept exactly, in the resolver and in allocation.
        assert_eq!(
            iosurface_resolve_bytes_per_row(Some(2080), 500, 4, Some(256)),
            2080
        );
        let surface = iosurface_allocate_with_host_alignment(
            500,
            10,
            IOSURFACE_FORMAT_BGRA,
            4,
            Some(256),
            Some(2080),
        )
        .unwrap();
        assert_eq!(surface.bytes_per_row(), 2080);
        assert_eq!(surface.total_size, 2080 * 10);
        // Creator-given offset likewise.
        assert_eq!(
            iosurface_resolve_plane_offset(Some(2080), 4716, Some(256)),
            2080
        );
    }

    #[test]
    fn probe_iosurface_host_alignment_gate_and_default() {
        // Probe gate (verify/iosurface-host-alignment):
        // only a power of two above 64 and at most 4096 is
        // accepted; invalid reports and no report give 64,
        // and the no-report default masks stay (63, 63).
        for invalid in [0usize, 63, 64, 100, 8192] {
            assert_eq!(
                effective_iosurface_alignment(Some(invalid)),
                64,
                "{invalid}"
            );
            assert_eq!(
                iosurface_property_alignment_for(Some(invalid)),
                (63, 63),
                "{invalid}"
            );
            assert_eq!(
                iosurface_bytes_per_row_for(1179, 4, Some(invalid)),
                4736,
                "{invalid}"
            );
        }
        assert_eq!(effective_iosurface_alignment(None), 64);
        assert_eq!(iosurface_property_alignment_for(None), (63, 63));
        assert_eq!(iosurface_property_alignment(), (63, 63));
        assert_eq!(iosurface_host_alignment(), 64);
        // Bounds of the accepted range.
        assert_eq!(effective_iosurface_alignment(Some(128)), 128);
        assert_eq!(effective_iosurface_alignment(Some(4096)), 4096);
    }

    #[test]
    fn probe_iosurface_host_alignment_fixed_once() {
        // Probe gate (verify/iosurface-host-alignment): the
        // first report fixes the alignment; a later report
        // cannot move it, and an unusable first report
        // fixes 64. Exercised on a local cell so the real
        // process-wide value is not consumed by the test.
        let cell = std::sync::OnceLock::new();
        assert_eq!(fix_iosurface_host_alignment(&cell, 256), 256);
        assert_eq!(fix_iosurface_host_alignment(&cell, 512), 256);
        let cell = std::sync::OnceLock::new();
        assert_eq!(fix_iosurface_host_alignment(&cell, 100), 64);
        assert_eq!(fix_iosurface_host_alignment(&cell, 256), 64);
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
    fn probe_registry_root_absent_set_both_read_paths() {
        // Probe gate (verify/registry-root-properties):
        // the root is an IORegistryEntry distinct from any
        // device, and the measured absent set answers
        // absent in the table and on direct reads alike.
        let reg = IORegistry::new();
        let root = reg.root_entry();
        assert_eq!(root.name(), IO_REGISTRY_ROOT_NAME);
        assert_eq!(root.class_name(), "IORegistryEntry");
        // Not a service: uncounted and unmatched.
        assert_eq!(reg.service_count(), 0);
        assert!(reg.find_service(IO_REGISTRY_ROOT_NAME).is_none());
        assert!(reg.find_by_class("IORegistryEntry").is_empty());
        for key in IO_ROOT_ABSENT_PROPERTIES {
            assert_eq!(root.property(key), None, "{key} direct");
            assert!(!root.property_table().contains_key(key), "{key} table");
            assert_eq!(reg.root_property(key), None, "{key} registry direct");
            assert!(
                !reg.root_property_table().contains_key(key),
                "{key} registry table"
            );
        }
        // Unknown keys are absent, never fabricated.
        assert_eq!(root.property("IOUnknownKey"), None);
        assert!(!root.property_table().contains_key("IOUnknownKey"));
        assert!(root.property_table().is_empty());
    }

    #[test]
    fn probe_registry_root_provider_set_keys_appear() {
        // Probe gate: provider/session keys start absent
        // and appear on both read paths once set; device
        // keys are refused on the root and stay absent.
        let mut reg = IORegistry::new();
        for key in IO_ROOT_PROVIDER_PROPERTIES {
            assert!(is_root_provider_property(key));
            assert_eq!(reg.root_property(key), None);
            assert!(reg.set_root_property(key, "set"));
            assert_eq!(reg.root_property(key), Some("set"));
            assert_eq!(
                reg.root_property_table().get(key).map(String::as_str),
                Some("set")
            );
        }
        for key in IO_DEVICE_ONLY_PROPERTIES {
            assert!(is_device_only_property(key));
            assert!(!reg.set_root_property(key, "device"));
            assert_eq!(reg.root_property(key), None);
            assert!(!reg.root_property_table().contains_key(key));
        }
        // Clearing a session key returns it to absent.
        assert_eq!(
            reg.root_entry_mut().remove_property("IOConsoleLocked"),
            Some("set".to_string())
        );
        assert_eq!(reg.root_property("IOConsoleLocked"), None);
        assert!(!reg.root_property_table().contains_key("IOConsoleLocked"));
        // Unknown keys remain absent throughout.
        assert_eq!(reg.root_property("IOUnknownKey"), None);
    }

    #[test]
    fn probe_device_holds_device_memory_while_root_does_not() {
        // Probe gate: a device entry (the root device in
        // IOService:/) holds the device properties; the
        // registry root beside it does not.
        let mut reg = IORegistry::new();
        let mut device = IOService::new("AppleARMPE", "IOPlatformExpertDevice");
        for key in IO_DEVICE_ONLY_PROPERTIES {
            device.set_property(key, "present");
        }
        reg.register(device);
        let device = reg.find_service("AppleARMPE").unwrap();
        assert_ne!(device.name, reg.root_entry().name());
        assert_ne!(device.class_name, reg.root_entry().class_name());
        for key in IO_DEVICE_ONLY_PROPERTIES {
            assert_eq!(device.property(key), Some("present"));
            assert_eq!(
                device.property_table().get(key).map(String::as_str),
                Some("present")
            );
            assert_eq!(reg.root_property(key), None);
            assert!(!reg.root_property_table().contains_key(key));
        }
        // The device counts as a service; the root does not.
        assert_eq!(reg.service_count(), 1);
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
    fn probe_iosurface_rgba16f_geometry_aligned() {
        // Probe gate (verify/iosurface-rgba16f): RGhA
        // allocates as a single-plane linear format at
        // eight bytes per pixel, with the same 64-byte
        // aligned geometry as the 8-bit formats.
        assert_eq!(
            classify_iosurface_format(IOSURFACE_FORMAT_RGHA),
            IOSurfaceFormatClass::Linear
        );
        let surface = iosurface_allocate(100, 50, IOSURFACE_FORMAT_RGHA, 8).unwrap();
        assert_eq!(surface.plane_count(), 1);
        let plane = surface.plane(0).unwrap();
        assert_eq!(plane.bytes_per_element, 8);
        // 100 * 8 = 800, aligned up to a multiple of 64.
        assert_eq!(surface.bytes_per_row(), 832);
        assert_eq!(plane.offset, 0);
        assert_eq!(surface.total_size, 832 * 50);

        let surface = iosurface_allocate(1920, 1080, IOSURFACE_FORMAT_RGHA, 8).unwrap();
        assert_eq!(surface.bytes_per_row(), 15360);
        assert_eq!(surface.total_size, 15360 * 1080);

        for (width, height) in [(1usize, 1usize), (3, 7), (333, 111), (1024, 768)] {
            let surface = iosurface_allocate(width, height, IOSURFACE_FORMAT_RGHA, 8).unwrap();
            assert_eq!(surface.pixel_format, IOSURFACE_FORMAT_RGHA);
            let plane = surface.plane(0).unwrap();
            assert_eq!(plane.bytes_per_row % 64, 0);
            assert_eq!(plane.offset % 64, 0);
            assert_eq!(
                plane.bytes_per_row,
                iosurface_bytes_per_row(width, IOSURFACE_RGHA_BYTES_PER_PIXEL)
            );
            assert!(plane.bytes_per_row >= width * IOSURFACE_RGHA_BYTES_PER_PIXEL);
            assert_eq!(surface.total_size, plane.bytes_per_row * height);
        }

        // The 8-bit bytes-per-element does not satisfy the
        // half-float format.
        assert_eq!(
            iosurface_allocate(64, 64, IOSURFACE_FORMAT_RGHA, 4).unwrap_err(),
            IOSurfaceAllocError::BytesPerElementMismatch {
                pixel_format: IOSURFACE_FORMAT_RGHA,
                expected: 8,
                got: 4
            }
        );
        // `&RhA` classifies lossless and allocates as its
        // linear equivalent RGhA.
        assert_eq!(
            classify_iosurface_format(IOSURFACE_FORMAT_LOSSLESS_RHA),
            IOSurfaceFormatClass::Lossless
        );
        assert_eq!(
            iosurface_allocate(64, 64, IOSURFACE_FORMAT_LOSSLESS_RHA, 8)
                .unwrap()
                .pixel_format,
            IOSURFACE_FORMAT_RGHA
        );
    }

    fn service_with_typed_properties() -> IOService {
        let mut service = IOService::new("AppleARMPE", "IOPlatformExpertDevice");
        service.set_property("model", "iPhone15,3");
        service.set_bool_property("has-ane", true);
        service.set_bool_property("has-fan", false);
        service.set_data_property("mac-address", vec![0x02, 0x11, 0x22, 0x33]);
        service.set_number_property("chip-id", 0x8112);
        service
    }

    #[test]
    fn probe_property_bytes_bool_yes_no_with_nul() {
        // Probe gate (verify/iokit-property-bytes): a
        // boolean property returns "Yes"/"No" bytes with
        // the NUL terminator, not kIOReturnBadArgument.
        let service = service_with_typed_properties();
        let mut buffer = [0xaau8; 8];
        let count = service.get_property_bytes("has-ane", &mut buffer).unwrap();
        assert_eq!(count, 4);
        assert_eq!(&buffer[..count], b"Yes\0");
        let count = service.get_property_bytes("has-fan", &mut buffer).unwrap();
        assert_eq!(count, 3);
        assert_eq!(&buffer[..count], b"No\0");
    }

    #[test]
    fn probe_property_bytes_missing_is_no_resources() {
        // Probe gate (verify/iokit-property-bytes): a
        // missing property returns kIOReturnNoResources
        // (0xe00002be), not kIOReturnNotFound, and the
        // buffer is untouched.
        let service = service_with_typed_properties();
        let mut buffer = [0xaau8; 8];
        assert_eq!(
            service.get_property_bytes("no-such-key", &mut buffer),
            Err(0xe000_02be_u32 as i32)
        );
        assert_eq!(KIO_RETURN_NO_RESOURCES, 0xe000_02be_u32 as i32);
        assert_eq!(buffer, [0xaau8; 8]);
    }

    #[test]
    fn probe_property_bytes_short_buffer_is_ipc_error_untouched() {
        // Probe gate (verify/iokit-property-bytes): a
        // buffer smaller than the property copies nothing
        // and returns kIOReturnIPCError (0xe00002bf); the
        // property is never truncated into success.
        let service = service_with_typed_properties();
        // "Yes\0" needs 4 bytes; 3 is one short.
        let mut buffer = [0xaau8; 3];
        assert_eq!(
            service.get_property_bytes("has-ane", &mut buffer),
            Err(0xe000_02bf_u32 as i32)
        );
        assert_eq!(KIO_RETURN_IPC_ERROR, 0xe000_02bf_u32 as i32);
        assert_eq!(buffer, [0xaau8; 3]);
        // An empty buffer is short for every non-empty
        // property, string included.
        let mut empty: [u8; 0] = [];
        assert_eq!(
            service.get_property_bytes("model", &mut empty),
            Err(KIO_RETURN_IPC_ERROR)
        );
    }

    #[test]
    fn probe_iosurface_front_buffer_validation() {
        // Probe gate (verify/iosurface-rgba16f): a front
        // buffer validates when it is non-planar, 1x1
        // element, its rows cover the visible width, and
        // its final visible row fits the allocation; each
        // violation is refused typed.
        // 100x50 RGhA: rows of 832, visible row 800 bytes.
        let front = iosurface_validate_front_buffer(100, 50, 1, 1, 1, 8, 832, 832 * 50).unwrap();
        assert_eq!(front.visible_row_bytes, 800);
        assert_eq!(front.visible_bytes, 49 * 832 + 800);
        // The final row needs no padding after it: an
        // allocation ending exactly at the final visible
        // byte still validates.
        let exact = 49 * 832 + 800;
        assert_eq!(
            iosurface_validate_front_buffer(100, 50, 1, 1, 1, 8, 832, exact)
                .unwrap()
                .visible_bytes,
            exact
        );
        // One byte short of the final visible row refuses.
        assert_eq!(
            iosurface_validate_front_buffer(100, 50, 1, 1, 1, 8, 832, exact - 1).unwrap_err(),
            IOSurfaceFrontBufferError::Truncated {
                needed: exact,
                alloc_size: exact - 1
            }
        );
        // A row narrower than the visible row refuses even
        // with a large allocation behind it.
        assert_eq!(
            iosurface_validate_front_buffer(100, 50, 1, 1, 1, 8, 799, usize::MAX / 2)
                .unwrap_err(),
            IOSurfaceFrontBufferError::RowTooNarrow {
                bytes_per_row: 799,
                required: 800
            }
        );
        // Planar and blocked-element surfaces refuse.
        assert_eq!(
            iosurface_validate_front_buffer(100, 50, 2, 1, 1, 8, 832, 832 * 50).unwrap_err(),
            IOSurfaceFrontBufferError::Planar { plane_count: 2 }
        );
        assert_eq!(
            iosurface_validate_front_buffer(100, 50, 0, 1, 1, 8, 832, 832 * 50).unwrap_err(),
            IOSurfaceFrontBufferError::Planar { plane_count: 0 }
        );
        assert_eq!(
            iosurface_validate_front_buffer(100, 50, 1, 2, 1, 8, 832, 832 * 50).unwrap_err(),
            IOSurfaceFrontBufferError::ElementNot1x1 {
                element_width: 2,
                element_height: 1
            }
        );
        assert_eq!(
            iosurface_validate_front_buffer(100, 50, 1, 1, 2, 8, 832, 832 * 50).unwrap_err(),
            IOSurfaceFrontBufferError::ElementNot1x1 {
                element_width: 1,
                element_height: 2
            }
        );
        for (width, height) in [(0usize, 50usize), (100, 0)] {
            assert_eq!(
                iosurface_validate_front_buffer(width, height, 1, 1, 1, 8, 832, 832 * 50)
                    .unwrap_err(),
                IOSurfaceFrontBufferError::InvalidGeometry { width, height }
            );
        }
        // Refusals surface as kIOReturnBadArgument.
        assert_eq!(
            iosurface_validate_front_buffer(100, 50, 2, 1, 1, 8, 832, 0)
                .unwrap_err()
                .io_return(),
            IO_RETURN_BAD_ARGUMENT
        );

        // An allocation validates against its own total
        // size, and a biplanar allocation refuses as a
        // front buffer.
        let surface = iosurface_allocate(64, 32, IOSURFACE_FORMAT_RGHA, 8).unwrap();
        let front =
            iosurface_validate_allocation_front_buffer(&surface, surface.total_size).unwrap();
        assert_eq!(front.bytes_per_row, surface.bytes_per_row());
        assert!(matches!(
            iosurface_validate_allocation_front_buffer(&surface, surface.total_size - 64),
            Err(IOSurfaceFrontBufferError::Truncated { .. })
        ));
        let biplanar = iosurface_allocate(64, 32, IOSURFACE_FORMAT_420V, 1).unwrap();
        assert_eq!(
            iosurface_validate_allocation_front_buffer(&biplanar, biplanar.total_size)
                .unwrap_err(),
            IOSurfaceFrontBufferError::Planar { plane_count: 2 }
        );
    }

    fn probe_property_bytes_exact_fit_copies() {
        // Probe gate (verify/iokit-property-bytes): a
        // buffer exactly the property's byte length
        // succeeds and is filled completely.
        let service = service_with_typed_properties();
        let mut buffer = [0xaau8; 4];
        assert_eq!(service.get_property_bytes("has-ane", &mut buffer), Ok(4));
        assert_eq!(&buffer, b"Yes\0");
        let mut buffer = [0xaau8; 4];
        assert_eq!(
            service.get_property_bytes("mac-address", &mut buffer),
            Ok(4)
        );
        assert_eq!(buffer, [0x02, 0x11, 0x22, 0x33]);
    }

    #[test]
    fn probe_property_bytes_string_and_data_forms() {
        // Probe gate (verify/iokit-property-bytes): a
        // string property's bytes include the NUL
        // terminator (XNU copies getLength() + 1); data
        // is raw bytes with no terminator added.
        let service = service_with_typed_properties();
        let mut buffer = [0xaau8; 16];
        let count = service.get_property_bytes("model", &mut buffer).unwrap();
        assert_eq!(count, "iPhone15,3".len() + 1);
        assert_eq!(&buffer[..count], b"iPhone15,3\0");
        let count = service
            .get_property_bytes("mac-address", &mut buffer)
            .unwrap();
        assert_eq!(count, 4);
        assert_eq!(&buffer[..count], &[0x02, 0x11, 0x22, 0x33]);
    }

    #[test]
    fn probe_property_bytes_number_has_no_byte_form() {
        // Probe gate (verify/iokit-property-bytes): a
        // number property has no byte form in XNU's
        // routine and answers kIOReturnBadArgument,
        // buffer untouched; the typed value still reads
        // back as a number.
        let service = service_with_typed_properties();
        let mut buffer = [0xaau8; 8];
        assert_eq!(
            service.get_property_bytes("chip-id", &mut buffer),
            Err(KIO_RETURN_BAD_ARGUMENT)
        );
        assert_eq!(buffer, [0xaau8; 8]);
        assert_eq!(
            service.typed_property("chip-id"),
            Some(&IOPropertyValue::Number(0x8112))
        );
    }

    #[test]
    fn probe_iosurface_front_buffer_overflow_refused() {
        // Probe gate (verify/iosurface-rgba16f): geometry
        // whose byte size overflows usize is refused typed
        // instead of wrapping into a small in-bounds
        // extent.
        // Visible row width overflows.
        assert!(matches!(
            iosurface_validate_front_buffer(usize::MAX / 4, 2, 1, 1, 1, 8, usize::MAX, usize::MAX),
            Err(IOSurfaceFrontBufferError::Overflow { .. })
        ));
        // Row fits; the final-row extent overflows.
        assert!(matches!(
            iosurface_validate_front_buffer(1 << 32, 1 << 32, 1, 1, 1, 8, 1 << 36, usize::MAX),
            Err(IOSurfaceFrontBufferError::Overflow { .. })
        ));
        assert_eq!(
            iosurface_validate_front_buffer(usize::MAX / 4, 2, 1, 1, 1, 8, usize::MAX, usize::MAX)
                .unwrap_err()
                .io_return(),
            IO_RETURN_NO_MEMORY
        );
    }

    #[test]
    fn probe_iosurface_half_conversion_values() {
        // Probe gate (verify/iosurface-rgba16f): known
        // half values convert to the expected opaque
        // RGBA8 bytes, with clamping at both ends.
        // 0.0, 0.25, 0.5, 1.0 decode exactly.
        assert_eq!(iosurface_half_to_f32(0x0000), 0.0);
        assert_eq!(iosurface_half_to_f32(0x3400), 0.25);
        assert_eq!(iosurface_half_to_f32(0x3800), 0.5);
        assert_eq!(iosurface_half_to_f32(0x3c00), 1.0);
        assert_eq!(iosurface_half_to_f32(0x4000), 2.0);
        assert_eq!(iosurface_half_to_f32(0xbc00), -1.0);
        assert_eq!(iosurface_half_to_f32(0x7c00), f32::INFINITY);
        assert!(iosurface_half_to_f32(0x7e00).is_nan());
        // Smallest subnormal: 2^-24.
        assert_eq!(iosurface_half_to_f32(0x0001), 1.0 / 16_777_216.0);

        assert_eq!(iosurface_half_to_unorm8(0x0000), 0);
        assert_eq!(iosurface_half_to_unorm8(0x3400), 64);
        assert_eq!(iosurface_half_to_unorm8(0x3800), 128);
        assert_eq!(iosurface_half_to_unorm8(0x3c00), 255);
        // Above 1.0 saturates; below 0.0 floors; NaN is 0.
        assert_eq!(iosurface_half_to_unorm8(0x4000), 255);
        assert_eq!(iosurface_half_to_unorm8(0x7c00), 255);
        assert_eq!(iosurface_half_to_unorm8(0xbc00), 0);
        assert_eq!(iosurface_half_to_unorm8(0xfc00), 0);
        assert_eq!(iosurface_half_to_unorm8(0x7e00), 0);
        assert_eq!(iosurface_half_to_unorm8(0x8000), 0);
        assert_eq!(iosurface_half_to_unorm8(0x0001), 0);

        // A full pixel: alpha is forced opaque whatever
        // the stored alpha half says.
        let mut pixel = [0u8; 8];
        pixel[0..2].copy_from_slice(&0x3c00u16.to_le_bytes()); // R 1.0
        pixel[2..4].copy_from_slice(&0x3800u16.to_le_bytes()); // G 0.5
        pixel[4..6].copy_from_slice(&0x0000u16.to_le_bytes()); // B 0.0
        pixel[6..8].copy_from_slice(&0x0000u16.to_le_bytes()); // A 0.0
        assert_eq!(iosurface_rgba16f_pixel_to_rgba8(&pixel), [255, 128, 0, 255]);
    }

    #[test]
    fn probe_iosurface_rgba16f_convert_rows() {
        // Probe gate (verify/iosurface-rgba16f): row
        // conversion honours the source stride, reads
        // unaligned sources safely, and refuses a
        // truncated buffer without touching the output.
        // 2x2 RGhA at a padded stride of 32 bytes per row.
        let mut src = vec![0xeeu8; 32 * 2];
        let put = |src: &mut [u8], x: usize, y: usize, rgba: [u16; 4]| {
            let at = y * 32 + x * 8;
            for (i, channel) in rgba.iter().enumerate() {
                src[at + i * 2..at + i * 2 + 2].copy_from_slice(&channel.to_le_bytes());
            }
        };
        put(&mut src, 0, 0, [0x3c00, 0x0000, 0x0000, 0x3c00]);
        put(&mut src, 1, 0, [0x0000, 0x3800, 0x0000, 0x3c00]);
        put(&mut src, 0, 1, [0x0000, 0x0000, 0x3400, 0x3c00]);
        put(&mut src, 1, 1, [0x4000, 0xbc00, 0x7e00, 0x0000]);
        let mut dst = vec![0u8; 2 * 2 * 4];
        iosurface_convert_rgba16f_to_rgba8(&src, 2, 2, 32, &mut dst).unwrap();
        assert_eq!(
            dst,
            vec![
                255, 0, 0, 255, // (1.0, 0, 0)
                0, 128, 0, 255, // (0, 0.5, 0)
                0, 0, 64, 255, // (0, 0, 0.25)
                255, 0, 0, 255, // (2.0 clamp, -1.0 clamp, NaN)
            ]
        );

        // The same pixels at an odd byte offset convert
        // identically: reads copy bytes out, so no
        // half-aligned load is involved.
        let mut shifted = vec![0xaau8];
        shifted.extend_from_slice(&src);
        let mut dst2 = vec![0u8; 2 * 2 * 4];
        iosurface_convert_rgba16f_to_rgba8(&shifted[1..], 2, 2, 32, &mut dst2).unwrap();
        assert_eq!(dst2, dst);

        // A buffer cut inside the final visible row is
        // refused, and the output keeps its old bytes.
        let mut dst3 = vec![0x5au8; 2 * 2 * 4];
        let needed = 32 + 16;
        assert_eq!(
            iosurface_convert_rgba16f_to_rgba8(&src[..needed - 1], 2, 2, 32, &mut dst3)
                .unwrap_err(),
            IOSurfaceFrontBufferError::Truncated {
                needed,
                alloc_size: needed - 1
            }
        );
        assert!(dst3.iter().all(|&b| b == 0x5a));
        // A narrow row stride refuses too.
        assert!(matches!(
            iosurface_convert_rgba16f_to_rgba8(&src, 2, 2, 15, &mut dst3),
            Err(IOSurfaceFrontBufferError::RowTooNarrow { .. })
        ));
    }

    #[test]
    fn probe_typed_properties_beside_string_api() {
        // Probe gate (verify/iokit-property-bytes): the
        // string API keeps working beside typed values,
        // property() answers None for non-strings, and
        // setting a key replaces its type wholesale.
        let mut service = service_with_typed_properties();
        assert_eq!(service.property("model"), Some("iPhone15,3"));
        assert_eq!(service.property("has-ane"), None);
        assert_eq!(
            service.typed_property("has-ane"),
            Some(&IOPropertyValue::Bool(true))
        );
        service.set_property("has-ane", "yes");
        assert_eq!(service.property("has-ane"), Some("yes"));
        let mut buffer = [0u8; 8];
        let count = service.get_property_bytes("has-ane", &mut buffer).unwrap();
        assert_eq!(&buffer[..count], b"yes\0");
        service.set_bool_property("model", false);
        assert_eq!(service.property("model"), None);
        let count = service.get_property_bytes("model", &mut buffer).unwrap();
        assert_eq!(&buffer[..count], b"No\0");
    }

    #[test]
    fn probe_registry_property_bytes_by_service_name() {
        // Probe gate (verify/iokit-property-bytes): the
        // registry accessor routes by service name; a
        // missing service is kIOReturnNotFound while a
        // missing property on a present service stays
        // kIOReturnNoResources.
        let mut reg = IORegistry::new();
        reg.register(service_with_typed_properties());
        let mut buffer = [0xaau8; 8];
        let count = reg
            .get_property_bytes("AppleARMPE", "has-ane", &mut buffer)
            .unwrap();
        assert_eq!(&buffer[..count], b"Yes\0");
        assert_eq!(
            reg.get_property_bytes("AppleARMPE", "no-such-key", &mut buffer),
            Err(KIO_RETURN_NO_RESOURCES)
        );
        assert_eq!(
            reg.get_property_bytes("Missing", "has-ane", &mut buffer),
            Err(KIO_RETURN_NOT_FOUND)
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
