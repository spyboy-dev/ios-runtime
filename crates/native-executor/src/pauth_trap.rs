//! Trap-time arm64e PAuth / RCpc handling for guest code that
//! appears after load (JIT output, self-generated code): the
//! extension to the `counter_emulation` SIGILL handler the
//! wiring assessment (`docs/pauth-sigill-wiring-assessment.md`)
//! designed once the RX range owner and the HLE real-mapping
//! path landed.
//!
//! Load-time rewriting still covers every image the loader and
//! dlopen staging produce. This path covers the rest: a guest
//! instruction the host CPU cannot execute (no FEAT_PAuth /
//! FEAT_LRCPC, Snapdragon 720G class) traps SIGILL, or SIGSEGV
//! where the authentication/branch form faults that way, and
//! the handler rewrites the one word in place to its plain
//! equivalent and resumes at the same PC. Semantics are the
//! load-time ones, because the decoder is shared
//! (`guest_memory::isa::plain_equivalent`): `pac*` / `aut*` /
//! `xpac*` become `nop` (identity: every pointer is plain when
//! PAC forms are rewritten, fixups stored unsigned), `braa` /
//! `blraa` become `br` / `blr`, `retaa` becomes `ret`, `ldraa`
//! and the RCpc loads become their plain loads. Forms with no
//! plain equivalent (`pacga`, `stlur`, out-of-range `ldraa`)
//! chain to the previous disposition; there is no emulation
//! fallback. HINT-space forms (`paciasp` and friends) execute
//! as NOP without FEAT_PAuth and never trap, so a trap there
//! is not ours and chains.
//!
//! Safety gates, in handler order:
//! - Off unless `IOS_RUNTIME_PAUTH_TRAP` is `1` / `true` /
//!   `yes` at install time. The in-handler RX->RW->RX
//!   `mprotect` toggle is unproven under Android SELinux/W^X
//!   on the Snapdragon 720G target, so production behaviour is
//!   unchanged until that device proof lands and the gate is
//!   flipped deliberately. The SIGSEGV half is not even
//!   installed while the gate is off.
//! - The fault PC must be in the guest RX range table
//!   (`guest_memory::rx_ranges`, registered by `RealMapping`
//!   and the HLE mapping path, forgotten on protect/unmap)
//!   before the instruction word is read. Host PCs chain
//!   untouched; an unchecked PC is never dereferenced.
//! - SIGSEGV is only ours when the fault address is the PC
//!   itself (instruction-side trap), never for a data fault in
//!   guest code.
//! - Only families the host cannot execute are rewritten
//!   (`IsaRewriteOptions::for_host`, cached at install). On a
//!   FEAT_PAuth host an `autia` trap is a real authentication
//!   failure and must chain, not become `nop`.
//! - Any `mprotect` failure chains. If the restore to RX
//!   fails the word is already rewritten and the page is left
//!   RW; chaining hands the fault to the crash disposition
//!   instead of resuming into a non-executable page.
//!
//! The handler path is async-signal-safe: atomic loads, the
//! lock-free RX table scan, one volatile word read/store,
//! `mprotect`, and cache maintenance. No allocation, no locks,
//! no env or sysconf reads (gate, options, and granule are
//! cached at install in normal context). Guest entry is
//! serialized, so no second guest thread traps on the same
//! page while it is toggled writable; that invariant is
//! load-bearing here, as the assessment notes.

use core::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use guest_memory::isa::{plain_equivalent, IsaCounter, IsaRewriteOptions};

/// Env gate read once at handler install. Anything other than
/// an explicit affirmative leaves trap-time rewriting off.
pub const PAUTH_TRAP_ENV: &str = "IOS_RUNTIME_PAUTH_TRAP";

/// Which signal delivered the trap. Only these two are ever
/// consulted; everything else chains in the caller.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrapSignal {
    Sigill,
    Sigsegv,
}

/// Why a trap chains to the previous disposition instead of
/// rewriting. Every variant is a fail-closed outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChainReason {
    /// Gate off at install: production default until the
    /// on-device SELinux toggle proof lands.
    GateOff,
    /// PC is null or not instruction-aligned.
    InvalidPc,
    /// SIGSEGV whose fault address is not the PC (or is
    /// unknown): a data fault, not an instruction trap.
    DataFault,
    /// PC is not in a registered private guest RX range:
    /// host code, or guest code whose registration is gone.
    PcNotGuestRx,
    /// The instruction word was not read (precheck refused).
    WordUnavailable,
    /// Not a PAuth/RCpc form under the cached host options,
    /// including a family this host executes natively.
    NotPauthOrRcpc,
    /// A PAuth/RCpc form with no single-instruction plain
    /// equivalent (`pacga`, `stlur`, out-of-range `ldraa`).
    NoPlainEquivalent(&'static str),
}

