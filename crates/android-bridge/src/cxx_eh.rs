//! Guest C++ exception forwarding to the host C++ ABI.
//!
//! Semantics (oracle: i2D64, MPL-2.0; behavior only, code is
//! ours): guest throw/catch is guest-internal control flow, so
//! `__cxa_throw` must not be fatal by itself. The working shape
//! forwards the whole `__cxa_*` family to the host libc++abi
//! and registers each loaded image's `__TEXT,__eh_frame` with
//! the host unwinder, so native guest frames unwind into guest
//! landing pads and only a genuinely uncaught exception ends
//! the session.
//!
//! All-or-nothing rule: forwarding starts only when every
//! critical host entry point resolved AND a host
//! `__register_frame` equivalent exists AND at least one guest
//! `__eh_frame` is actually registered. Anything missing keeps
//! the legacy behavior (throw/rethrow/resume are dispatch
//! errors, personality continues unwind, allocation uses the
//! guest heap) — never a half-initialized forwarder, because a
//! host throw whose unwinder cannot see guest frames, or whose
//! exception object lacks the host header, terminates the
//! process instead of reaching a guest catch.
//!
//! Known limit: only `__eh_frame` is registered. Guest frames
//! described solely by compact unwind (`__TEXT,__unwind_info`)
//! stay invisible to the host unwinder until that table is
//! translated; such frames cannot be unwound through.

use std::collections::HashSet;
use std::ffi::c_void;
use std::sync::{Mutex, OnceLock};

pub type ThrowFn =
    unsafe extern "C" fn(*mut c_void, *mut c_void, Option<unsafe extern "C" fn(*mut c_void)>) -> !;
pub type AllocateExceptionFn = unsafe extern "C" fn(usize) -> *mut c_void;
pub type FreeExceptionFn = unsafe extern "C" fn(*mut c_void);
pub type BeginCatchFn = unsafe extern "C" fn(*mut c_void) -> *mut c_void;
pub type EndCatchFn = unsafe extern "C" fn();
pub type RethrowFn = unsafe extern "C" fn() -> !;
pub type PersonalityFn = unsafe extern "C" fn(i32, i32, u64, *mut c_void, *mut c_void) -> i32;
pub type UnwindResumeFn = unsafe extern "C" fn(*mut c_void) -> !;
pub type RegisterFrameFn = unsafe extern "C" fn(*const c_void);

/// Host entry points that must all resolve before any
/// forwarding. `__cxa_free_exception` rides with allocate (the
/// host header must be freed by its owner) and `_Unwind_Resume`
/// rides with throw (guest cleanup landing pads resume through
/// it); either one missing would strand a forwarded exception.
pub const CRITICAL_SYMBOLS: [&str; 8] = [
    "__cxa_throw",
    "__cxa_allocate_exception",
    "__cxa_free_exception",
    "__cxa_begin_catch",
    "__cxa_end_catch",
    "__cxa_rethrow",
    "__gxx_personality_v0",
    "_Unwind_Resume",
];

/// Resolved host libc++abi entry points. `register_frame` is
/// not part of the critical set for resolution, but readiness
/// requires it (see module docs).
#[derive(Clone, Copy)]
pub struct HostCxxAbi {
    pub throw: ThrowFn,
    pub allocate_exception: AllocateExceptionFn,
    pub free_exception: FreeExceptionFn,
    pub begin_catch: BeginCatchFn,
    pub end_catch: EndCatchFn,
    pub rethrow: RethrowFn,
    pub personality: PersonalityFn,
    pub unwind_resume: UnwindResumeFn,
    pub register_frame: Option<RegisterFrameFn>,
    pub deregister_frame: Option<RegisterFrameFn>,
}

/// Typed decline: the critical symbols that did not resolve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decline {
    pub missing: Vec<&'static str>,
}

impl std::fmt::Display for Decline {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "host C++ ABI missing: {}", self.missing.join(", "))
    }
}

