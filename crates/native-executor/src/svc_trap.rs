//! Direct Darwin `svc #0x80` trap, adapted from tiann/iDroid
//! (GPL-3.0, https://github.com/tiann/iDroid): ikernel traps
//! every guest `svc` with a seccomp filter keyed on the
//! instruction address and answers BSD syscalls and Mach traps
//! itself. Our runtime is one process mixing host and guest, so
//! the same shape lands differently:
//!
//! - Loaded guest images have `svc #0x80` rewritten to
//!   `brk #SVC_BRK_IMM` at materialize time (see macho-loader),
//!   so a direct syscall in statically linked IPA code traps to
//!   the SIGTRAP handler here instead of to the host Linux
//!   kernel, which would read a Linux syscall number from x8
//!   and execute the wrong call.
//! - A seccomp filter (installed once, best effort, native
//!   arm64 processes only) traps any remaining `svc` executed
//!   from a low guest address (JIT or self-modified code the
//!   rewrite never saw) as SIGSYS. Under ARM translation
//!   (ndk_translation on x86_64 emulators, Houdini) or qemu,
//!   `PR_SET_SECCOMP` is skipped entirely: the translation
//!   layer aborts the process on it ("Unsupported guest
//!   syscall number in PR_SET_SECCOMP", v0.152.0 tester
//!   crash), and the load-time `brk` rewrite already covers
//!   every loaded image there.
//! - Both handlers record the full guest register file and
//!   redirect execution to the trampoline return path with
//!   `SVC_SENTINEL` in x0. `enter_guest` then dispatches the
//!   call through the registered handler (the HLE BSD/Mach
//!   subset) and re-enters the guest at pc+4 with the result in
//!   x0 and the Darwin carry convention in NZCV (carry set =
//   x0 holds an errno).
//!
//! Handlers are async-signal-safe: they read the ucontext, write
//! one lock-free record, and rewrite pc/x0. No allocation, no
//! locks, no runtime calls.

use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

pub use guest_memory::svc::{rewrite_svc_instructions, SVC_BRK_IMM, SVC_BRK_INSN, SVC_INSN};
/// x0 value the trap handlers return to the trampoline.
pub const SVC_SENTINEL: u64 = u64::from_le_bytes(*b"SVCTRAP!");
/// Guest images materialize at low fixed slides; host text
/// never lives below this. The seccomp filter traps `svc`
/// only from instruction addresses below it.
pub const GUEST_IP_LIMIT: u64 = 0x10_0000_0000;


/// One trapped direct syscall, as the host reads it after the
/// guest exits through the trampoline return path.
#[derive(Debug, Clone, Copy, Default)]
pub struct SvcTrapRecord {
    /// Syscall number from x16: positive BSD, negative Mach trap.
    pub number: i64,
    /// Arguments x0..x5.
    pub args: [u64; 6],
    /// Full guest register file x0..x30 at the trap.
    pub regs: [u64; 31],
    pub sp: u64,
    /// Address of the trapped `svc`/`brk`; resume at pc+4.
    pub pc: u64,
    /// Guest v0..v7 at the trap.
    pub vregs: [u128; 8],
}

/// Dispatch one trapped syscall. Returns `(value, is_error)`:
/// on error `value` is a Darwin errno and the guest resumes
/// with carry set, matching the XNU `svc` convention.
pub type SvcDispatch = fn(number: i64, args: &[u64; 6]) -> (u64, bool);

thread_local! {
    static DISPATCH: core::cell::Cell<Option<SvcDispatch>> =
        const { core::cell::Cell::new(None) };
}

/// Register the dispatch handler for this thread (the bridge
/// sets it while a session is active). Returns the previous.
pub fn set_svc_dispatch(handler: Option<SvcDispatch>) -> Option<SvcDispatch> {
    DISPATCH.with(|cell| cell.replace(handler))
}

pub fn svc_dispatch() -> Option<SvcDispatch> {
    DISPATCH.with(|cell| cell.get())
}

static TRAP_COUNT: AtomicU64 = AtomicU64::new(0);
static RECORD_READY: AtomicBool = AtomicBool::new(false);
// The record fields, written by the signal handler and read by
// enter_guest after the trampoline returns. Guest entry is
// serialized by the trampoline lock, so one record is enough.
static RECORD_REGS: [AtomicU64; 31] = [const { AtomicU64::new(0) }; 31];
static RECORD_VREGS: [AtomicU64; 16] = [const { AtomicU64::new(0) }; 16];
static RECORD_SP: AtomicU64 = AtomicU64::new(0);
static RECORD_PC: AtomicU64 = AtomicU64::new(0);

