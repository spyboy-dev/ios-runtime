//! `proc_pidinfo` core: `PROC_PIDTBSDINFO`, `PROC_PIDTASKINFO`,
//! and the combined `PROC_PIDTASKALLINFO`.
//!
//! Layouts and flavor numbers are from the public XNU header
//! `bsd/sys/proc_info.h`: `struct proc_bsdinfo` is 136 bytes,
//! `struct proc_taskinfo` is 96 bytes, and
//! `struct proc_taskallinfo` is the two back to back, 232 bytes.
//! The combined flavor is composed from the same two builders as
//! the single flavors, so all three agree byte for byte; a buffer
//! even one byte short of the flavor's struct is refused with
//! `ENOMEM` before anything is written, never partially filled
//! and never answered with `ENOTSUP` (capture-thread setup in
//! ReplayKit-style code treats that refusal as fatal).
//!
//! Semantics only, written from the header: no code from any
//! other implementation. Guest dispatch is not wired yet: the
//! C_FN stub table is full (1024 slots, last index taken), so
//! binding `_proc_pidinfo` waits for a table slot or a
//! multiplexed bridge op. This module is the core that dispatch
//! will call.
//!
//! Honest limits: counters the layer does not track (faults,
//! pageins, Mach messages, context switches, CPU time, virtual
//! and resident size) report 0 until a caller fills them in on
//! [`ProcInfoState`]. There is one guest process; any other pid
//! is `ESRCH`.

use crate::{DarwinError, GUEST_PID};

/// `proc_pidinfo` flavors (`bsd/sys/proc_info.h`). Only the
/// three implemented here are named; other flavors are `EINVAL`,
/// matching the kernel's unknown-flavor refusal.
pub const PROC_PIDTASKALLINFO: i32 = 2;
pub const PROC_PIDTBSDINFO: i32 = 3;
pub const PROC_PIDTASKINFO: i32 = 4;

/// `MAXCOMLEN` in `sys/param.h`: `pbi_comm` is this many bytes,
/// `pbi_name` twice that.
pub const MAXCOMLEN: usize = 16;

/// `sizeof(struct proc_bsdinfo)`.
pub const PROC_BSDINFO_SIZE: usize = 136;
/// `sizeof(struct proc_taskinfo)`.
pub const PROC_TASKINFO_SIZE: usize = 96;
/// `sizeof(struct proc_taskallinfo)`: bsdinfo then taskinfo.
pub const PROC_TASKALLINFO_SIZE: usize = PROC_BSDINFO_SIZE + PROC_TASKINFO_SIZE;

/// Darwin errno values this call returns.
pub const ESRCH: i32 = 3;
pub const ENOMEM: i32 = 12;
pub const EINVAL: i32 = 22;

/// `pbi_flags` bits (`proc_info.h`): the guest is a 64-bit
/// session leader.
pub const PROC_FLAG_LP64: u32 = 0x0000_0010;
pub const PROC_FLAG_SLEADER: u32 = 0x0000_0020;

/// `pbi_status` values (`sys/proc.h`): the guest is running.
pub const SRUN: u32 = 2;

/// `pti_policy` (`mach/policy.h`): timeshare scheduling.
pub const POLICY_TIMESHARE: i32 = 1;