/// Resolve the critical set through `lookup` (symbol name to
/// address, 0/absent = missing). All-or-nothing: one missing
/// critical symbol declines the whole set.
pub fn resolve_with(lookup: &dyn Fn(&str) -> Option<usize>) -> Result<HostCxxAbi, Decline> {
    let mut missing = Vec::new();
    let mut addr = |name: &'static str| match lookup(name) {
        Some(a) if a != 0 => a,
        _ => {
            missing.push(name);
            0
        }
    };
    let throw = addr("__cxa_throw");
    let allocate_exception = addr("__cxa_allocate_exception");
    let free_exception = addr("__cxa_free_exception");
    let begin_catch = addr("__cxa_begin_catch");
    let end_catch = addr("__cxa_end_catch");
    let rethrow = addr("__cxa_rethrow");
    let personality = addr("__gxx_personality_v0");
    let unwind_resume = addr("_Unwind_Resume");
    if !missing.is_empty() {
        return Err(Decline { missing });
    }
    // SAFETY: every critical address is non-zero here; the
    // caller vouches that lookup returns real host symbols of
    // the named functions.
    unsafe {
        Ok(HostCxxAbi {
            throw: std::mem::transmute::<usize, ThrowFn>(throw),
            allocate_exception: std::mem::transmute::<usize, AllocateExceptionFn>(
                allocate_exception,
            ),
            free_exception: std::mem::transmute::<usize, FreeExceptionFn>(free_exception),
            begin_catch: std::mem::transmute::<usize, BeginCatchFn>(begin_catch),
            end_catch: std::mem::transmute::<usize, EndCatchFn>(end_catch),
            rethrow: std::mem::transmute::<usize, RethrowFn>(rethrow),
            personality: std::mem::transmute::<usize, PersonalityFn>(personality),
            unwind_resume: std::mem::transmute::<usize, UnwindResumeFn>(unwind_resume),
            register_frame: lookup("__register_frame")
                .filter(|a| *a != 0)
                .map(|a| std::mem::transmute::<usize, RegisterFrameFn>(a)),
            deregister_frame: lookup("__deregister_frame")
                .filter(|a| *a != 0)
                .map(|a| std::mem::transmute::<usize, RegisterFrameFn>(a)),
        })
    }
}

/// Why forwarding is or is not live.
#[derive(Clone)]
pub enum ForwardState {
    Ready(HostCxxAbi),
    /// Critical host symbols missing.
    Declined(Decline),
    /// ABI resolved but no host `__register_frame` equivalent:
    /// guest frames would be invisible to the host unwinder.
    NoEhFrameRegistration,
    /// `IOS_RUNTIME_CXX_EH=0`.
    Disabled,
}

impl ForwardState {
    pub fn reason(&self) -> String {
        match self {
            ForwardState::Ready(_) => "ready".to_string(),
            ForwardState::Declined(d) => d.to_string(),
            ForwardState::NoEhFrameRegistration => {
                "no host __register_frame equivalent".to_string()
            }
            ForwardState::Disabled => "disabled by IOS_RUNTIME_CXX_EH=0".to_string(),
        }
    }
}

/// Pure classification, split from host lookup for probing.
pub fn classify(lookup: &dyn Fn(&str) -> Option<usize>, disabled: bool) -> ForwardState {
    if disabled {
        return ForwardState::Disabled;
    }
    match resolve_with(lookup) {
        Err(d) => ForwardState::Declined(d),
        Ok(abi) if abi.register_frame.is_none() => ForwardState::NoEhFrameRegistration,
        Ok(abi) => ForwardState::Ready(abi),
    }
}

/// Dispatch routing for the exception family.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    Forward,
    Legacy,
}

/// Forward only when ready AND at least one guest `__eh_frame`
/// is registered; with none registered the host unwinder
/// cannot find guest landing pads, so the legacy fatal path
/// (a dispatch error that ends the session cleanly) wins over
/// a host terminate.
pub fn route(state: &ForwardState, registered_eh_frames: usize) -> Route {
    match state {
        ForwardState::Ready(_) if registered_eh_frames > 0 => Route::Forward,
        _ => Route::Legacy,
    }
}

// --- __eh_frame location and registration ---

