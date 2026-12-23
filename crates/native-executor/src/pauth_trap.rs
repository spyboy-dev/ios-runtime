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
//! - A failed RX->RW toggle (read-only page after
//!   registration, protection revoked, SELinux denial) changes
//!   nothing, so the handler single-step emulates the plain
//!   equivalent in the saved register file instead of
//!   rewriting: `pac`/`aut`/`xpac` advance the PC, branch/ret
//!   forms redirect it, load forms perform the plain load.
//!   Every emulation moves the PC off the trapping word, so
//!   the handler cannot loop on one instruction; a guest loop
//!   over an unrewritable word traps once per iteration,
//!   correct but slow. Emulation that cannot be done safely
//!   (misaligned or wrapping load address) chains.
//! - A failed restore to RX after the store is the named
//!   error state [`PauthTrapError::RestoreFailed`]: the
//!   handler seals the granule read-only (dropping write, so
//!   no writable guest text is silently left behind), latches
//!   rewriting off for the rest of the process
//!   ([`rewriting_disabled`]), surfaces the error through
//!   [`last_error`], and emulates the current word so the
//!   guest does not resume into a non-executable page. Later
//!   traps emulate or chain; nothing rewrites again.
//! - The word read itself relies on the registration
//!   invariant: a registered range is readable guest text,
//!   and the HLE protect/unmap path forgets the range before
//!   revoking access. A range revoked to `PROT_NONE` behind
//!   the runtime's back would fault the read inside the
//!   handler; that nested fault has a host PC, chains to the
//!   previous disposition, and dies once instead of looping.
//!
//! What remains device-only before the gate default flips
//! (see `docs/pauth-sigill-wiring-assessment.md`): on the
//! physical Snapdragon 720G, whether the app SELinux domain
//! permits the RX->RW->RX `mprotect` toggle on post-load
//! guest pages at all (W^X / `execmem` policy), whether the
//! authentication forms deliver SIGILL or SIGSEGV from the
//! real kernel, cache maintenance on Cortex-A76/A55, and
//! restore behaviour under that policy. Everything else —
//! decision logic, rewrite, toggle-failure emulation,
//! SIGSEGV instruction-side handling, restore-failure
//! latch/seal/error — is proven off-device by the unit tests
//! here and `tests/pauth_trap_proof.rs` under qemu.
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

/// Outcome of one in-place rewrite attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RewriteOutcome {
    /// Word stored, granule restored RX; resume at same PC.
    Rewritten,
    /// The RX->RW toggle failed; nothing was changed. The
    /// caller single-step emulates the plain equivalent.
    ToggleFailed,
    /// The word was stored but restoring RX failed. The
    /// granule was sealed read-only (write dropped) and
    /// rewriting latched off; see [`PauthTrapError`]. The
    /// caller emulates the current word instead of resuming
    /// into a non-executable page.
    RestoreFailed,
}

/// Named, surfaced error state for the trap path. Set once,
/// by the first restore failure; never cleared in-process.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauthTrapError {
    /// Restoring RX after an in-place rewrite failed at
    /// `pc`; `granule_base` was sealed read-only and
    /// rewriting latched off. On Android this is the
    /// SELinux/W^X denial shape the device proof must rule
    /// out before the gate default flips.
    RestoreFailed { pc: u64, granule_base: u64 },
}

static GATE_ON: AtomicBool = AtomicBool::new(false);
static OPT_PAC: AtomicBool = AtomicBool::new(false);
static OPT_RCPC: AtomicBool = AtomicBool::new(false);
static GRANULE: AtomicUsize = AtomicUsize::new(4096);
static REWRITTEN: AtomicU64 = AtomicU64::new(0);
static CHAINED: AtomicU64 = AtomicU64::new(0);
static EMULATED: AtomicU64 = AtomicU64::new(0);
static REWRITE_DISABLED: AtomicBool = AtomicBool::new(false);
// RestoreFailed payload; ERROR_PC == 0 means no error yet
// (a trapping PC is never null, so 0 is a safe sentinel).
static ERROR_PC: AtomicU64 = AtomicU64::new(0);
static ERROR_GRANULE_BASE: AtomicU64 = AtomicU64::new(0);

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

