//! End-to-end enablement proof for the gated trap-time PAuth
//! handler (`native_executor::pauth_trap`, extending the
//! `counter_emulation` SIGILL handler).
//!
//! The unit tests pin the pure decision logic; this harness
//! proves the whole path on a CPU without FEAT_PAuth /
//! FEAT_LRCPC (Snapdragon 720G class): handler installed with
//! `IOS_RUNTIME_PAUTH_TRAP=1`, real trapping words executing
//! from a registered guest RX page, in-handler granule
//! RX->RW rewrite + cache flush + restore RX, resume at the
//! same PC with plain-equivalent semantics, and no second
//! trap once the words are plain. Chain behaviour is proven
//! the same way: gate off, unregistered PC, and a form with
//! no plain equivalent (`pacga`) all die with the original
//! SIGILL instead of being rewritten or swallowed. The
//! `segv-rewrite-fault` scenario covers the other half: a
//! registered page whose exec protection was revoked and
//! whose granule cannot be toggled writable (shared mapping
//! of a read-only file) faults SIGSEGV at the PC; the
//! handler single-step emulates each plain equivalent
//! (`autia` advances, `braa` branches away) instead of
//! looping, crashing, or rewriting.
//!
//! Each scenario runs in a child process (re-exec of this
//! test binary, through the configured aarch64 runner when
//! one is set) because handler install is once-per-process
//! and the chain scenarios are expected to die by signal.
//!
//! Run the proof under qemu on a PAuth-less CPU model:
//!
//! ```sh
//! CARGO_BUILD_JOBS=1 \
//! RUSTFLAGS="-C linker=$(rustc --print sysroot)/lib/rustlib/$(rustc -vV | sed -n 's/host: //p')/bin/rust-lld -C linker-flavor=ld.lld" \
//! CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUNNER="$HOME/workspace/qemu-bin/qemu-aarch64 -cpu cortex-a53" \
//! cargo test -p native-executor --target aarch64-unknown-linux-musl \
//!   --test pauth_trap_proof -- --nocapture
//! ```
//!
//! On a host that executes FEAT_PAuth natively the gate-on
//! children report a skip instead: there the words never
//! trap and the plain-pointer sequence is not sound to
//! execute. The remaining proof after this harness is
//! on-device only: whether the Snapdragon 720G app SELinux
//! domain permits the RX->RW->RX toggle on post-load guest
//! pages (W^X policy), which signal the real kernel
//! delivers for the authentication forms, and restore
//! behaviour under that policy. The SIGSEGV
//! instruction-side path and the toggle-failure emulation
//! fallback are proven here; qemu on cortex-a53 raises
//! SIGILL for the forms themselves, so the scenario
//! produces the instruction-side SIGSEGV by revoking exec
//! protection, which is also the revoked-page shape the
//! fallback exists for.

#[cfg(target_arch = "aarch64")]
const CHILD_ENV: &str = "PAUTH_TRAP_PROOF_CHILD";

#[cfg(not(target_arch = "aarch64"))]
#[test]
fn pauth_trap_enablement_proof() {
    // Guest words cannot execute here; the aarch64/qemu run
    // above is the proof. Say so instead of passing silently.
    eprintln!("pauth_trap_proof: skipped, not an aarch64 host");
}