/// One Mach-O section as the locator needs it (preferred
/// vmaddr, before slide).
#[derive(Debug, Clone, Copy)]
pub struct SectionSpan<'a> {
    pub segment: &'a str,
    pub name: &'a str,
    pub addr: u64,
    pub size: u64,
    pub segment_vmaddr: u64,
    pub segment_vmsize: u64,
}

/// A bounds-checked runtime `__eh_frame` range.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct EhFrameRange {
    pub start: u64,
    pub len: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EhFrameError {
    /// Zero start, sub-entry length, or unaligned start.
    InvalidRange { start: u64, len: u64 },
    /// Range wraps past the top of the address space.
    Overflow { start: u64, len: u64 },
    /// Section escapes its segment, or blob escapes its image.
    OutOfBounds { start: u64, len: u64 },
}

impl std::fmt::Display for EhFrameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EhFrameError::InvalidRange { start, len } => {
                write!(f, "invalid __eh_frame range {start:#x}+{len:#x}")
            }
            EhFrameError::Overflow { start, len } => {
                write!(f, "__eh_frame range {start:#x}+{len:#x} overflows")
            }
            EhFrameError::OutOfBounds { start, len } => {
                write!(f, "__eh_frame range {start:#x}+{len:#x} out of bounds")
            }
        }
    }
}

fn check_range(start: u64, len: u64) -> Result<EhFrameRange, EhFrameError> {
    // A CIE/FDE entry starts with a 4-byte length; anything
    // shorter, a null start, or a start off the 4-byte grid
    // cannot be an eh_frame the unwinder may walk.
    if start == 0 || len < 4 || start % 4 != 0 {
        return Err(EhFrameError::InvalidRange { start, len });
    }
    if start.checked_add(len).is_none() {
        return Err(EhFrameError::Overflow { start, len });
    }
    Ok(EhFrameRange { start, len })
}

/// Locate `__TEXT,__eh_frame` among an image's sections and
/// slide it to its runtime address. `Ok(None)` when the image
/// has no (or an empty) `__eh_frame` — compact-unwind-only
/// images land here, which is a fact, not an error.
pub fn locate_in_sections<'a>(
    sections: impl Iterator<Item = SectionSpan<'a>>,
    slide: u64,
) -> Result<Option<EhFrameRange>, EhFrameError> {
    for s in sections {
        if s.segment != "__TEXT" || s.name != "__eh_frame" {
            continue;
        }
        if s.size == 0 {
            return Ok(None);
        }
        let seg_end =
            s.segment_vmaddr
                .checked_add(s.segment_vmsize)
                .ok_or(EhFrameError::Overflow {
                    start: s.segment_vmaddr,
                    len: s.segment_vmsize,
                })?;
        let sec_end = s.addr.checked_add(s.size).ok_or(EhFrameError::Overflow {
            start: s.addr,
            len: s.size,
        })?;
        if s.addr < s.segment_vmaddr || sec_end > seg_end {
            return Err(EhFrameError::OutOfBounds {
                start: s.addr,
                len: s.size,
            });
        }
        let start = s.addr.checked_add(slide).ok_or(EhFrameError::Overflow {
            start: s.addr,
            len: slide,
        })?;
        return check_range(start, s.size).map(Some);
    }
    Ok(None)
}

/// Accept an `__eh_frame` blob at a runtime address, checked
/// against the containing image's runtime bounds.
pub fn validate_blob(
    base: u64,
    len: u64,
    image_start: u64,
    image_len: u64,
) -> Result<EhFrameRange, EhFrameError> {
    let range = check_range(base, len)?;
    let image_end = image_start
        .checked_add(image_len)
        .ok_or(EhFrameError::Overflow {
            start: image_start,
            len: image_len,
        })?;
    if base < image_start || base + len > image_end {
        return Err(EhFrameError::OutOfBounds { start: base, len });
    }
    Ok(range)
}