/// Whether this process is native arm64, where installing a
/// seccomp filter is safe. Pure over the three probes so host
/// tests can pin the decision: `/proc/self/maps` contents,
/// Android `ro.product.cpu.abilist` (empty off Android), and
/// `uname` machine (empty if unavailable). Any translation
/// marker in maps, a non-arm64-first abilist, or a non-aarch64
/// machine means skip `PR_SET_SECCOMP`.
pub(crate) fn is_native_arm64_process(maps: &str, abilist: &str, machine: &str) -> bool {
    const TRANSLATION_MARKERS: [&str; 5] = [
        "ndk_translation",
        "libhoudini",
        "houdini",
        "qemu-aarch64",
        "qemu-arm",
    ];
    if TRANSLATION_MARKERS.iter().any(|m| maps.contains(m)) {
        return false;
    }
    if !abilist.is_empty() && !abilist.starts_with("arm64-v8a") {
        return false;
    }
    if !machine.is_empty() && machine != "aarch64" {
        return false;
    }
    true
}

/// How many direct syscalls have trapped in this process.
pub fn svc_trap_count() -> u64 {
    TRAP_COUNT.load(Ordering::Relaxed)
}

/// Take the pending trap record, if the last guest exit was a
/// direct syscall.
pub fn take_svc_record() -> Option<SvcTrapRecord> {
    if !RECORD_READY.swap(false, Ordering::SeqCst) {
        return None;
    }
    let mut regs = [0u64; 31];
    for (dst, src) in regs.iter_mut().zip(RECORD_REGS.iter()) {
        *dst = src.load(Ordering::SeqCst);
    }
    let mut vregs = [0u128; 8];
    for i in 0..8 {
        let lo = RECORD_VREGS[2 * i].load(Ordering::SeqCst) as u128;
        let hi = RECORD_VREGS[2 * i + 1].load(Ordering::SeqCst) as u128;
        vregs[i] = lo | (hi << 64);
    }
    Some(SvcTrapRecord {
        number: regs[16] as i64,
        args: regs[0..6].try_into().unwrap(),
        regs,
        sp: RECORD_SP.load(Ordering::SeqCst),
        pc: RECORD_PC.load(Ordering::SeqCst),
        vregs,
    })
}

fn store_record(regs: &[u64; 31], sp: u64, pc: u64, vregs: &[u128; 8]) {
    for (dst, src) in RECORD_REGS.iter().zip(regs.iter()) {
        dst.store(*src, Ordering::SeqCst);
    }
    for i in 0..8 {
        RECORD_VREGS[2 * i].store(vregs[i] as u64, Ordering::SeqCst);
        RECORD_VREGS[2 * i + 1].store((vregs[i] >> 64) as u64, Ordering::SeqCst);
    }
    RECORD_SP.store(sp, Ordering::SeqCst);
    RECORD_PC.store(pc, Ordering::SeqCst);
    TRAP_COUNT.fetch_add(1, Ordering::Relaxed);
    RECORD_READY.store(true, Ordering::SeqCst);
}

/// Install the SIGTRAP/SIGSYS handlers and the seccomp filter.
/// Idempotent, best effort: returns whether the signal handlers
/// are in place. Called by `enter_guest` before the trampoline.
pub fn install_svc_trap() -> bool {
    #[cfg(all(unix, target_arch = "aarch64"))]
    {
        imp::install_once()
    }
    #[cfg(not(all(unix, target_arch = "aarch64")))]
    {
        false
    }
}

#[cfg(all(unix, target_arch = "aarch64"))]
mod imp {
    use super::{
        is_native_arm64_process, store_record, GUEST_IP_LIMIT, SVC_BRK_INSN, SVC_SENTINEL,
    };
    use core::sync::atomic::{AtomicBool, AtomicI32, AtomicUsize, Ordering};

    extern "C" {
        /// Trampoline return path (see lib.rs global_asm): the
        /// handlers redirect the guest there with SVC_SENTINEL
        /// in x0, exactly as if the guest had returned.
        fn guest_trap_return();
    }