#[cfg(target_arch = "aarch64")]
#[test]
fn pauth_trap_enablement_proof() {
    if let Ok(scenario) = std::env::var(CHILD_ENV) {
        run_child(&scenario);
        return;
    }
    // (scenario, gate env for the child, expected signal)
    for (scenario, gate, signal) in [
        ("gate-on", Some("1"), None),
        ("segv-rewrite-fault", Some("1"), None),
        ("gate-off", None, Some(libc_sigill())),
        ("unregistered", Some("1"), Some(libc_sigill())),
        ("pacga-chain", Some("1"), Some(libc_sigill())),
    ] {
        let (status, out) = spawn_child(scenario, gate);
        eprintln!("--- {scenario} ---\n{out}");
        assert!(
            out.contains(&format!("PAUTH-PROOF {scenario} start")),
            "{scenario}: child never started:\n{out}"
        );
        match signal {
            None => {
                assert!(
                    status.success(),
                    "{scenario}: child failed: {status}\n{out}"
                );
                assert!(
                    out.contains(&format!("PAUTH-PROOF {scenario} done"))
                        || out.contains(&format!("PAUTH-PROOF {scenario} skip-pauth-host")),
                    "{scenario}: no completion marker:\n{out}"
                );
            }
            Some(sig) => {
                use std::os::unix::process::ExitStatusExt;
                assert_eq!(
                    status.signal(),
                    Some(sig),
                    "{scenario}: expected death by SIGILL, got {status}\n{out}"
                );
                assert!(
                    !out.contains("survived"),
                    "{scenario}: trapping word was swallowed:\n{out}"
                );
            }
        }
    }
}

#[cfg(target_arch = "aarch64")]
fn libc_sigill() -> i32 {
    4 // SIGILL on Linux/aarch64
}

#[cfg(target_arch = "aarch64")]
fn spawn_child(scenario: &str, gate: Option<&str>) -> (std::process::ExitStatus, String) {
    use std::io::Read;
    let exe = std::env::current_exe().unwrap();
    let runner = [
        "PAUTH_TRAP_PROOF_RUNNER",
        "CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUNNER",
        "CARGO_TARGET_AARCH64_LINUX_ANDROID_RUNNER",
        "IOS_RUNTIME_XPC_RUNNER",
    ]
    .iter()
    .find_map(|name| std::env::var(name).ok().filter(|r| !r.trim().is_empty()));
    let mut cmd = match &runner {
        Some(runner) => {
            // Runner may carry args, e.g. "qemu-aarch64 -cpu cortex-a53".
            let mut parts = runner.split_whitespace();
            let mut cmd = std::process::Command::new(parts.next().unwrap());
            cmd.args(parts).arg(&exe);
            cmd
        }
        None => std::process::Command::new(&exe),
    };
    cmd.args(["--exact", "pauth_trap_enablement_proof", "--nocapture"])
        .env(CHILD_ENV, scenario)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    match gate {
        Some(value) => {
            cmd.env(native_executor::pauth_trap::PAUTH_TRAP_ENV, value);
        }
        None => {
            cmd.env_remove(native_executor::pauth_trap::PAUTH_TRAP_ENV);
        }
    }
    let mut child = cmd.spawn().expect("proof child spawns");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(60);
    let status = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "{scenario}: child hangs"
        );
        std::thread::sleep(std::time::Duration::from_millis(10));
    };
    let mut out = String::new();
    if let Some(mut stdout) = child.stdout.take() {
        let _ = stdout.read_to_string(&mut out);
    }
    if let Some(mut stderr) = child.stderr.take() {
        let mut err = String::new();
        let _ = stderr.read_to_string(&mut err);
        out.push_str(&err);
    }
    (status, out)
}

// ---- child scenarios ----

#[cfg(target_arch = "aarch64")]
mod imp {
    use guest_memory::isa::plain_equivalent;
    use native_executor::{counter_emulation, pauth_trap};
    use std::io::Write;

    // Guest sequence. Called as fn(cell: *const u64, helper,
    // diversifier) -> u64; every PAuth/RCpc word traps on a
    // CPU without the features and must resume plain.
    pub const GUEST: &[u32] = &[
        0xa9bf_7bfd, // stp x29, x30, [sp, #-16]!
        0xdac1_0041, // pacia x1, x2
        0xdac1_1041, // autia x1, x2
        0xdac1_43e1, // xpaci x1
        0xf820_0403, // ldraa x3, [x0]
        0xf8bf_c004, // ldapr x4, [x0]
        0xd940_8005, // ldapur x5, [x0, #8]
        0x8b04_0060, // add x0, x3, x4
        0x8b05_0000, // add x0, x0, x5
        0xd73f_0822, // blraa x1, x2
        0xa8c1_7bfd, // ldp x29, x30, [sp], #16
        0xd65f_0bff, // retaa
        0xd71f_0822, // braa x1, x2   (second entry, tail jump)
    ];
    pub const BRAA_ENTRY: usize = 12;