/// Locate `__TEXT,__eh_frame` in a parsed image.
pub fn locate_eh_frame(
    image: &macho_parser::MachOImage,
    slide: u64,
) -> Result<Option<EhFrameRange>, EhFrameError> {
    locate_in_sections(
        image.segments.iter().flat_map(|seg| {
            seg.sections.iter().map(move |sec| SectionSpan {
                segment: &seg.name,
                name: &sec.name,
                addr: sec.addr,
                size: sec.size,
                segment_vmaddr: seg.vmaddr,
                segment_vmsize: seg.vmsize,
            })
        }),
        slide,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RegisterOutcome {
    Registered,
    AlreadyRegistered,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RegisterError {
    NoHostRegisterFrame,
    Invalid(EhFrameError),
}

impl std::fmt::Display for RegisterError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RegisterError::NoHostRegisterFrame => {
                write!(f, "no host __register_frame equivalent")
            }
            RegisterError::Invalid(e) => write!(f, "{e}"),
        }
    }
}

/// Registered ranges, so a range is handed to the host
/// unwinder exactly once (double registration corrupts the
/// libgcc frame list).
#[derive(Default)]
pub struct EhFrameRegistry {
    registered: HashSet<EhFrameRange>,
}

impl EhFrameRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.registered.len()
    }

    pub fn is_empty(&self) -> bool {
        self.registered.is_empty()
    }

    pub fn register(
        &mut self,
        abi: &HostCxxAbi,
        range: EhFrameRange,
    ) -> Result<RegisterOutcome, RegisterError> {
        let range = check_range(range.start, range.len).map_err(RegisterError::Invalid)?;
        if self.registered.contains(&range) {
            return Ok(RegisterOutcome::AlreadyRegistered);
        }
        let register = abi
            .register_frame
            .ok_or(RegisterError::NoHostRegisterFrame)?;
        // SAFETY: range was bounds-checked by the locator/blob
        // validation and names a live guest mapping the caller
        // keeps mapped for the session.
        unsafe { register(range.start as *const c_void) };
        self.registered.insert(range);
        Ok(RegisterOutcome::Registered)
    }

    pub fn deregister(&mut self, abi: &HostCxxAbi, range: EhFrameRange) -> bool {
        if !self.registered.remove(&range) {
            return false;
        }
        if let Some(deregister) = abi.deregister_frame {
            // SAFETY: this range was registered above.
            unsafe { deregister(range.start as *const c_void) };
        }
        true
    }
}

// --- host resolution (once) ---

fn host_lookup(name: &str) -> Option<usize> {
    #[cfg(unix)]
    {
        use std::ffi::CString;
        let cname = CString::new(name).ok()?;
        // SAFETY: dlsym with a valid C string; RTLD_DEFAULT
        // searches the global scope (our own linked unwinder
        // and C++ ABI when present).
        let sym = unsafe { libc::dlsym(libc::RTLD_DEFAULT, cname.as_ptr()) };
        if !sym.is_null() {
            return Some(sym as usize);
        }
        // Not in global scope: try the usual C++ runtime
        // libraries by name. Handles are leaked on purpose —
        // resolved pointers must stay valid for the process.
        for lib in [
            "libc++_shared.so",
            "libc++abi.so",
            "libstdc++.so",
            "libc++abi.so.1",
            "libstdc++.so.6",
        ] {
            let clib = CString::new(lib).ok()?;
            let handle = unsafe { libc::dlopen(clib.as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL) };
            if handle.is_null() {
                continue;
            }
            let sym = unsafe { libc::dlsym(handle, cname.as_ptr()) };
            if !sym.is_null() {
                return Some(sym as usize);
            }
        }
        None
    }
    #[cfg(not(unix))]
    {
        let _ = name;
        None
    }
}

/// The process-wide forwarding state, resolved once.
pub fn forwarding_state() -> &'static ForwardState {
    static STATE: OnceLock<ForwardState> = OnceLock::new();
    STATE.get_or_init(|| {
        let disabled = matches!(std::env::var("IOS_RUNTIME_CXX_EH"), Ok(v) if v == "0");
        classify(&host_lookup, disabled)
    })
}

fn registry() -> &'static Mutex<EhFrameRegistry> {
    static REGISTRY: OnceLock<Mutex<EhFrameRegistry>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(EhFrameRegistry::new()))
}