    static INSTALL: std::sync::Once = std::sync::Once::new();
    static INSTALLED: AtomicBool = AtomicBool::new(false);
    // Previous dispositions, for chaining traps that are not ours.
    static PREV_TRAP_HANDLER: AtomicUsize = AtomicUsize::new(0);
    static PREV_TRAP_FLAGS: AtomicI32 = AtomicI32::new(0);
    static PREV_SYS_HANDLER: AtomicUsize = AtomicUsize::new(0);
    static PREV_SYS_FLAGS: AtomicI32 = AtomicI32::new(0);

    pub fn install_once() -> bool {
        INSTALL.call_once(|| {
            INSTALLED.store(install_inner(), Ordering::SeqCst);
        });
        INSTALLED.load(Ordering::SeqCst)
    }

    fn install_inner() -> bool {
        let trap_ok = install_handler(
            libc::SIGTRAP,
            &PREV_TRAP_HANDLER,
            &PREV_TRAP_FLAGS,
        );
        let sys_ok = install_handler(libc::SIGSYS, &PREV_SYS_HANDLER, &PREV_SYS_FLAGS);
        if std::env::var_os("IOS_RUNTIME_SEGV_DEBUG").is_some() {
            unsafe {
                let mut action: libc::sigaction = core::mem::zeroed();
                action.sa_sigaction = segv_handler as *const () as usize;
                action.sa_flags = libc::SA_SIGINFO;
                libc::sigemptyset(&mut action.sa_mask);
                libc::sigaction(libc::SIGSEGV, &action, core::ptr::null_mut());
            }
        }
        install_seccomp_filter();
        trap_ok && sys_ok
    }

    fn install_handler(
        sig: libc::c_int,
        prev_handler: &AtomicUsize,
        prev_flags: &AtomicI32,
    ) -> bool {
        // SAFETY: zeroed sigaction with SA_SIGINFO, as in
        // counter_emulation; prev is read back here only.
        unsafe {
            let mut action: libc::sigaction = core::mem::zeroed();
            action.sa_sigaction = handler as *const () as usize;
            action.sa_flags = libc::SA_SIGINFO;
            libc::sigemptyset(&mut action.sa_mask);
            let mut prev: libc::sigaction = core::mem::zeroed();
            if libc::sigaction(sig, &action, &mut prev) != 0 {
                return false;
            }
            prev_handler.store(prev.sa_sigaction, Ordering::SeqCst);
            prev_flags.store(prev.sa_flags, Ordering::SeqCst);
            true
        }
    }

    /// Probe maps/abilist/uname once at install. Under ARM
    /// translation the maps name the translator, the abilist
    /// starts with the host ABI, and uname reports the host
    /// machine; any one of those vetoes the filter.
    fn native_arm64_process() -> bool {
        let maps = std::fs::read_to_string("/proc/self/maps").unwrap_or_default();
        let mut abilist = String::new();
        #[cfg(target_os = "android")]
        {
            extern "C" {
                fn __system_property_get(
                    name: *const core::ffi::c_char,
                    value: *mut core::ffi::c_char,
                ) -> core::ffi::c_int;
            }
            let mut buf = [0u8; 128];
            // SAFETY: bionic property read into a stack buffer
            // sized past PROP_VALUE_MAX for this key's value.
            let len = unsafe {
                __system_property_get(
                    c"ro.product.cpu.abilist".as_ptr(),
                    buf.as_mut_ptr() as *mut core::ffi::c_char,
                )
            };
            if len > 0 {
                abilist = String::from_utf8_lossy(&buf[..len as usize]).into_owned();
            }
        }
        let mut machine = String::new();
        // SAFETY: zeroed utsname filled by uname; machine is a
        // NUL-terminated char array inside it.
        unsafe {
            let mut uts: libc::utsname = core::mem::zeroed();
            if libc::uname(&mut uts) == 0 {
                machine = core::ffi::CStr::from_ptr(uts.machine.as_ptr())
                    .to_string_lossy()
                    .into_owned();
            }
        }
        is_native_arm64_process(&maps, &abilist, &machine)
    }