/// The process state the three flavors report. Defaults are the
/// single guest process, agreeing with the identity syscalls
/// (`getpid` 1, `getppid` 0, `getuid` 501, `getgid` 20,
/// process group 1). Callers with better numbers (thread count,
/// open files, app name, start time) overwrite fields before
/// building; fields nobody sets stay 0 rather than invented.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcInfoState {
    pub pid: i32,
    pub ppid: i32,
    pub pgid: i32,
    pub uid: u32,
    pub gid: u32,
    pub ruid: u32,
    pub rgid: u32,
    pub svuid: u32,
    pub svgid: u32,
    /// Short command name, truncated to `MAXCOMLEN - 1` bytes
    /// plus NUL in `pbi_comm`.
    pub comm: String,
    /// Long name, truncated to `2 * MAXCOMLEN - 1` bytes plus
    /// NUL in `pbi_name`. Empty means "same as `comm`", as the
    /// kernel reports the long name only when one is set.
    pub name: String,
    /// Open file descriptors (`pbi_nfiles`).
    pub nfiles: u32,
    /// Nice value (`pbi_nice`).
    pub nice: i32,
    /// Process start time (`pbi_start_tvsec`/`tvusec`).
    pub start_tvsec: u64,
    pub start_tvusec: u64,
    /// Task counters (`proc_taskinfo`); 0 when untracked.
    pub virtual_size: u64,
    pub resident_size: u64,
    pub total_user: u64,
    pub total_system: u64,
    pub threads_user: u64,
    pub threads_system: u64,
    pub faults: i32,
    pub pageins: i32,
    pub cow_faults: i32,
    pub messages_sent: i32,
    pub messages_received: i32,
    pub syscalls_mach: i32,
    pub syscalls_unix: i32,
    pub csw: i32,
    /// Thread count (`pti_threadnum`) and how many are running
    /// (`pti_numrunning`). One main thread by default.
    pub threadnum: i32,
    pub numrunning: i32,
    /// Task priority (`pti_priority`); 31 is the normal user
    /// priority on Darwin.
    pub priority: i32,
}

impl Default for ProcInfoState {
    fn default() -> Self {
        Self {
            pid: GUEST_PID,
            ppid: 0,
            pgid: GUEST_PID,
            uid: 501,
            gid: 20,
            ruid: 501,
            rgid: 20,
            svuid: 501,
            svgid: 20,
            comm: String::new(),
            name: String::new(),
            nfiles: 0,
            nice: 0,
            start_tvsec: 0,
            start_tvusec: 0,
            virtual_size: 0,
            resident_size: 0,
            total_user: 0,
            total_system: 0,
            threads_user: 0,
            threads_system: 0,
            faults: 0,
            pageins: 0,
            cow_faults: 0,
            messages_sent: 0,
            messages_received: 0,
            syscalls_mach: 0,
            syscalls_unix: 0,
            csw: 0,
            threadnum: 1,
            numrunning: 1,
            priority: 31,
        }
    }
}

