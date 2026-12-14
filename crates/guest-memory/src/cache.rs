//! Cache maintenance for runtime-written executable bytes.
//!
//! Rule (research round 84, oracle i2D64 09a3bc2, MPL-2.0,
//! semantics only): any runtime write of executable bytes
//! flushes that range before the bytes can execute, and the
//! guest `sys_icache_invalidate` / `sys_dcache_flush` calls
//! do real maintenance instead of no-oping. A stub pool that
//! flushed only at image-load time executed stale lines for
//! late-allocated stubs and died silently; the fix is flushing
//! at write time, per range.
//!
//! On AArch64 the maintenance is by address at EL0: clean the
//! data cache to the point of unification (`dc cvau`), barrier,
//! invalidate the instruction cache (`ic ivau`), barrier,
//! `isb`. `sys_dcache_flush` cleans and invalidates to the
//! point of unification (`dc civac`) plus a barrier. The step
//! is 64 bytes, the architected minimum cache line size, so no
//! `CTR_EL0` read is needed; a larger real line only means some
//! lines are maintained twice. Under QEMU user mode these
//! instructions are no-ops: QEMU invalidates translated blocks
//! on writes.
//!
//! On non-AArch64 hosts the operations are typed no-ops:
//! x86_64 keeps instruction and data caches coherent, so there
//! is nothing to do, and the outcome says so (`performed:
//! false`) instead of pretending hardware work happened.

/// Largest range one maintenance call accepts. A guest asking
/// to flush more than this is passing a corrupt length, not a
/// code range: the whole guest heap region is 256 MiB.
pub const MAX_CACHE_RANGE: u64 = 1 << 30;

/// Cache line step for the maintenance loops.
const LINE: u64 = 64;

/// Which maintenance a call performs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheOp {
    /// Darwin `sys_icache_invalidate`: make written bytes
    /// executable-coherent (clean D to PoU, invalidate I).
    InvalidateICache,
    /// Darwin `sys_dcache_flush`: clean and invalidate D to
    /// PoU so another observer (DMA, another mapping) sees
    /// the written bytes.
    FlushDCache,
}

/// Why a maintenance call was refused before touching hardware.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheRefusal {
    /// Start address is null.
    NullStart,
    /// Length is zero.
    ZeroLength,
    /// Length exceeds [`MAX_CACHE_RANGE`].
    LengthTooLarge { len: u64, max: u64 },
    /// `start + len` wraps the address space.
    Overflow { start: u64, len: u64 },
    /// The guest range is not inside any known guest mapping,
    /// so the host must not issue maintenance for it: cache
    /// operations on an unmapped address can fault, and a
    /// guest-invented address must never reach them.
    UnknownGuestRange { start: u64, len: u64 },
}

impl std::fmt::Display for CacheRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CacheRefusal::NullStart => write!(f, "cache maintenance on a null start"),
            CacheRefusal::ZeroLength => write!(f, "cache maintenance with zero length"),
            CacheRefusal::LengthTooLarge { len, max } => {
                write!(f, "cache maintenance length {len} over the {max} bound")
            }
            CacheRefusal::Overflow { start, len } => {
                write!(f, "cache range {start:#x}+{len:#x} wraps")
            }
            CacheRefusal::UnknownGuestRange { start, len } => {
                write!(f, "cache range {start:#x}+{len:#x} is not guest-mapped")
            }
        }
    }
}

impl std::error::Error for CacheRefusal {}

/// What a maintenance call did.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CacheOutcome {
    pub op: CacheOp,
    /// Cache lines the range spans (64-byte step, start
    /// aligned down).
    pub lines: u64,
    /// True when real maintenance instructions ran (AArch64);
    /// false on hosts with coherent caches, where the call is
    /// a correct no-op.
    pub performed: bool,
}

/// Validate a maintenance range without touching hardware:
/// start non-null, length nonzero and bounded, no wrap.
/// Returns the line-aligned start and the line count.
pub fn validate_cache_range(start: u64, len: u64) -> Result<(u64, u64), CacheRefusal> {
    if start == 0 {
        return Err(CacheRefusal::NullStart);
    }
    if len == 0 {
        return Err(CacheRefusal::ZeroLength);
    }
    if len > MAX_CACHE_RANGE {
        return Err(CacheRefusal::LengthTooLarge {
            len,
            max: MAX_CACHE_RANGE,
        });
    }
    let end = start
        .checked_add(len)
        .ok_or(CacheRefusal::Overflow { start, len })?;
    let aligned = start & !(LINE - 1);
    let lines = (end - aligned).div_ceil(LINE);
    Ok((aligned, lines))
}

/// Run cache maintenance over a host range.
///
/// # Safety
/// `[start, start + len)` must be mapped host memory for the
/// whole call. Cache maintenance by address on an unmapped
/// address can fault on AArch64; callers serving guest
/// requests resolve the guest range against known mappings
/// first (see `BridgeCore::guest_cache_maintenance`).
pub unsafe fn maintain_cache(
    op: CacheOp,
    start: u64,
    len: u64,
) -> Result<CacheOutcome, CacheRefusal> {
    let (aligned, lines) = validate_cache_range(start, len)?;
    #[cfg(target_arch = "aarch64")]
    {
        // SAFETY: the caller guarantees the range is mapped;
        // the aligned start can sit up to 63 bytes before it,
        // inside the same page, so the first line is mapped
        // whenever the range start is.
        unsafe { maintain_aarch64(op, aligned, lines) };
        Ok(CacheOutcome {
            op,
            lines,
            performed: true,
        })
    }
    #[cfg(not(target_arch = "aarch64"))]
    {
        let _ = aligned;
        Ok(CacheOutcome {
            op,
            lines,
            performed: false,
        })
    }
}