pub fn registered_eh_frame_count() -> usize {
    registry().lock().map(|r| r.len()).unwrap_or(0)
}

/// Deregister every guest `__eh_frame` range. Session
/// teardown calls this before the guest mappings unmap:
/// ranges register at fixed guest slides, so a stale entry
/// would make the next session's identical range read as
/// already registered and keep the host unwinder pointing
/// at the previous session's bytes. Returns ranges removed.
pub fn deregister_all_guest_eh_frames() -> usize {
    let abi = match forwarding_state() {
        ForwardState::Ready(abi) => *abi,
        _ => return 0,
    };
    let Ok(mut reg) = registry().lock() else {
        return 0;
    };
    let ranges: Vec<EhFrameRange> = reg.registered.iter().copied().collect();
    let mut removed = 0;
    for range in ranges {
        if reg.deregister(&abi, range) {
            removed += 1;
        }
    }
    removed
}

/// The ABI to forward through right now, or `None` for the
/// legacy path. This is the single gate dispatch consults.
pub fn forwarding_abi() -> Option<HostCxxAbi> {
    match forwarding_state() {
        ForwardState::Ready(abi)
            if route(forwarding_state(), registered_eh_frame_count()) == Route::Forward =>
        {
            Some(*abi)
        }
        _ => None,
    }
}

/// What happened when an image was offered for registration.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImageRegistration {
    Registered(EhFrameRange),
    AlreadyRegistered(EhFrameRange),
    /// No `__TEXT,__eh_frame` in this image.
    NoEhFrameSection,
    /// Forwarding is not ready; nothing was registered.
    Declined(String),
    Invalid(EhFrameError),
}