    extern "C" fn add7(x: u64) -> u64 {
        x + 7
    }

    fn marker(text: &str) {
        println!("PAUTH-PROOF {text}");
        let _ = std::io::stdout().flush();
    }

    /// One RX page holding `words`, registered in the guest
    /// RX table when `register` is set. Leaked on purpose:
    /// the child exits right after the scenario.
    fn rx_page(words: &[u32], register: bool) -> usize {
        // SAFETY: plain libc mapping calls; sizes are one
        // host granule, words fit, result checked.
        unsafe {
            let granule = libc_sysconf_pagesize();
            let page = libc_mmap(granule);
            assert_ne!(page, usize::MAX, "mmap guest page");
            for (i, word) in words.iter().enumerate() {
                core::ptr::write_volatile((page + i * 4) as *mut u32, *word);
            }
            assert_eq!(libc_mprotect(page, granule, 1 | 4), 0, "mprotect RX");
            if register {
                assert!(
                    guest_memory::rx_ranges::register_rx_range(page, page + granule),
                    "register guest RX range"
                );
            }
            page
        }
    }

    fn word_at(page: usize, index: usize) -> u32 {
        // SAFETY: page is the RX mapping from rx_page.
        unsafe { core::ptr::read_volatile((page + index * 4) as *const u32) }
    }

    pub fn run_child(scenario: &str) {
        marker(&format!("{scenario} start"));
        assert!(
            counter_emulation::install_counter_emulation(),
            "handler installs on aarch64"
        );
        match scenario {
            "gate-on" => gate_on(),
            "segv-rewrite-fault" => segv_rewrite_fault(),
            "gate-off" => {
                assert!(!pauth_trap::gate_on(), "gate off without env");
                let page = rx_page(&[0xdac1_1020, 0xd65f_03c0], true); // autia x0, x1; ret
                call0(page);
                marker("gate-off survived");
            }
            "unregistered" => {
                assert!(pauth_trap::gate_on(), "gate on from env");
                let page = rx_page(&[0xdac1_1020, 0xd65f_03c0], false);
                call0(page);
                marker("unregistered survived");
            }
            "pacga-chain" => {
                assert!(pauth_trap::gate_on(), "gate on from env");
                let page = rx_page(&[0x9ac0_3020, 0xd65f_03c0], true); // pacga x0, x1, x2; ret
                call0(page);
                marker("pacga-chain survived");
            }
            other => panic!("unknown scenario {other}"),
        }
    }

    fn call0(page: usize) {
        // SAFETY: page holds [trapping word, ret]; if the
        // trap is mishandled the child dies, which is the
        // assertion the parent makes.
        let f: extern "C" fn() -> u64 = unsafe { core::mem::transmute(page) };
        let _ = f();
    }