/// Darwin `sys_icache_invalidate(start, len)`.
///
/// # Safety
/// Same contract as [`maintain_cache`].
pub unsafe fn sys_icache_invalidate(start: u64, len: u64) -> Result<CacheOutcome, CacheRefusal> {
    // SAFETY: forwarded contract.
    unsafe { maintain_cache(CacheOp::InvalidateICache, start, len) }
}

/// Darwin `sys_dcache_flush(start, len)`.
///
/// # Safety
/// Same contract as [`maintain_cache`].
pub unsafe fn sys_dcache_flush(start: u64, len: u64) -> Result<CacheOutcome, CacheRefusal> {
    // SAFETY: forwarded contract.
    unsafe { maintain_cache(CacheOp::FlushDCache, start, len) }
}

/// The flush-after-code-write seam: every runtime path that
/// writes executable bytes calls this on the written range
/// before the bytes can execute. Mapping creation and
/// protect-to-executable already flush through it; a future
/// late-allocated stub pool must too, at allocation time, not
/// at image-load time.
///
/// # Safety
/// Same contract as [`maintain_cache`].
pub unsafe fn flush_after_code_write(start: u64, len: u64) -> Result<CacheOutcome, CacheRefusal> {
    // SAFETY: forwarded contract.
    unsafe { sys_icache_invalidate(start, len) }
}

#[cfg(target_arch = "aarch64")]
unsafe fn maintain_aarch64(op: CacheOp, aligned: u64, lines: u64) {
    match op {
        CacheOp::InvalidateICache => {
            // Clean D to PoU first, barrier so the cleans are
            // visible, then invalidate I, barrier, and sync
            // the pipeline: the sequence __clear_cache uses.
            for i in 0..lines {
                let addr = aligned + i * LINE;
                // SAFETY: caller guarantees the range is mapped.
                unsafe {
                    core::arch::asm!(
                        "dc cvau, {addr}",
                        addr = in(reg) addr,
                        options(nostack, preserves_flags),
                    );
                }
            }
            // SAFETY: barrier, no memory operand.
            unsafe {
                core::arch::asm!("dsb ish", options(nostack, preserves_flags));
            }
            for i in 0..lines {
                let addr = aligned + i * LINE;
                // SAFETY: caller guarantees the range is mapped.
                unsafe {
                    core::arch::asm!(
                        "ic ivau, {addr}",
                        addr = in(reg) addr,
                        options(nostack, preserves_flags),
                    );
                }
            }
            // SAFETY: barriers, no memory operand.
            unsafe {
                core::arch::asm!("dsb ish", "isb", options(nostack, preserves_flags));
            }
        }
        CacheOp::FlushDCache => {
            for i in 0..lines {
                let addr = aligned + i * LINE;
                // SAFETY: caller guarantees the range is mapped.
                unsafe {
                    core::arch::asm!(
                        "dc civac, {addr}",
                        addr = in(reg) addr,
                        options(nostack, preserves_flags),
                    );
                }
            }
            // SAFETY: barrier, no memory operand.
            unsafe {
                core::arch::asm!("dsb ish", options(nostack, preserves_flags));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validate_refuses_null_zero_huge_and_wrapping() {
        assert_eq!(validate_cache_range(0, 64), Err(CacheRefusal::NullStart));
        assert_eq!(
            validate_cache_range(0x1000, 0),
            Err(CacheRefusal::ZeroLength)
        );
        assert_eq!(
            validate_cache_range(0x1000, MAX_CACHE_RANGE + 1),
            Err(CacheRefusal::LengthTooLarge {
                len: MAX_CACHE_RANGE + 1,
                max: MAX_CACHE_RANGE,
            })
        );
        assert_eq!(
            validate_cache_range(u64::MAX - 32, 64),
            Err(CacheRefusal::Overflow {
                start: u64::MAX - 32,
                len: 64,
            })
        );
        // Exactly at the bound is accepted.
        assert!(validate_cache_range(0x1000, MAX_CACHE_RANGE).is_ok());
    }

    #[test]
    fn validate_aligns_down_and_counts_lines() {
        // Unaligned start inside one line.
        assert_eq!(validate_cache_range(0x1040, 16), Ok((0x1040, 1)));
        assert_eq!(validate_cache_range(0x1041, 16), Ok((0x1040, 1)));
        // Crossing into the next line.
        assert_eq!(validate_cache_range(0x107f, 2), Ok((0x1040, 2)));
        // Page-sized range.
        assert_eq!(validate_cache_range(0x10000, 0x4000), Ok((0x10000, 256)));
    }

    #[test]
    fn maintain_reports_typed_outcome_and_refusals() {
        // A real mapped range: this test's own stack bytes.
        let buf = [0u8; 128];
        let start = buf.as_ptr() as u64 + 8;
        // SAFETY: buf is mapped for the call.
        let outcome = unsafe { sys_icache_invalidate(start, 64) }.unwrap();
        assert_eq!(outcome.op, CacheOp::InvalidateICache);
        assert!(outcome.lines >= 1);
        assert_eq!(outcome.performed, cfg!(target_arch = "aarch64"));
        // SAFETY: buf is mapped for the call.
        let outcome = unsafe { sys_dcache_flush(start, 64) }.unwrap();
        assert_eq!(outcome.op, CacheOp::FlushDCache);
        // SAFETY: refusals return before any hardware access.
        assert_eq!(
            unsafe { flush_after_code_write(0, 64) },
            Err(CacheRefusal::NullStart)
        );
        // SAFETY: refusals return before any hardware access.
        assert_eq!(
            unsafe { sys_icache_invalidate(0x1000, 0) },
            Err(CacheRefusal::ZeroLength)
        );
    }
}