fn put_u32(buf: &mut [u8], offset: usize, value: u32) {
    buf[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn put_i32(buf: &mut [u8], offset: usize, value: i32) {
    buf[offset..offset + 4].copy_from_slice(&value.to_le_bytes());
}

fn put_u64(buf: &mut [u8], offset: usize, value: u64) {
    buf[offset..offset + 8].copy_from_slice(&value.to_le_bytes());
}

/// Copy `text` into a fixed kernel name field, truncating so the
/// field always ends NUL-terminated inside its own width.
fn put_name(buf: &mut [u8], offset: usize, width: usize, text: &str) {
    let bytes = text.as_bytes();
    let n = bytes.len().min(width - 1);
    buf[offset..offset + n].copy_from_slice(&bytes[..n]);
}

/// `struct proc_bsdinfo`, field offsets from `proc_info.h`.
pub fn build_bsdinfo(state: &ProcInfoState) -> [u8; PROC_BSDINFO_SIZE] {
    let mut buf = [0u8; PROC_BSDINFO_SIZE];
    put_u32(&mut buf, 0, PROC_FLAG_LP64 | PROC_FLAG_SLEADER); // pbi_flags
    put_u32(&mut buf, 4, SRUN); // pbi_status
    put_u32(&mut buf, 8, 0); // pbi_xstatus
    put_u32(&mut buf, 12, state.pid as u32); // pbi_pid
    put_u32(&mut buf, 16, state.ppid as u32); // pbi_ppid
    put_u32(&mut buf, 20, state.uid); // pbi_uid
    put_u32(&mut buf, 24, state.gid); // pbi_gid
    put_u32(&mut buf, 28, state.ruid); // pbi_ruid
    put_u32(&mut buf, 32, state.rgid); // pbi_rgid
    put_u32(&mut buf, 36, state.svuid); // pbi_svuid
    put_u32(&mut buf, 40, state.svgid); // pbi_svgid
                                        // 44: rfu_1, stays 0.
    put_name(&mut buf, 48, MAXCOMLEN, &state.comm); // pbi_comm
    let name = if state.name.is_empty() {
        &state.comm
    } else {
        &state.name
    };
    put_name(&mut buf, 64, 2 * MAXCOMLEN, name); // pbi_name
    put_u32(&mut buf, 96, state.nfiles); // pbi_nfiles
    put_u32(&mut buf, 100, state.pgid as u32); // pbi_pgid
    put_u32(&mut buf, 104, 0); // pbi_pjobc
    put_u32(&mut buf, 108, u32::MAX); // e_tdev: NODEV, no tty
    put_u32(&mut buf, 112, 0); // e_tpgid
    put_i32(&mut buf, 116, state.nice); // pbi_nice
    put_u64(&mut buf, 120, state.start_tvsec); // pbi_start_tvsec
    put_u64(&mut buf, 128, state.start_tvusec); // pbi_start_tvusec
    buf
}

/// `struct proc_taskinfo`, field offsets from `proc_info.h`.
pub fn build_taskinfo(state: &ProcInfoState) -> [u8; PROC_TASKINFO_SIZE] {
    let mut buf = [0u8; PROC_TASKINFO_SIZE];
    put_u64(&mut buf, 0, state.virtual_size); // pti_virtual_size
    put_u64(&mut buf, 8, state.resident_size); // pti_resident_size
    put_u64(&mut buf, 16, state.total_user); // pti_total_user
    put_u64(&mut buf, 24, state.total_system); // pti_total_system
    put_u64(&mut buf, 32, state.threads_user); // pti_threads_user
    put_u64(&mut buf, 40, state.threads_system); // pti_threads_system
    put_i32(&mut buf, 48, POLICY_TIMESHARE); // pti_policy
    put_i32(&mut buf, 52, state.faults); // pti_faults
    put_i32(&mut buf, 56, state.pageins); // pti_pageins
    put_i32(&mut buf, 60, state.cow_faults); // pti_cow_faults
    put_i32(&mut buf, 64, state.messages_sent); // pti_messages_sent
    put_i32(&mut buf, 68, state.messages_received); // pti_messages_received
    put_i32(&mut buf, 72, state.syscalls_mach); // pti_syscalls_mach
    put_i32(&mut buf, 76, state.syscalls_unix); // pti_syscalls_unix
    put_i32(&mut buf, 80, state.csw); // pti_csw
    put_i32(&mut buf, 84, state.threadnum); // pti_threadnum
    put_i32(&mut buf, 88, state.numrunning); // pti_numrunning
    put_i32(&mut buf, 92, state.priority); // pti_priority
    buf
}

/// `struct proc_taskallinfo`: the same two builders, back to
/// back, so the combined flavor can never disagree with the
/// single flavors.
pub fn build_taskallinfo(state: &ProcInfoState) -> [u8; PROC_TASKALLINFO_SIZE] {
    let mut buf = [0u8; PROC_TASKALLINFO_SIZE];
    buf[..PROC_BSDINFO_SIZE].copy_from_slice(&build_bsdinfo(state));
    buf[PROC_BSDINFO_SIZE..].copy_from_slice(&build_taskinfo(state));
    buf
}

/// The struct size a flavor writes, or `None` for a flavor this
/// core does not implement.
pub fn proc_pidinfo_size(flavor: i32) -> Option<usize> {
    match flavor {
        PROC_PIDTBSDINFO => Some(PROC_BSDINFO_SIZE),
        PROC_PIDTASKINFO => Some(PROC_TASKINFO_SIZE),
        PROC_PIDTASKALLINFO => Some(PROC_TASKALLINFO_SIZE),
        _ => None,
    }
}

fn errno(errno: i32) -> DarwinError {
    DarwinError::SystemCall {
        call: "proc_pidinfo",
        errno,
    }
}

/// `proc_pidinfo(pid, flavor, arg, buffer, buffersize)` core.
/// `arg` is unused by these three flavors, as in the kernel.
/// Returns the bytes written (the flavor's struct size); a
/// larger buffer keeps its tail untouched. Check order matches
/// the kernel: unknown pid `ESRCH` first, then unknown flavor
/// `EINVAL`, then a short buffer `ENOMEM` with nothing written.
pub fn proc_pidinfo(
    state: &ProcInfoState,
    pid: i32,
    flavor: i32,
    _arg: u64,
    buffer: &mut [u8],
) -> Result<usize, DarwinError> {
    if pid != state.pid {
        return Err(errno(ESRCH));
    }
    let size = proc_pidinfo_size(flavor).ok_or_else(|| errno(EINVAL))?;
    if buffer.len() < size {
        return Err(errno(ENOMEM));
    }
    match flavor {
        PROC_PIDTBSDINFO => buffer[..size].copy_from_slice(&build_bsdinfo(state)),
        PROC_PIDTASKINFO => buffer[..size].copy_from_slice(&build_taskinfo(state)),
        _ => buffer[..size].copy_from_slice(&build_taskallinfo(state)),
    }
    Ok(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> ProcInfoState {
        ProcInfoState {
            comm: "CaptureApp".to_string(),
            nfiles: 7,
            start_tvsec: 1_700_000_000,
            start_tvusec: 123_456,
            virtual_size: 1 << 32,
            resident_size: 48 * 1024 * 1024,
            threadnum: 5,
            numrunning: 2,
            ..ProcInfoState::default()
        }
    }

    fn u32_at(buf: &[u8], offset: usize) -> u32 {
        u32::from_le_bytes(buf[offset..offset + 4].try_into().unwrap())
    }

    fn i32_at(buf: &[u8], offset: usize) -> i32 {
        i32::from_le_bytes(buf[offset..offset + 4].try_into().unwrap())
    }

    #[test]
    fn probe_flavor_sizes() {
        assert_eq!(proc_pidinfo_size(PROC_PIDTBSDINFO), Some(136));
        assert_eq!(proc_pidinfo_size(PROC_PIDTASKINFO), Some(96));
        assert_eq!(proc_pidinfo_size(PROC_PIDTASKALLINFO), Some(232));
        assert_eq!(build_bsdinfo(&state()).len(), 136);
        assert_eq!(build_taskinfo(&state()).len(), 96);
        assert_eq!(build_taskallinfo(&state()).len(), 232);
    }

    #[test]
    fn probe_combined_is_bsdinfo_then_taskinfo_and_agrees_with_singles() {
        let state = state();
        let mut bsd = [0u8; 136];
        let mut task = [0u8; 96];
        let mut all = [0u8; 232];
        assert_eq!(
            proc_pidinfo(&state, 1, PROC_PIDTBSDINFO, 0, &mut bsd).unwrap(),
            136
        );
        assert_eq!(
            proc_pidinfo(&state, 1, PROC_PIDTASKINFO, 0, &mut task).unwrap(),
            96
        );
        assert_eq!(
            proc_pidinfo(&state, 1, PROC_PIDTASKALLINFO, 0, &mut all).unwrap(),
            232
        );
        // Combined == bsdinfo || taskinfo, byte for byte, and
        // each half equals the single-flavor result.
        assert_eq!(&all[..136], &bsd[..]);
        assert_eq!(&all[136..], &task[..]);
        assert_eq!(all, build_taskallinfo(&state));

        // Fields land at their header offsets and agree with
        // the identity syscalls.
        assert_eq!(u32_at(&bsd, 12), 1); // pbi_pid
        assert_eq!(u32_at(&bsd, 16), 0); // pbi_ppid
        assert_eq!(u32_at(&bsd, 20), 501); // pbi_uid
        assert_eq!(u32_at(&bsd, 24), 20); // pbi_gid
        assert_eq!(&bsd[48..58], b"CaptureApp"); // pbi_comm
        assert_eq!(bsd[58], 0);
        assert_eq!(&bsd[64..74], b"CaptureApp"); // pbi_name
        assert_eq!(u32_at(&bsd, 96), 7); // pbi_nfiles
        assert_eq!(u32_at(&bsd, 100), 1); // pbi_pgid
        assert_eq!(
            u64::from_le_bytes(bsd[120..128].try_into().unwrap()),
            1_700_000_000
        ); // pbi_start_tvsec
        assert_eq!(i32_at(&task, 48), POLICY_TIMESHARE); // pti_policy
        assert_eq!(i32_at(&task, 84), 5); // pti_threadnum
        assert_eq!(i32_at(&task, 88), 2); // pti_numrunning
    }

    #[test]
    fn probe_one_byte_short_is_enomem_and_writes_nothing() {
        let state = state();
        for (flavor, size) in [
            (PROC_PIDTBSDINFO, 136),
            (PROC_PIDTASKINFO, 96),
            (PROC_PIDTASKALLINFO, 232),
        ] {
            let mut buf = vec![0xAAu8; size - 1];
            assert_eq!(
                proc_pidinfo(&state, 1, flavor, 0, &mut buf),
                Err(errno(ENOMEM)),
                "flavor {flavor} one byte short"
            );
            assert!(buf.iter().all(|&b| b == 0xAA), "flavor {flavor} wrote");
        }
        // Exact size and oversized buffers succeed; the tail of
        // an oversized buffer is untouched.
        let mut big = vec![0xAAu8; 512];
        assert_eq!(
            proc_pidinfo(&state, 1, PROC_PIDTASKALLINFO, 0, &mut big).unwrap(),
            232
        );
        assert!(big[232..].iter().all(|&b| b == 0xAA));
    }

    #[test]
    fn probe_unknown_pid_and_flavor_are_typed_errors() {
        let state = state();
        let mut buf = [0u8; 232];
        assert_eq!(
            proc_pidinfo(&state, 999, PROC_PIDTASKALLINFO, 0, &mut buf),
            Err(errno(ESRCH))
        );
        assert_eq!(
            proc_pidinfo(&state, 0, PROC_PIDTASKALLINFO, 0, &mut buf),
            Err(errno(ESRCH))
        );
        assert_eq!(
            proc_pidinfo(&state, -1, PROC_PIDTASKALLINFO, 0, &mut buf),
            Err(errno(ESRCH))
        );
        // A real but unimplemented flavor and a nonsense flavor
        // are both EINVAL, never ENOTSUP.
        assert_eq!(
            proc_pidinfo(&state, 1, 11, 0, &mut buf), // PROC_PIDPATHINFO
            Err(errno(EINVAL))
        );
        assert_eq!(
            proc_pidinfo(&state, 1, 9999, 0, &mut buf),
            Err(errno(EINVAL))
        );
        // Check order: pid before flavor, flavor before size.
        assert_eq!(
            proc_pidinfo(&state, 999, 9999, 0, &mut []),
            Err(errno(ESRCH))
        );
        assert_eq!(
            proc_pidinfo(&state, 1, 9999, 0, &mut []),
            Err(errno(EINVAL))
        );
    }

    #[test]
    fn probe_long_names_truncate_inside_their_fields() {
        let state = ProcInfoState {
            comm: "a-very-long-process-name".to_string(),
            name: "an-even-longer-display-name-for-the-app".to_string(),
            ..ProcInfoState::default()
        };
        let bsd = build_bsdinfo(&state);
        assert_eq!(&bsd[48..63], b"a-very-long-pro");
        assert_eq!(bsd[63], 0); // pbi_comm NUL inside 16 bytes
        assert_eq!(bsd[64 + 31], 0); // pbi_name NUL inside 32 bytes
        assert_eq!(u32_at(&bsd, 96), 0); // next field unclobbered
    }
}