    /// Seccomp filter in the iDroid shape: trap `svc` by
    /// instruction address. Only guest images live below
    /// GUEST_IP_LIMIT, so host syscalls pass untouched. Native
    /// arm64 only: translation layers abort on PR_SET_SECCOMP
    /// instead of refusing it, so it is never issued there;
    /// the load-time rewrite still covers loaded images.
    fn install_seccomp_filter() {
        if !native_arm64_process() {
            return;
        }
        // BPF over struct seccomp_data: arch at 4, instruction
        // pointer at 8 (u64, low word first on aarch64).
        const AUDIT_ARCH_AARCH64: u32 = 0xC000_00B7;
        const SECCOMP_RET_ALLOW: u32 = 0x7fff_0000;
        const SECCOMP_RET_TRAP: u32 = 0x0003_0000;
        const BPF_LD_W_ABS: u16 = 0x20;
        const BPF_JMP_JEQ_K: u16 = 0x15;
        const BPF_JMP_JGE_K: u16 = 0x35;
        const BPF_RET_K: u16 = 0x06;
        #[repr(C)]
        struct SockFilter {
            code: u16,
            jt: u8,
            jf: u8,
            k: u32,
        }
        #[repr(C)]
        struct SockFprog {
            len: u16,
            filter: *const SockFilter,
        }
        let limit_hi = (GUEST_IP_LIMIT >> 32) as u32;
        let prog = [
            // arch != aarch64 -> allow (qemu host, other arch)
            SockFilter { code: BPF_LD_W_ABS, jt: 0, jf: 0, k: 4 },
            SockFilter { code: BPF_JMP_JEQ_K, jt: 1, jf: 0, k: AUDIT_ARCH_AARCH64 },
            SockFilter { code: BPF_RET_K, jt: 0, jf: 0, k: SECCOMP_RET_ALLOW },
            // ip high word >= limit high -> allow
            SockFilter { code: BPF_LD_W_ABS, jt: 0, jf: 0, k: 12 },
            SockFilter { code: BPF_JMP_JGE_K, jt: 0, jf: 1, k: limit_hi },
            SockFilter { code: BPF_RET_K, jt: 0, jf: 0, k: SECCOMP_RET_ALLOW },
            SockFilter { code: BPF_RET_K, jt: 0, jf: 0, k: SECCOMP_RET_TRAP },
        ];
        let fprog = SockFprog {
            len: prog.len() as u16,
            filter: prog.as_ptr(),
        };
        // SAFETY: prctl with a stack fprog; the kernel copies
        // the program. Failure is ignored by design.
        unsafe {
            libc::prctl(libc::PR_SET_NO_NEW_PRIVS, 1, 0, 0, 0);
            libc::prctl(
                libc::PR_SET_SECCOMP,
                libc::SECCOMP_MODE_FILTER,
                &fprog as *const SockFprog,
                0,
                0,
            );
        }
    }

    fn chain(sig: libc::c_int, info: *mut libc::siginfo_t, ctx: *mut libc::c_void) {
        let (prev, flags) = if sig == libc::SIGTRAP {
            (
                PREV_TRAP_HANDLER.load(Ordering::SeqCst),
                PREV_TRAP_FLAGS.load(Ordering::SeqCst),
            )
        } else {
            (
                PREV_SYS_HANDLER.load(Ordering::SeqCst),
                PREV_SYS_FLAGS.load(Ordering::SeqCst),
            )
        };
        if prev == libc::SIG_DFL || prev == libc::SIG_IGN {
            // Restore default and return: the faulting
            // instruction re-executes and dies with the original
            // fault, as if we were never installed.
            // SAFETY: sigaction is async-signal-safe.
            unsafe {
                let mut action: libc::sigaction = core::mem::zeroed();
                action.sa_sigaction = libc::SIG_DFL;
                libc::sigemptyset(&mut action.sa_mask);
                libc::sigaction(sig, &action, core::ptr::null_mut());
            }
            return;
        }
        // SAFETY: prev is the handler the kernel handed back at
        // install time, called with its declared signature.
        unsafe {
            if flags & libc::SA_SIGINFO != 0 {
                let f: extern "C" fn(libc::c_int, *mut libc::siginfo_t, *mut libc::c_void) =
                    core::mem::transmute(prev);
                f(sig, info, ctx);
            } else {
                let f: extern "C" fn(libc::c_int) = core::mem::transmute(prev);
                f(sig);
            }
        }
    }