/// The handler decision for one trap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrapDecision {
    /// Rewrite the word at the PC to `replacement` in place
    /// and resume at the same PC.
    Rewrite { replacement: u32, kind: IsaCounter },
    /// Hand the trap to the previous disposition unchanged.
    Chain(ChainReason),
}

/// Whether an env value enables trap-time rewriting. Pure so
/// host tests pin the gate without touching the process env.
pub fn gate_from_env_value(value: Option<&str>) -> bool {
    matches!(value, Some(v) if ["1", "true", "yes"]
        .iter()
        .any(|on| v.trim().eq_ignore_ascii_case(on)))
}

/// Precheck that must pass before the handler may read the
/// instruction word at `pc`. This is the range-check-first
/// rule: gate on, plausible PC, SIGSEGV faulting at the PC,
/// and the PC inside a registered guest RX range.
pub fn may_read_word(
    signal: TrapSignal,
    pc: u64,
    fault_addr: Option<u64>,
    in_guest_rx: bool,
    gate_on: bool,
) -> Result<(), ChainReason> {
    if !gate_on {
        return Err(ChainReason::GateOff);
    }
    if pc == 0 || pc % 4 != 0 {
        return Err(ChainReason::InvalidPc);
    }
    if signal == TrapSignal::Sigsegv && fault_addr != Some(pc) {
        return Err(ChainReason::DataFault);
    }
    if !in_guest_rx {
        return Err(ChainReason::PcNotGuestRx);
    }
    Ok(())
}

/// Decide one trap. `word` is the instruction at `pc`, read
/// by the caller only after [`may_read_word`] passed; passing
/// `None` models that refusal and chains. Pure and
/// signal-safe: the shared decoder plus the precheck.
pub fn decide(
    signal: TrapSignal,
    pc: u64,
    fault_addr: Option<u64>,
    in_guest_rx: bool,
    word: Option<u32>,
    gate_on: bool,
    options: IsaRewriteOptions,
) -> TrapDecision {
    if let Err(reason) = may_read_word(signal, pc, fault_addr, in_guest_rx, gate_on) {
        return TrapDecision::Chain(reason);
    }
    let Some(word) = word else {
        return TrapDecision::Chain(ChainReason::WordUnavailable);
    };
    match plain_equivalent(word, options) {
        Some(Ok((replacement, kind))) => TrapDecision::Rewrite { replacement, kind },
        Some(Err(name)) => TrapDecision::Chain(ChainReason::NoPlainEquivalent(name)),
        None => TrapDecision::Chain(ChainReason::NotPauthOrRcpc),
    }
}

/// The host granule span containing `pc` for the protection
/// toggle: `(base, len)`. `granule` is the host page size
/// cached at install (4 KB or 16 KB on Android); anything
/// that is not a power of two at least one instruction wide
/// is refused. The writable window is the whole granule, as
/// the assessment records.
pub fn granule_span(pc: u64, granule: u64) -> Option<(u64, u64)> {
    if pc == 0 || granule < 4 || !granule.is_power_of_two() {
        return None;
    }
    Some((pc & !(granule - 1), granule))
}

static GATE_ON: AtomicBool = AtomicBool::new(false);
static OPT_PAC: AtomicBool = AtomicBool::new(false);
static OPT_RCPC: AtomicBool = AtomicBool::new(false);
static GRANULE: AtomicUsize = AtomicUsize::new(4096);
static REWRITTEN: AtomicU64 = AtomicU64::new(0);
static CHAINED: AtomicU64 = AtomicU64::new(0);

/// Cache gate, host options, and granule from the env and
/// host probes. Normal context only (handler install); the
/// handler itself reads only the atomics. Returns the gate.
pub fn configure_from_env() -> bool {
    let gate = gate_from_env_value(std::env::var(PAUTH_TRAP_ENV).ok().as_deref());
    let options = IsaRewriteOptions::for_host();
    OPT_PAC.store(options.pac, Ordering::SeqCst);
    OPT_RCPC.store(options.rcpc, Ordering::SeqCst);
    GRANULE.store(host_granule(), Ordering::SeqCst);
    GATE_ON.store(gate, Ordering::SeqCst);
    gate
}

fn host_granule() -> usize {
    #[cfg(unix)]
    {
        // SAFETY: sysconf with a valid name; -1 on error.
        let page = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        if page >= 4096 && (page as usize).is_power_of_two() {
            return page as usize;
        }
    }
    4096
}