    fn gate_on() {
        assert!(pauth_trap::gate_on(), "gate on from env");
        let options = pauth_trap::cached_options();
        if !options.pac {
            // Native FEAT_PAuth: words execute, never trap,
            // and this plain-pointer sequence is unsound
            // there. The proof CPU is PAuth-less (qemu
            // cortex-a53 / Snapdragon 720G class).
            marker("gate-on skip-pauth-host");
            return;
        }
        let page = rx_page(GUEST, true);
        let cell = [40u64, 2u64];
        // SAFETY: GUEST follows the fn signature; cell and
        // helper outlive the call.
        let guest: extern "C" fn(*const u64, usize, u64) -> u64 =
            unsafe { core::mem::transmute(page) };
        let rewrites_before = pauth_trap::rewrite_count();
        let chains_before = pauth_trap::chain_count();

        // First run: pac/aut/xpac/ldraa/ldapr/ldapur/blraa/
        // retaa trap and resume plain. 40 + 40 + 2, helper +7.
        assert_eq!(guest(cell.as_ptr(), add7 as *const () as usize, 0x1234), 89);
        // braa entry: tail jump to the helper, 100 + 7.
        let braa: extern "C" fn(u64, usize, u64) -> u64 =
            unsafe { core::mem::transmute(page + BRAA_ENTRY * 4) };
        assert_eq!(braa(100, add7 as *const () as usize, 0x1234), 107);

        // Every word the host cannot execute is now its plain
        // equivalent in place; the rest is untouched.
        // A mappable word ends plain (trapped and rewritten
        // in place) or, for forms this CPU executes with
        // plain semantics despite lacking the feature
        // (retaa on qemu cortex-a53), unchanged. Nothing may
        // change to anything else. The register pac/aut/xpac
        // and ldraa forms are UNALLOCATED without FEAT_PAuth
        // on every CPU, so those four must have trapped.
        let mut expected_rewrites = 0u64;
        for (i, &word) in GUEST.iter().enumerate() {
            match plain_equivalent(word, options) {
                Some(Ok((plain, _))) if word_at(page, i) == plain => {
                    expected_rewrites += 1;
                }
                Some(Ok(_)) => {
                    assert_eq!(word_at(page, i), word, "word {i} native-plain or rewritten");
                    assert!(!(1..=4).contains(&i), "word {i} must trap without PAuth");
                }
                _ => assert_eq!(word_at(page, i), word, "word {i} untouched"),
            }
        }
        assert!(expected_rewrites >= 4, "core pac forms trapped and rewrote");
        assert_eq!(
            pauth_trap::rewrite_count() - rewrites_before,
            expected_rewrites,
            "one in-place rewrite per trapping word"
        );
        assert_eq!(pauth_trap::chain_count(), chains_before, "nothing chained");

        // Second run executes the plain words directly: same
        // result, zero new traps/rewrites.
        assert_eq!(guest(cell.as_ptr(), add7 as *const () as usize, 0x1234), 89);
        assert_eq!(braa(100, add7 as *const () as usize, 0x1234), 107);
        assert_eq!(
            pauth_trap::rewrite_count() - rewrites_before,
            expected_rewrites,
            "plain words do not trap again"
        );

        // The counter path the pauth block extends still
        // works with the gate on: mrs x3, cntpct_el0.
        let counter_page = rx_page(&[0xd53b_e023, 0xaa03_03e0, 0xd65f_03c0], true);
        let counter: extern "C" fn() -> u64 = unsafe { core::mem::transmute(counter_page) };
        assert!(counter() > 0, "counter mrs emulated, gate on");
        assert_eq!(
            pauth_trap::rewrite_count() - rewrites_before,
            expected_rewrites,
            "counter trap is not a pauth rewrite"
        );
        marker(&format!(
            "gate-on done rewrites={expected_rewrites} options pac={} rcpc={}",
            options.pac, options.rcpc
        ));
    }