/// Words single-step emulated because the in-place rewrite
/// could not run (toggle failure, restore failure, or the
/// rewrite latch). Each one moved the PC off the trapping
/// word without modifying guest text.
pub fn emulation_count() -> u64 {
    EMULATED.load(Ordering::Relaxed)
}

/// Whether a restore failure latched rewriting off for the
/// rest of this process. While latched, traps emulate or
/// chain; no granule is toggled writable again.
pub fn rewriting_disabled() -> bool {
    REWRITE_DISABLED.load(Ordering::SeqCst)
}

/// The named error state, once a restore failure set it.
pub fn last_error() -> Option<PauthTrapError> {
    let pc = ERROR_PC.load(Ordering::SeqCst);
    if pc == 0 {
        None
    } else {
        Some(PauthTrapError::RestoreFailed {
            pc,
            granule_base: ERROR_GRANULE_BASE.load(Ordering::SeqCst),
        })
    }
}

/// Record the restore failure: surface the named error and
/// latch rewriting off. First failure wins; later ones only
/// keep the latch set. Async-signal-safe (atomics only).
pub(crate) fn note_restore_failure(pc: u64, granule_base: u64) {
    if ERROR_PC
        .compare_exchange(0, pc, Ordering::SeqCst, Ordering::SeqCst)
        .is_ok()
    {
        ERROR_GRANULE_BASE.store(granule_base, Ordering::SeqCst);
    }
    REWRITE_DISABLED.store(true, Ordering::SeqCst);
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

// Called from the aarch64 handler only.
#[cfg_attr(not(all(unix, target_arch = "aarch64")), allow(dead_code))]
pub(crate) fn note_emulated() {
    EMULATED.fetch_add(1, Ordering::Relaxed);
}

/// Single-step emulate the plain equivalent of a trapping
/// word in the saved register file, without touching guest
/// text: the bounded fallback when the in-place rewrite
/// cannot run. `word` is the trapping instruction,
/// `replacement`/`kind` its [`decide`] plain equivalent.
/// Returns false, changing nothing, when emulation is not
/// safe (misaligned or wrapping load address); the caller
/// then chains. On true the PC has moved off the trapping
/// word, so resuming cannot re-trap on the same instruction.
///
/// Load forms read guest memory at the address the plain
/// load would use. A faulting address faults inside the
/// handler with a host PC, which chains to the previous
/// disposition and dies once — the same death the guest
/// load itself would have taken, never a loop.
///
/// # Safety
/// `regs`/`pc` must be the trapped guest register state for
/// the instruction at `*pc`, and the caller must accept the
/// load-fault behaviour above (signal handler, or a test
/// standing in for it with a readable buffer).
pub unsafe fn emulate_plain(
    word: u32,
    replacement: u32,
    kind: IsaCounter,
    regs: &mut [u64; 31],
    pc: &mut u64,
) -> bool {
    let rt = (word & 0x1f) as usize;
    let rn = ((word >> 5) & 0x1f) as usize;
    let reg = |regs: &[u64; 31], n: usize| if n < 31 { regs[n] } else { 0 };
    match kind {
        // Identity forms: every pointer is plain, so signing,
        // authenticating, and stripping change nothing.
        IsaCounter::Sign | IsaCounter::Auth | IsaCounter::Xpaci | IsaCounter::Xpacd => {
            *pc = pc.wrapping_add(4);
            true
        }
        IsaCounter::Branch => {
            // Replacement is br/blr Xn; bit 21 set is blr.
            let target = reg(regs, rn);
            if replacement & (1 << 21) != 0 {
                regs[30] = pc.wrapping_add(4);
            }
            *pc = target;
            true
        }
        IsaCounter::Ret => {
            *pc = regs[30];
            true
        }
        IsaCounter::Ldraa => {
            // Replacement is ldr Xt, [Xn, #imm12*8], ldur
            // Xt, [Xn, #imm9], or ldur pre-index writeback.
            let base = reg(regs, rn);
            let (addr, writeback) = if replacement >> 24 == 0xf9 {
                let offset = u64::from((replacement >> 10) & 0xfff) * 8;
                (base.checked_add(offset), None)
            } else {
                let imm9 = (((replacement >> 12) & 0x1ff) as i64) << 55 >> 55;
                let addr = base.checked_add_signed(imm9);
                let writeback = (replacement >> 10) & 0x3 == 0x3;
                (addr, writeback.then_some(addr))
            };
            let Some(addr) = addr.filter(|a| a % 8 == 0) else {
                return false;
            };
            // SAFETY: caller contract; 8-byte aligned load.
            let value = unsafe { core::ptr::read_volatile(addr as *const u64) };
            if let Some(Some(new_base)) = writeback {
                if rn < 31 {
                    regs[rn] = new_base;
                }
            }
            if rt < 31 {
                regs[rt] = value;
            }
            *pc = pc.wrapping_add(4);
            true
        }
        IsaCounter::Rcpc => {
            // Replacement is the ldar family (ldapr) or the
            // ldur family (ldapur): size at bits 31:30, ldur
            // opc at bits 23:22 and imm9 at bits 20:12.
            let size = 1usize << (replacement >> 30);
            let base = reg(regs, rn);
            let (addr, opc) = if replacement & 0x3fff_fc00 == 0x08df_fc00 {
                (Some(base), 0b01) // ldar: zero-extending
            } else {
                let imm9 = (((replacement >> 12) & 0x1ff) as i64) << 55 >> 55;
                (base.checked_add_signed(imm9), (replacement >> 22) & 0x3)
            };
            let Some(addr) = addr else {
                return false;
            };
            // ldar requires natural alignment; ldur does not.
            if replacement & 0x3fff_fc00 == 0x08df_fc00 && addr % size as u64 != 0 {
                return false;
            }
            // Byte-wise so an unaligned ldur cannot fault on
            // the handler's own wider access.
            let mut raw: u64 = 0;
            for i in 0..size {
                // SAFETY: caller contract, as above.
                let byte = unsafe { core::ptr::read_volatile((addr + i as u64) as *const u8) };
                raw |= u64::from(byte) << (8 * i);
            }
            let value = match opc {
                0b01 => raw,
                // Sign-extend to 64, or to 32 then zero-extend.
                0b10 => ((raw << (64 - 8 * size)) as i64 >> (64 - 8 * size)) as u64,
                0b11 => {
                    let v = ((raw << (64 - 8 * size)) as i64 >> (64 - 8 * size)) as u64;
                    v & 0xffff_ffff
                }
                _ => return false,
            };
            if rt < 31 {
                regs[rt] = value;
            }
            *pc = pc.wrapping_add(4);
            true
        }
    }
}

/// Protection bits the rewrite core asks its `protect`
/// closure for, in order. Values match Linux `PROT_*` so the
/// production closure passes them to `mprotect` unchanged;
/// naming them keeps the core testable off-device.
pub(crate) mod prot {
    pub const READ: i32 = 1;
    pub const WRITE: i32 = 2;
    pub const EXEC: i32 = 4;
}

/// The rewrite sequence over an abstract `protect`/`store`,
/// so the failure classification is unit-proven on any host:
/// toggle RX->RW (failure: [`RewriteOutcome::ToggleFailed`],
/// nothing stored), store, restore RX (failure: seal
/// read-only so no writable guest text is left behind, then
/// [`RewriteOutcome::RestoreFailed`]). The seal is
/// best-effort; if it also fails the outcome and the latch
/// the caller sets are unchanged, and the named error is
/// still surfaced instead of silently leaving RW text.
pub(crate) fn attempt_rewrite(
    base: u64,
    len: u64,
    protect: &mut dyn FnMut(u64, u64, i32) -> bool,
    store: &mut dyn FnMut(),
) -> RewriteOutcome {
    if !protect(base, len, prot::READ | prot::WRITE) {
        return RewriteOutcome::ToggleFailed;
    }
    store();
    if protect(base, len, prot::READ | prot::EXEC) {
        return RewriteOutcome::Rewritten;
    }
    let _ = protect(base, len, prot::READ);
    RewriteOutcome::RestoreFailed
}

/// Rewrite the word at `pc` in place: toggle its granule
/// RX->RW, store, flush caches, restore RX. On
/// [`RewriteOutcome::RestoreFailed`] the named error is
/// recorded and rewriting latched off here, so no caller can
/// forget either; the caller emulates the current word (see
/// module docs).
///
/// # Safety
/// `pc` must be a 4-byte-aligned address inside a registered
/// guest RX range whose word the caller decoded, guest entry
/// must be serialized so no other thread executes the granule
/// while it is writable, and the caller must be the signal
/// handler (or a test standing in for it) for a trap at `pc`.
#[cfg(all(unix, target_arch = "aarch64"))]
pub(crate) unsafe fn rewrite_in_place(pc: u64, replacement: u32) -> RewriteOutcome {
    let Some((base, len)) = granule_span(pc, GRANULE.load(Ordering::SeqCst) as u64) else {
        return RewriteOutcome::ToggleFailed;
    };
    let outcome = attempt_rewrite(
        base,
        len,
        &mut |base, len, prot| {
            // SAFETY: mprotect is async-signal-safe; base/len
            // are the granule span of a verified guest RX pc.
            unsafe { libc::mprotect(base as *mut libc::c_void, len as libc::size_t, prot) == 0 }
        },
        &mut || {
            // SAFETY: granule is RW inside the toggle window;
            // pc is the verified trapping word.
            unsafe {
                core::ptr::write_volatile(pc as *mut u32, replacement);
                // Publish the store to the instruction cache
                // before the page becomes executable again.
                core::arch::asm!(
                    "dc cvau, {p}",
                    "dsb ish",
                    "ic ivau, {p}",
                    "dsb ish",
                    "isb",
                    p = in(reg) pc,
                    options(nostack)
                );
            }
        },
    );
    if outcome == RewriteOutcome::RestoreFailed {
        note_restore_failure(pc, base);
    }
    outcome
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

    /// Emulate one word through the real decide path, the
    /// way the handler fallback does.
    fn emulate(word: u32, regs: &mut [u64; 31], pc: &mut u64) -> bool {
        let TrapDecision::Rewrite { replacement, kind } = rewrite(word) else {
            panic!("word {word:#010x} must decide Rewrite");
        };
        // SAFETY: test buffers are readable; regs/pc are the
        // fabricated guest state for `word`.
        unsafe { emulate_plain(word, replacement, kind, regs, pc) }
    }

    #[test]
    fn emulate_identity_branch_and_ret_move_pc_off_word() {
        let mut regs = [0u64; 31];
        regs[16] = 0x9000;
        regs[30] = 0xa000;
        let mut pc = PC;
        assert!(emulate(0xdac1_1020, &mut regs, &mut pc)); // autia x0, x1
        assert_eq!(pc, PC + 4);
        assert_eq!(regs[0], 0, "identity form changes no register");

        pc = PC;
        assert!(emulate(0xd71f_0a11, &mut regs, &mut pc)); // braa x16, x17
        assert_eq!(pc, 0x9000);
        assert_eq!(regs[30], 0xa000, "braa is not a call");

        pc = PC;
        assert!(emulate(0xd73f_0a11, &mut regs, &mut pc)); // blraa x16, x17
        assert_eq!(pc, 0x9000);
        assert_eq!(regs[30], PC + 4, "blraa links the return");

        pc = PC;
        assert!(emulate(0xd65f_0bff, &mut regs, &mut pc)); // retaa
        assert_eq!(pc, PC + 4, "retaa returns through x30");
    }

    #[test]
    fn emulate_load_forms_perform_plain_load() {
        let cell = [40u64, 2, 0x8001];
        let mut regs = [0u64; 31];
        regs[1] = cell.as_ptr() as u64;
        let mut pc = PC;
        assert!(emulate(0xf820_0420, &mut regs, &mut pc)); // ldraa x0, [x1]
        assert_eq!((regs[0], pc), (40, PC + 4));

        // ldraa x0, [x1, #16]! writeback: loads cell[2] and
        // advances the base register.
        pc = PC;
        assert!(emulate(0xf820_2c20, &mut regs, &mut pc));
        assert_eq!(regs[0], 0x8001);
        assert_eq!(regs[1], cell.as_ptr() as u64 + 16);

        regs[1] = cell.as_ptr() as u64;
        pc = PC;
        assert!(emulate(0xf8bf_c020, &mut regs, &mut pc)); // ldapr x0, [x1]
        assert_eq!(regs[0], 40);

        pc = PC;
        assert!(emulate(0xd940_8020, &mut regs, &mut pc)); // ldapur x0, [x1, #8]
        assert_eq!(regs[0], 2);

        // Sign-extending ldapursh w0, [x1, #16]: halfword
        // 0x8001 sign-extends to 32 bits, zero above.
        pc = PC;
        assert!(emulate(0x59c1_0020, &mut regs, &mut pc));
        assert_eq!(regs[0], 0xffff_8001);
    }

    #[test]
    fn emulate_refuses_misaligned_and_wrapping_loads() {
        let cell = [40u64, 2];
        let mut regs = [0u64; 31];
        regs[1] = cell.as_ptr() as u64 + 4;
        let mut pc = PC;
        assert!(!emulate(0xf820_0420, &mut regs, &mut pc)); // ldraa, misaligned
        assert_eq!((regs[0], pc), (0, PC), "refusal changes nothing");
        assert!(!emulate(0xf8bf_c020, &mut regs, &mut pc)); // ldapr, misaligned
        assert_eq!(pc, PC);

        regs[1] = u64::MAX - 3;
        assert!(!emulate(0xd940_8020, &mut regs, &mut pc)); // ldapur wraps
        assert_eq!(pc, PC);
    }

    #[test]
    fn attempt_rewrite_failure_classification() {
        // (toggle, restore, seal) outcomes -> outcome, store
        // ran, protection calls in order.
        for (results, outcome, stored, calls) in [
            (
                [true, true, true],
                RewriteOutcome::Rewritten,
                true,
                vec![prot::READ | prot::WRITE, prot::READ | prot::EXEC],
            ),
            (
                [false, true, true],
                RewriteOutcome::ToggleFailed,
                false,
                vec![prot::READ | prot::WRITE],
            ),
            (
                [true, false, true],
                RewriteOutcome::RestoreFailed,
                true,
                vec![
                    prot::READ | prot::WRITE,
                    prot::READ | prot::EXEC,
                    prot::READ,
                ],
            ),
            // Seal failing too does not change the outcome:
            // the error is surfaced and latched by the caller
            // instead of silently leaving RW text.
            (
                [true, false, false],
                RewriteOutcome::RestoreFailed,
                true,
                vec![
                    prot::READ | prot::WRITE,
                    prot::READ | prot::EXEC,
                    prot::READ,
                ],
            ),
        ] {
            let mut seen: Vec<i32> = Vec::new();
            let mut store_ran = false;
            let mut next = 0;
            let got = attempt_rewrite(
                PC,
                4096,
                &mut |base, len, p| {
                    assert_eq!((base, len), (PC, 4096));
                    seen.push(p);
                    let ok = results[next];
                    next += 1;
                    ok
                },
                &mut || store_ran = true,
            );
            assert_eq!(got, outcome, "results {results:?}");
            assert_eq!(store_ran, stored, "results {results:?}");
            assert_eq!(seen, calls, "results {results:?}");
        }
    }

    #[test]
    fn restore_failure_latches_and_surfaces_named_error() {
        // Process-global latch: no other unit test consults
        // it (decide is pure, the probe rewrites directly),
        // and the proof harness runs scenarios per child.
        note_restore_failure(PC, PC);
        assert!(rewriting_disabled());
        assert_eq!(
            last_error(),
            Some(PauthTrapError::RestoreFailed {
                pc: PC,
                granule_base: PC
            })
        );
        // First failure wins; the latch stays set.
        note_restore_failure(PC + 0x1000, PC + 0x1000);
        assert_eq!(
            last_error(),
            Some(PauthTrapError::RestoreFailed {
                pc: PC,
                granule_base: PC
            })
        );
        assert!(rewriting_disabled());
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
        assert_eq!(
            unsafe { rewrite_in_place(pc, replacement) },
            RewriteOutcome::Rewritten
        );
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