/// Register one loaded image's `__eh_frame` at launch.
/// Best-effort by contract: the outcome is reported, launch
/// never fails on it, and a declined state registers nothing.
pub fn register_image_eh_frame(image: &macho_parser::MachOImage, slide: u64) -> ImageRegistration {
    let abi = match forwarding_state() {
        ForwardState::Ready(abi) => *abi,
        other => return ImageRegistration::Declined(other.reason()),
    };
    let range = match locate_eh_frame(image, slide) {
        Ok(Some(range)) => range,
        Ok(None) => return ImageRegistration::NoEhFrameSection,
        Err(e) => return ImageRegistration::Invalid(e),
    };
    let mut reg = match registry().lock() {
        Ok(reg) => reg,
        Err(_) => return ImageRegistration::Declined("registry lock poisoned".into()),
    };
    match reg.register(&abi, range) {
        Ok(RegisterOutcome::Registered) => ImageRegistration::Registered(range),
        Ok(RegisterOutcome::AlreadyRegistered) => ImageRegistration::AlreadyRegistered(range),
        Err(e) => ImageRegistration::Declined(e.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    // Fake host symbols: distinct non-zero addresses. The
    // resolution core never calls them in these tests.
    fn fake_addr(name: &str) -> usize {
        0x1000
            + CRITICAL_SYMBOLS
                .iter()
                .position(|s| *s == name)
                .unwrap_or(99)
                * 0x10
    }

    fn full_lookup(name: &str) -> Option<usize> {
        match name {
            "__register_frame" => Some(0x9000),
            "__deregister_frame" => Some(0x9010),
            _ if CRITICAL_SYMBOLS.contains(&name) => Some(fake_addr(name)),
            _ => None,
        }
    }

    #[test]
    fn critical_set_all_present_resolves() {
        let abi = resolve_with(&full_lookup).expect("full set resolves");
        assert!(abi.register_frame.is_some());
        assert!(matches!(
            classify(&full_lookup, false),
            ForwardState::Ready(_)
        ));
    }

    #[test]
    fn any_missing_critical_symbol_declines_whole_set() {
        for missing in CRITICAL_SYMBOLS {
            let lookup = |name: &str| {
                if name == missing {
                    None
                } else {
                    full_lookup(name)
                }
            };
            let decline = resolve_with(&lookup).err().expect("one missing declines");
            assert_eq!(decline.missing, vec![missing]);
            assert!(matches!(
                classify(&lookup, false),
                ForwardState::Declined(_)
            ));
            assert_eq!(route(&classify(&lookup, false), 3), Route::Legacy);
        }
    }

    #[test]
    fn zero_address_counts_as_missing() {
        let lookup = |name: &str| {
            if name == "__cxa_throw" {
                Some(0)
            } else {
                full_lookup(name)
            }
        };
        assert_eq!(
            resolve_with(&lookup).err().expect("zero declines").missing,
            vec!["__cxa_throw"]
        );
    }

    #[test]
    fn missing_register_frame_is_not_ready() {
        let lookup = |name: &str| {
            if name == "__register_frame" {
                None
            } else {
                full_lookup(name)
            }
        };
        // Resolution succeeds; readiness does not.
        assert!(resolve_with(&lookup).is_ok());
        let state = classify(&lookup, false);
        assert!(matches!(state, ForwardState::NoEhFrameRegistration));
        assert_eq!(route(&state, 3), Route::Legacy);
    }

    #[test]
    fn disabled_never_forwards() {
        let state = classify(&full_lookup, true);
        assert!(matches!(state, ForwardState::Disabled));
        assert_eq!(route(&state, 3), Route::Legacy);
    }

    #[test]
    fn route_needs_a_registered_eh_frame() {
        let state = classify(&full_lookup, false);
        assert_eq!(route(&state, 0), Route::Legacy);
        assert_eq!(route(&state, 1), Route::Forward);
    }

    fn span<'a>(segment: &'a str, name: &'a str, addr: u64, size: u64) -> SectionSpan<'a> {
        SectionSpan {
            segment,
            name,
            addr,
            size,
            segment_vmaddr: 0x1_0000_0000,
            segment_vmsize: 0x10_0000,
        }
    }

    #[test]
    fn locate_slides_eh_frame() {
        let sections = [
            span("__TEXT", "__text", 0x1_0000_4000, 0x8000),
            span("__TEXT", "__eh_frame", 0x1_0001_0000, 0x240),
            span("__DATA", "__eh_frame", 0x1_0002_0000, 0x100),
        ];
        let range = locate_in_sections(sections.into_iter(), 0x4000_0000)
            .expect("valid")
            .expect("present");
        assert_eq!(
            range,
            EhFrameRange {
                start: 0x1_4001_0000,
                len: 0x240
            }
        );
    }

    #[test]
    fn locate_absent_or_empty_is_none() {
        let sections = [span("__TEXT", "__unwind_info", 0x1_0001_0000, 0x240)];
        assert_eq!(
            locate_in_sections(sections.into_iter(), 0).expect("valid"),
            None
        );
        let sections = [span("__TEXT", "__eh_frame", 0x1_0001_0000, 0)];
        assert_eq!(
            locate_in_sections(sections.into_iter(), 0).expect("valid"),
            None
        );
    }

    #[test]
    fn locate_rejects_section_escaping_segment() {
        // Starts inside __TEXT, runs past its end.
        let sections = [span("__TEXT", "__eh_frame", 0x1_000f_ff00, 0x200)];
        assert!(matches!(
            locate_in_sections(sections.into_iter(), 0),
            Err(EhFrameError::OutOfBounds { .. })
        ));
        // Starts before the segment.
        let sections = [span("__TEXT", "__eh_frame", 0x0_ffff_0000, 0x100)];
        assert!(matches!(
            locate_in_sections(sections.into_iter(), 0),
            Err(EhFrameError::OutOfBounds { .. })
        ));
    }

    #[test]
    fn locate_rejects_overflow_and_bad_ranges() {
        let mut s = span("__TEXT", "__eh_frame", 0x1_0001_0000, 0x100);
        s.segment_vmaddr = u64::MAX - 0x10;
        s.segment_vmsize = 0x100;
        assert!(matches!(
            locate_in_sections([s].into_iter(), 0),
            Err(EhFrameError::Overflow { .. })
        ));
        // Slide pushes the start off the top.
        let sections = [span("__TEXT", "__eh_frame", 0x1_0001_0000, 0x100)];
        assert!(matches!(
            locate_in_sections(sections.into_iter(), u64::MAX),
            Err(EhFrameError::Overflow { .. })
        ));
        // Sub-entry length.
        let sections = [span("__TEXT", "__eh_frame", 0x1_0001_0000, 2)];
        assert!(matches!(
            locate_in_sections(sections.into_iter(), 0),
            Err(EhFrameError::InvalidRange { .. })
        ));
        // Unaligned start.
        let sections = [span("__TEXT", "__eh_frame", 0x1_0001_0002, 0x100)];
        assert!(matches!(
            locate_in_sections(sections.into_iter(), 0),
            Err(EhFrameError::InvalidRange { .. })
        ));
    }

    #[test]
    fn blob_must_stay_inside_image() {
        assert_eq!(
            validate_blob(0x5000, 0x100, 0x4000, 0x4000).expect("inside"),
            EhFrameRange {
                start: 0x5000,
                len: 0x100
            }
        );
        assert!(matches!(
            validate_blob(0x3000, 0x100, 0x4000, 0x4000),
            Err(EhFrameError::OutOfBounds { .. })
        ));
        assert!(matches!(
            validate_blob(0x7f00, 0x200, 0x4000, 0x4000),
            Err(EhFrameError::OutOfBounds { .. })
        ));
        assert!(matches!(
            validate_blob(0, 0x100, 0, 0x4000),
            Err(EhFrameError::InvalidRange { .. })
        ));
    }

    static REGISTER_CALLS: AtomicUsize = AtomicUsize::new(0);
    static LAST_REGISTERED: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "C" fn fake_register_frame(p: *const c_void) {
        REGISTER_CALLS.fetch_add(1, Ordering::SeqCst);
        LAST_REGISTERED.store(p as usize, Ordering::SeqCst);
    }

    fn abi_with_register(register: Option<RegisterFrameFn>) -> HostCxxAbi {
        let mut abi = resolve_with(&full_lookup).expect("resolves");
        abi.register_frame = register;
        abi
    }

    #[test]
    fn register_calls_host_once_per_range() {
        REGISTER_CALLS.store(0, Ordering::SeqCst);
        let abi = abi_with_register(Some(fake_register_frame));
        let mut reg = EhFrameRegistry::new();
        let range = EhFrameRange {
            start: 0x1_4001_0000,
            len: 0x240,
        };
        assert_eq!(
            reg.register(&abi, range).expect("registers"),
            RegisterOutcome::Registered
        );
        assert_eq!(REGISTER_CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(LAST_REGISTERED.load(Ordering::SeqCst), 0x1_4001_0000);
        assert_eq!(
            reg.register(&abi, range).expect("again"),
            RegisterOutcome::AlreadyRegistered
        );
        assert_eq!(REGISTER_CALLS.load(Ordering::SeqCst), 1);
        assert_eq!(reg.len(), 1);
    }

    #[test]
    fn register_without_host_fn_refuses_typed() {
        let abi = abi_with_register(None);
        let mut reg = EhFrameRegistry::new();
        let range = EhFrameRange {
            start: 0x5000,
            len: 0x100,
        };
        assert_eq!(
            reg.register(&abi, range),
            Err(RegisterError::NoHostRegisterFrame)
        );
        assert!(reg.is_empty());
    }

    static INVALID_REGISTER_CALLS: AtomicUsize = AtomicUsize::new(0);
    unsafe extern "C" fn fake_register_frame_invalid(_p: *const c_void) {
        INVALID_REGISTER_CALLS.fetch_add(1, Ordering::SeqCst);
    }

    #[test]
    fn register_rejects_invalid_range_before_host_call() {
        INVALID_REGISTER_CALLS.store(0, Ordering::SeqCst);
        let abi = abi_with_register(Some(fake_register_frame_invalid));
        let mut reg = EhFrameRegistry::new();
        assert!(matches!(
            reg.register(
                &abi,
                EhFrameRange {
                    start: 0,
                    len: 0x100
                }
            ),
            Err(RegisterError::Invalid(_))
        ));
        assert_eq!(INVALID_REGISTER_CALLS.load(Ordering::SeqCst), 0);
        assert!(reg.is_empty());
    }
}