    extern "C" fn segv_handler(_sig: libc::c_int, info: *mut libc::siginfo_t, ctx: *mut libc::c_void) {
        unsafe {
            let uctx = &*(ctx as *const libc::ucontext_t);
            let mc = &uctx.uc_mcontext;
            let fault = (*info).si_addr() as u64;
            let msg = format!("SEGV pc={:#x} sp={:#x} lr={:#x} fault={:#x} x0={:#x} x9={:#x}\n", mc.pc, mc.sp, mc.regs[30], fault, mc.regs[0], mc.regs[9]);
            libc::write(2, msg.as_ptr() as *const libc::c_void, msg.len());
            libc::_exit(139);
        }
    }

    extern "C" fn handler(sig: libc::c_int, info: *mut libc::siginfo_t, ctx: *mut libc::c_void) {
        if ctx.is_null() {
            chain(sig, info, ctx);
            return;
        }
        // SAFETY: SA_SIGINFO ucontext; mcontext layout is the
        // kernel's sigcontext: fault_address, regs[31], sp, pc,
        // pstate, then __reserved holding the fpsimd context.
        unsafe {
            let uctx = &mut *(ctx as *mut libc::ucontext_t);
            let mc = &mut uctx.uc_mcontext;
            let pc = mc.pc;
            // Validate pc before dereferencing it. Under a
            // binary translator the delivered context may
            // not carry a guest pc at all (all-zero, or a
            // host pc in translated code); reading the
            // instruction word at 0 faults inside this
            // handler with fault address 0, masking the
            // guest trap that brought us here. Only a
            // plausible guest pc (non-null, aligned, below
            // the guest ip limit) is ours to inspect.
            if pc == 0 || pc % 4 != 0 || pc >= GUEST_IP_LIMIT {
                chain(sig, info, ctx);
                return;
            }
            if sig == libc::SIGTRAP {
                // Ours only when the faulting word is the trap brk.
                let insn = core::ptr::read_volatile(pc as *const u32);
                if insn != SVC_BRK_INSN {
                    chain(sig, info, ctx);
                    return;
                }
            } else if pc >= GUEST_IP_LIMIT {
                chain(sig, info, ctx);
                return;
            }
            let mut vregs = [0u128; 8];
            // fpsimd_context in __reserved: head magic/size,
            // fpsr, fpcr, then vregs[32] as u128 each.
            // __reserved follows fault_address + regs[31] +
            // sp + pc + pstate = 280 bytes into sigcontext;
            // libc keeps the field private.
            let reserved = (mc as *const libc::mcontext_t as *const u8).add(280);
            let magic = core::ptr::read_unaligned(reserved as *const u32);
            if magic == 0x4650_8001 {
                let vbase = reserved.add(16) as *const u128;
                for i in 0..8 {
                    vregs[i] = core::ptr::read_unaligned(vbase.add(i));
                }
            }
            store_record(&mc.regs, mc.sp, pc, &vregs);
            mc.regs[0] = SVC_SENTINEL;
            mc.pc = guest_trap_return as usize as u64;
        }
    }
}


#[cfg(test)]
mod tests {
    use super::is_native_arm64_process;

    #[test]
    fn native_arm64_installs() {
        assert!(is_native_arm64_process(
            "7f00000000-7f01000000 r-xp /apex/com.android.runtime/lib64/bionic/libc.so",
            "arm64-v8a,armeabi-v7a,armeabi",
            "aarch64",
        ));
        // Plain Linux aarch64: no Android property.
        assert!(is_native_arm64_process("", "", "aarch64"));
    }

    #[test]
    fn translation_skips() {
        // x86_64 emulator + ndk_translation (v0.152.0 crash).
        assert!(!is_native_arm64_process(
            "7f00000000-7f01000000 r-xp /system/lib64/libndk_translation.so",
            "x86_64,arm64-v8a",
            "x86_64",
        ));
        // Each probe vetoes on its own.
        assert!(!is_native_arm64_process("libhoudini.so", "arm64-v8a", "aarch64"));
        assert!(!is_native_arm64_process("", "x86_64,arm64-v8a", "aarch64"));
        assert!(!is_native_arm64_process("", "arm64-v8a", "x86_64"));
        assert!(!is_native_arm64_process("/usr/bin/qemu-aarch64", "", "aarch64"));
    }
}