/// Whether trap-time rewriting was enabled at install.
pub fn gate_on() -> bool {
    GATE_ON.load(Ordering::SeqCst)
}

/// The host rewrite options cached at install.
pub fn cached_options() -> IsaRewriteOptions {
    IsaRewriteOptions {
        pac: OPT_PAC.load(Ordering::SeqCst),
        rcpc: OPT_RCPC.load(Ordering::SeqCst),
    }
}

/// Words rewritten in place by the handler in this process.
pub fn rewrite_count() -> u64 {
    REWRITTEN.load(Ordering::Relaxed)
}

/// Traps the pauth path chained (gate off included only when
/// the handler consulted it; see `counter_emulation`).
pub fn chain_count() -> u64 {
    CHAINED.load(Ordering::Relaxed)
}

// Called from the aarch64 handler only.
#[cfg_attr(not(all(unix, target_arch = "aarch64")), allow(dead_code))]
pub(crate) fn note_rewritten() {
    REWRITTEN.fetch_add(1, Ordering::Relaxed);
}

// Called from the aarch64 handler only.
#[cfg_attr(not(all(unix, target_arch = "aarch64")), allow(dead_code))]
pub(crate) fn note_chained() {
    CHAINED.fetch_add(1, Ordering::Relaxed);
}

/// Rewrite the word at `pc` in place: toggle its granule
/// RX->RW, store, flush caches, restore RX. Returns false on
/// any `mprotect` failure; the caller then chains. A failed
/// first toggle changes nothing; a failed restore leaves the
/// rewritten word on an RW page (see module docs).
///
/// # Safety
/// `pc` must be a 4-byte-aligned address inside a registered
/// guest RX range whose word the caller decoded, guest entry
/// must be serialized so no other thread executes the granule
/// while it is writable, and the caller must be the signal
/// handler (or a test standing in for it) for a trap at `pc`.
#[cfg(all(unix, target_arch = "aarch64"))]
pub(crate) unsafe fn rewrite_in_place(pc: u64, replacement: u32) -> bool {
    let Some((base, len)) = granule_span(pc, GRANULE.load(Ordering::SeqCst) as u64) else {
        return false;
    };
    let base = base as *mut libc::c_void;
    let len = len as libc::size_t;
    // SAFETY: mprotect is async-signal-safe; base/len are the
    // granule span of a verified guest RX pc.
    unsafe {
        if libc::mprotect(base, len, libc::PROT_READ | libc::PROT_WRITE) != 0 {
            return false;
        }
        core::ptr::write_volatile(pc as *mut u32, replacement);
        // Publish the store to the instruction cache before
        // the page becomes executable again.
        core::arch::asm!(
            "dc cvau, {p}",
            "dsb ish",
            "ic ivau, {p}",
            "dsb ish",
            "isb",
            p = in(reg) pc,
            options(nostack)
        );
        libc::mprotect(base, len, libc::PROT_READ | libc::PROT_EXEC) == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use guest_memory::isa::NOP;

    const PC: u64 = 0x40_0000;
    const ALL: IsaRewriteOptions = IsaRewriteOptions::ALL;

    fn rewrite(word: u32) -> TrapDecision {
        decide(TrapSignal::Sigill, PC, None, true, Some(word), true, ALL)
    }

    #[test]
    fn pac_aut_xpac_rewrite_to_identity_nop() {
        // pacia x0, x1 / autia x0, x1 / xpaci x0 / xpacd x0,
        // plus the B-key and data-key register forms.
        for (word, kind) in [
            (0xdac1_0020, IsaCounter::Sign),
            (0xdac1_0420, IsaCounter::Sign), // pacib x0, x1
            (0xdac1_0820, IsaCounter::Sign), // pacda x0, x1
            (0xdac1_1020, IsaCounter::Auth),
            (0xdac1_1420, IsaCounter::Auth), // autib x0, x1
            (0xdac1_1820, IsaCounter::Auth), // autda x0, x1
            (0xdac1_43e0, IsaCounter::Xpaci),
            (0xdac1_47e0, IsaCounter::Xpacd),
        ] {
            assert_eq!(
                rewrite(word),
                TrapDecision::Rewrite {
                    replacement: NOP,
                    kind
                },
                "word {word:#010x}"
            );
        }
    }

    #[test]
    fn branch_ret_and_load_forms_rewrite_to_plain() {
        for (word, replacement, kind) in [
            (0xd71f_0a11, 0xd61f_0200, IsaCounter::Branch), // braa x16, x17 -> br x16
            (0xd73f_0a11, 0xd63f_0200, IsaCounter::Branch), // blraa -> blr
            (0xd61f_0a1f, 0xd61f_0200, IsaCounter::Branch), // braaz x16 -> br
            (0xd63f_0a1f, 0xd63f_0200, IsaCounter::Branch), // blraaz -> blr
            (0xd65f_0bff, 0xd65f_03c0, IsaCounter::Ret),    // retaa -> ret
            (0xf820_0420, 0xf940_0020, IsaCounter::Ldraa),  // ldraa x0, [x1] -> ldr
            (0xf8bf_c020, 0xc8df_fc20, IsaCounter::Rcpc),   // ldapr -> ldar
            (0xd940_8020, 0xf840_8020, IsaCounter::Rcpc),   // ldapur -> ldur
        ] {
            assert_eq!(
                rewrite(word),
                TrapDecision::Rewrite { replacement, kind },
                "word {word:#010x}"
            );
        }
    }

    #[test]
    fn gate_off_chains_even_a_perfect_trap() {
        assert_eq!(
            decide(
                TrapSignal::Sigill,
                PC,
                Some(PC),
                true,
                Some(0xdac1_1020),
                false,
                ALL
            ),
            TrapDecision::Chain(ChainReason::GateOff)
        );
        // And the word must not even be read while gated off.
        assert_eq!(
            may_read_word(TrapSignal::Sigill, PC, Some(PC), true, false),
            Err(ChainReason::GateOff)
        );
    }

    #[test]
    fn host_pc_and_bad_pc_chain_before_any_read() {
        for (pc, in_rx, reason) in [
            (0, true, ChainReason::InvalidPc),
            (PC + 2, true, ChainReason::InvalidPc),
            (PC, false, ChainReason::PcNotGuestRx),
        ] {
            assert_eq!(
                may_read_word(TrapSignal::Sigill, pc, Some(pc), in_rx, true),
                Err(reason)
            );
            assert_eq!(
                decide(TrapSignal::Sigill, pc, Some(pc), in_rx, None, true, ALL),
                TrapDecision::Chain(reason)
            );
        }
        // A word handed over despite the refusal still chains:
        // the decision never trusts an unchecked PC.
        assert_eq!(
            decide(
                TrapSignal::Sigill,
                PC,
                Some(PC),
                false,
                Some(0xdac1_1020),
                true,
                ALL
            ),
            TrapDecision::Chain(ChainReason::PcNotGuestRx)
        );
        assert_eq!(
            decide(TrapSignal::Sigill, PC, Some(PC), true, None, true, ALL),
            TrapDecision::Chain(ChainReason::WordUnavailable)
        );
    }

    #[test]
    fn sigsegv_only_for_instruction_side_faults() {
        let autia = Some(0xdac1_1020);
        assert_eq!(
            decide(TrapSignal::Sigsegv, PC, Some(PC), true, autia, true, ALL),
            TrapDecision::Rewrite {
                replacement: NOP,
                kind: IsaCounter::Auth
            }
        );
        // Data fault in guest code, and unknown fault address.
        for fault in [Some(0xdead_0000), None] {
            assert_eq!(
                decide(TrapSignal::Sigsegv, PC, fault, true, autia, true, ALL),
                TrapDecision::Chain(ChainReason::DataFault)
            );
        }
        // SIGILL does not need the fault address.
        assert!(matches!(
            decide(TrapSignal::Sigill, PC, None, true, autia, true, ALL),
            TrapDecision::Rewrite { .. }
        ));
    }

    #[test]
    fn no_plain_equivalent_and_non_pauth_chain() {
        for (word, reason) in [
            (0x9ac0_3020, ChainReason::NoPlainEquivalent("pacga")),
            (0xd900_8020, ChainReason::NoPlainEquivalent("stlur")),
            // ldraa x0, [x1, #-264]: offset below the plain range.
            (0xf87d_f420, ChainReason::NoPlainEquivalent("ldraa")),
            (0xd65f_03c0, ChainReason::NotPauthOrRcpc), // ret
            (0xd503_201f, ChainReason::NotPauthOrRcpc), // nop
            (0xd503_233f, ChainReason::NotPauthOrRcpc), // paciasp (HINT space)
            (0x0000_0000, ChainReason::NotPauthOrRcpc), // udf
            (0xd53b_e020, ChainReason::NotPauthOrRcpc), // counter mrs: not ours
        ] {
            assert_eq!(
                rewrite(word),
                TrapDecision::Chain(reason),
                "word {word:#010x}"
            );
        }
    }

    #[test]
    fn host_executable_family_chains_not_rewrites() {
        // FEAT_PAuth host: an autia trap is a real auth failure.
        let pauth_host = IsaRewriteOptions {
            pac: false,
            rcpc: true,
        };
        assert_eq!(
            decide(
                TrapSignal::Sigill,
                PC,
                None,
                true,
                Some(0xdac1_1020),
                true,
                pauth_host
            ),
            TrapDecision::Chain(ChainReason::NotPauthOrRcpc)
        );
        // RCpc still rewrites on that host, and vice versa.
        assert!(matches!(
            decide(
                TrapSignal::Sigill,
                PC,
                None,
                true,
                Some(0xf8bf_c020),
                true,
                pauth_host
            ),
            TrapDecision::Rewrite { .. }
        ));
        let rcpc_host = IsaRewriteOptions {
            pac: true,
            rcpc: false,
        };
        assert_eq!(
            decide(
                TrapSignal::Sigill,
                PC,
                None,
                true,
                Some(0xf8bf_c020),
                true,
                rcpc_host
            ),
            TrapDecision::Chain(ChainReason::NotPauthOrRcpc)
        );
        assert_eq!(
            decide(
                TrapSignal::Sigill,
                PC,
                None,
                true,
                Some(0xdac1_1020),
                true,
                IsaRewriteOptions::NONE
            ),
            TrapDecision::Chain(ChainReason::NotPauthOrRcpc)
        );
    }

    #[test]
    fn gate_env_values() {
        for on in ["1", "true", "TRUE", "yes", " 1 "] {
            assert!(gate_from_env_value(Some(on)), "{on:?} enables");
        }
        for off in [None, Some(""), Some("0"), Some("false"), Some("on")] {
            assert!(!gate_from_env_value(off), "{off:?} stays off");
        }
    }

    #[test]
    fn granule_span_math() {
        assert_eq!(granule_span(0x1_2340, 4096), Some((0x1_2000, 4096)));
        assert_eq!(granule_span(0x1_2340, 16384), Some((0x1_0000, 16384)));
        assert_eq!(granule_span(0x1_2000, 4096), Some((0x1_2000, 4096)));
        assert_eq!(granule_span(0, 4096), None);
        assert_eq!(granule_span(0x1_2340, 0), None);
        assert_eq!(granule_span(0x1_2340, 1000), None);
    }

    /// In-place rewrite probe over a real RX page, standing in
    /// for the handler: register the range, decide, toggle,
    /// assert the word. Proves the mechanism on aarch64
    /// Linux/qemu only; the Android SELinux toggle on the
    /// Snapdragon 720G is the remaining device proof, which is
    /// why the gate defaults off.
    #[cfg(all(unix, target_arch = "aarch64"))]
    #[test]
    fn rewrite_in_place_over_registered_rx_page() {
        let page = unsafe {
            libc::mmap(
                core::ptr::null_mut(),
                4096,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        assert_ne!(page, libc::MAP_FAILED, "mmap probe page");
        let pc = page as u64;
        // SAFETY: fresh RW page; then RX like guest text.
        unsafe {
            core::ptr::write_volatile(pc as *mut u32, 0xdac1_1020); // autia x0, x1
            assert_eq!(
                libc::mprotect(page, 4096, libc::PROT_READ | libc::PROT_EXEC),
                0
            );
        }
        assert!(guest_memory::rx_ranges::register_rx_range(
            pc as usize,
            pc as usize + 4096
        ));
        let in_rx = guest_memory::rx_ranges::rx_range_contains(pc as usize);
        assert!(in_rx);
        let word = unsafe { core::ptr::read_volatile(pc as *const u32) };
        // Gate off: chain, word untouched.
        assert_eq!(
            decide(
                TrapSignal::Sigill,
                pc,
                Some(pc),
                in_rx,
                Some(word),
                false,
                ALL
            ),
            TrapDecision::Chain(ChainReason::GateOff)
        );
        let TrapDecision::Rewrite { replacement, .. } = decide(
            TrapSignal::Sigill,
            pc,
            Some(pc),
            in_rx,
            Some(word),
            true,
            ALL,
        ) else {
            panic!("autia in registered RX must decide Rewrite");
        };
        // SAFETY: registered RX page, single-threaded probe.
        assert!(unsafe { rewrite_in_place(pc, replacement) });
        assert_eq!(
            unsafe { core::ptr::read_volatile(pc as *const u32) },
            NOP,
            "word rewritten in place, PC unchanged"
        );
        assert!(guest_memory::rx_ranges::forget_rx_range(
            pc as usize,
            pc as usize + 4096
        ));
        assert!(!guest_memory::rx_ranges::rx_range_contains(pc as usize));
        // SAFETY: probe page no longer used.
        unsafe { libc::munmap(page, 4096) };
    }
}