    /// SIGSEGV instruction-side path with an unrewritable
    /// granule: exec protection revoked after registration
    /// and the RX->RW toggle denied (shared mapping of a
    /// read-only file, the off-device shape of a W^X denial).
    /// Each fetch faults SIGSEGV at the PC; the handler must
    /// emulate the plain equivalent and move on — `autia`
    /// advances to `braa`, `braa` branches to the helper —
    /// never loop on one word, never rewrite, never chain.
    fn segv_rewrite_fault() {
        assert!(pauth_trap::gate_on(), "gate on from env");
        if !pauth_trap::cached_options().pac {
            marker("segv-rewrite-fault skip-pauth-host");
            return;
        }
        use std::os::unix::io::AsRawFd;
        // autia x0, x1; braa x1, x2
        let words: [u32; 2] = [0xdac1_1020, 0xd71f_0822];
        let granule = unsafe { libc_sysconf_pagesize() };
        let mut bytes = vec![0u8; granule];
        for (i, word) in words.iter().enumerate() {
            bytes[i * 4..i * 4 + 4].copy_from_slice(&word.to_le_bytes());
        }
        // Beside the test binary: a directory known to allow
        // exec mappings, unlike a possibly-noexec temp dir.
        let path = std::env::current_exe()
            .unwrap()
            .with_file_name(format!("pauth-proof-{}.bin", std::process::id()));
        std::fs::write(&path, &bytes).expect("write guest page file");
        let file = std::fs::File::open(&path).expect("reopen guest page read-only");
        // SAFETY: shared read/exec mapping of the read-only
        // file, then exec revoked; result checked. The
        // mapping is leaked like rx_page's; the child exits
        // right after the scenario.
        let page = unsafe {
            let page = mmap(
                core::ptr::null_mut(),
                granule,
                1 | 4, // PROT_READ | PROT_EXEC
                0x01,  // MAP_SHARED
                file.as_raw_fd(),
                0,
            ) as usize;
            assert_ne!(page, usize::MAX, "mmap shared guest page");
            assert_eq!(libc_mprotect(page, granule, 1), 0, "revoke exec");
            page
        };
        assert!(
            guest_memory::rx_ranges::register_rx_range(page, page + granule),
            "register guest RX range"
        );
        let guest: extern "C" fn(u64, usize, u64) -> u64 = unsafe { core::mem::transmute(page) };
        let rewrites_before = pauth_trap::rewrite_count();
        let chains_before = pauth_trap::chain_count();
        let emulations_before = pauth_trap::emulation_count();

        // Two runs: the words are never rewritten, so each
        // run traps and emulates both words again — bounded
        // per execution, correct result every time.
        for run in 1..=2u64 {
            assert_eq!(
                guest(41, add7 as *const () as usize, 0x1234),
                48,
                "run {run}: emulated autia + braa reach the helper"
            );
            assert_eq!(
                pauth_trap::emulation_count() - emulations_before,
                2 * run,
                "run {run}: one emulation per trapping word"
            );
        }
        assert_eq!(
            pauth_trap::rewrite_count(),
            rewrites_before,
            "unwritable granule is never rewritten"
        );
        assert_eq!(pauth_trap::chain_count(), chains_before, "nothing chained");
        assert_eq!(word_at(page, 0), words[0], "guest text untouched");
        assert_eq!(word_at(page, 1), words[1], "guest text untouched");
        assert_eq!(pauth_trap::last_error(), None, "no restore failure");
        assert!(!pauth_trap::rewriting_disabled(), "latch not set");
        let _ = std::fs::remove_file(&path);
        marker("segv-rewrite-fault done emulations=4");
    }

    // libc is a normal (not dev) dependency of this crate,
    // so the harness declares the three calls it needs.
    extern "C" {
        fn mmap(
            addr: *mut core::ffi::c_void,
            len: usize,
            prot: i32,
            flags: i32,
            fd: i32,
            offset: i64,
        ) -> *mut core::ffi::c_void;
        fn mprotect(addr: *mut core::ffi::c_void, len: usize, prot: i32) -> i32;
        fn sysconf(name: i32) -> i64;
    }

    unsafe fn libc_sysconf_pagesize() -> usize {
        // _SC_PAGESIZE = 30 on Linux.
        let page = sysconf(30);
        if page >= 4096 && (page as usize).is_power_of_two() {
            page as usize
        } else {
            4096
        }
    }

    unsafe fn libc_mmap(len: usize) -> usize {
        // PROT_READ|PROT_WRITE, MAP_PRIVATE|MAP_ANONYMOUS.
        mmap(core::ptr::null_mut(), len, 1 | 2, 0x02 | 0x20, -1, 0) as usize
    }

    unsafe fn libc_mprotect(page: usize, len: usize, prot: i32) -> i32 {
        mprotect(page as *mut core::ffi::c_void, len, prot)
    }
}

#[cfg(target_arch = "aarch64")]
use imp::run_child;
