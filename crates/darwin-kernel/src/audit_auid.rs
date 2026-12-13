//! Audit user id state: `getauid`/`setauid`,
//! `getaudit_addr`, and `TASK_AUDIT_TOKEN`.
//!
//! One process/task carries one audit uid. A process that
//! never had one assigned reads `AU_DEFAUDITID`
//! (`(uid_t)-1`) everywhere the value surfaces: through
//! `getauid`, as word 0 of the `auditinfo_addr` struct
//! `getaudit_addr` fills, and as word 0 of the audit token
//! `task_info(TASK_AUDIT_TOKEN)` returns. No identity is
//! invented for an unset process.
//!
//! Rules modeled (oracle semantics from iDroid be45f12,
//! `docs/reference/idroid.md` round 70; GPL-3.0, behavior
//! only, this code is ours):
//!
//! - `getauid`/`setauid` with a NULL or bad pointer fail
//!   `EFAULT`. A bad pointer here is NULL or not 4-byte
//!   aligned in the address form, and `None` in the
//!   reference form; the guest-memory dispatch in `lib.rs`
//!   additionally fails `EFAULT` for an address outside
//!   every live mapping.
//! - `setauid` with effective uid != 0 fails `EPERM` and
//!   leaves the audit uid untouched. The pointer is
//!   validated first, so a bad pointer from a non-root
//!   caller is `EFAULT`, not `EPERM`.
//! - `task_info` flavor 15 (`TASK_AUDIT_TOKEN`) with an
//!   output capacity under 8 words writes nothing and
//!   reports a count of 0. With room for 8 words it writes
//!   the token and reports 8: auid, euid, egid, ruid, rgid,
//!   pid, asid, pidversion, in that order.
//!
//! Setting the audit uid to `AU_DEFAUDITID` as root returns
//! the process to the unset state.

use crate::round11::AuditToken11;
use crate::DarwinError;

/// `AU_DEFAUDITID`: the audit uid of a process with none
/// assigned, `(uid_t)-1`.
pub const AU_DEFAUDITID: u32 = u32::MAX;

/// `task_info` flavor for the audit token
/// (`mach/task_info.h`).
pub const TASK_AUDIT_TOKEN: u32 = 15;

/// Words in an `audit_token_t`.
pub const AUDIT_TOKEN_WORDS: usize = 8;

/// Words in a `struct auditinfo_addr`: auid, mask success,
/// mask failure, terminal port, terminal address (4 words),
/// asid, flags.
pub const AUDITINFO_ADDR_WORDS: usize = 10;

pub const EPERM: i32 = 1;
pub const EFAULT: i32 = 14;
pub const EINVAL: i32 = 22;

fn errno(call: &'static str, errno: i32) -> DarwinError {
    DarwinError::SystemCall { call, errno }
}

/// Whether a guest `au_id_t *` is bad on its face: NULL or
/// not aligned for the 4-byte value it points at. Whether
/// the address is mapped is the guest-memory layer's check.
pub fn audit_ptr_is_bad(addr: u64) -> bool {
    addr == 0 || addr % 4 != 0
}

/// One process/task's audit state: the audit uid plus the
/// credentials the audit token and `auditinfo_addr` report.
///
/// Defaults match the single guest process identity used
/// across this crate (uid/euid 501, gid/egid 20, pid 1),
/// with the audit uid unset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProcessAuditState {
    auid: u32,
    pub euid: u32,
    pub egid: u32,
    pub ruid: u32,
    pub rgid: u32,
    pub pid: i32,
    pub asid: u32,
    pub pidversion: u32,
    pub mask_success: u32,
    pub mask_failure: u32,
    pub terminal_port: u32,
    pub terminal_addr: [u32; 4],
    pub flags: u32,
}

impl Default for ProcessAuditState {
    fn default() -> Self {
        Self {
            auid: AU_DEFAUDITID,
            euid: 501,
            egid: 20,
            ruid: 501,
            rgid: 20,
            pid: 1,
            asid: 0,
            pidversion: 1,
            mask_success: 0,
            mask_failure: 0,
            terminal_port: 0,
            terminal_addr: [0; 4],
            flags: 0,
        }
    }
}

impl ProcessAuditState {
    pub fn new() -> Self {
        Self::default()
    }

    /// A state for a process with the given credentials and
    /// no audit uid assigned yet.
    pub fn with_credentials(
        euid: u32,
        egid: u32,
        ruid: u32,
        rgid: u32,
        pid: i32,
        asid: u32,
        pidversion: u32,
    ) -> Self {
        Self {
            euid,
            egid,
            ruid,
            rgid,
            pid,
            asid,
            pidversion,
            ..Self::default()
        }
    }

    /// The audit uid as the raw word: `AU_DEFAUDITID`
    /// (`0xffffffff`) while unset.
    pub fn auid_word(&self) -> u32 {
        self.auid
    }

    /// The audit uid as a signed id: -1 while unset.
    pub fn auid(&self) -> i32 {
        self.auid as i32
    }

    pub fn is_unset(&self) -> bool {
        self.auid == AU_DEFAUDITID
    }

    /// `getauid(au_id_t *)`: write the audit uid through
    /// `out`. `None` is the NULL/bad-pointer form and fails
    /// `EFAULT` without writing.
    pub fn getauid(&self, out: Option<&mut u32>) -> Result<(), DarwinError> {
        match out {
            Some(slot) => {
                *slot = self.auid;
                Ok(())
            }
            None => Err(errno("getauid", EFAULT)),
        }
    }

    /// Address form of `getauid` for dispatch layers that
    /// carry the guest pointer as a number and perform the
    /// write themselves: validates the pointer, returns the
    /// word to store.
    pub fn getauid_at(&self, addr: u64) -> Result<u32, DarwinError> {
        if audit_ptr_is_bad(addr) {
            return Err(errno("getauid", EFAULT));
        }
        Ok(self.auid)
    }

    /// `setauid(const au_id_t *)`: read the new audit uid
    /// from `input`. `None` fails `EFAULT`; a non-root
    /// effective uid fails `EPERM` and changes nothing.
    pub fn setauid(&mut self, input: Option<&u32>) -> Result<(), DarwinError> {
        let value = match input {
            Some(value) => *value,
            None => return Err(errno("setauid", EFAULT)),
        };
        self.setauid_value(value)
    }

    /// Address form of `setauid`: `addr` is the guest
    /// pointer, `value` the word the dispatch layer read
    /// from it (`None` when the read itself faulted).
    pub fn setauid_at(&mut self, addr: u64, value: Option<u32>) -> Result<(), DarwinError> {
        if audit_ptr_is_bad(addr) {
            return Err(errno("setauid", EFAULT));
        }
        match value {
            Some(value) => self.setauid_value(value),
            None => Err(errno("setauid", EFAULT)),
        }
    }

    /// The privilege rule shared by both `setauid` forms.
    pub fn setauid_value(&mut self, value: u32) -> Result<(), DarwinError> {
        if self.euid != 0 {
            return Err(errno("setauid", EPERM));
        }
        self.auid = value;
        Ok(())
    }

    /// The `struct auditinfo_addr` words `getaudit_addr`
    /// fills. Word 0 is the audit uid, -1 while unset.
    pub fn auditinfo_addr_words(&self) -> [u32; AUDITINFO_ADDR_WORDS] {
        [
            self.auid,
            self.mask_success,
            self.mask_failure,
            self.terminal_port,
            self.terminal_addr[0],
            self.terminal_addr[1],
            self.terminal_addr[2],
            self.terminal_addr[3],
            self.asid,
            self.flags,
        ]
    }

    /// `getaudit_addr(struct auditinfo_addr *)`: `None` is
    /// the NULL/bad-pointer form and fails `EFAULT`.
    pub fn getaudit_addr(
        &self,
        out: Option<&mut [u32; AUDITINFO_ADDR_WORDS]>,
    ) -> Result<(), DarwinError> {
        match out {
            Some(slot) => {
                *slot = self.auditinfo_addr_words();
                Ok(())
            }
            None => Err(errno("getaudit_addr", EFAULT)),
        }
    }

    /// This process's audit token, word 0 carrying the real
    /// audit uid (-1 while unset).
    pub fn audit_token(&self) -> AuditToken11 {
        AuditToken11 {
            auid: self.auid,
            euid: self.euid,
            egid: self.egid,
            ruid: self.ruid,
            rgid: self.rgid,
            pid: self.pid,
            asid: self.asid,
            pidversion: self.pidversion,
        }
    }

    /// `task_info(task, TASK_AUDIT_TOKEN, out, &count)`:
    /// `capacity_words` is the caller's count on entry.
    /// Under 8 words nothing is written and the reported
    /// count is 0; otherwise the 8 token words are written
    /// and the reported count is 8.
    pub fn task_audit_token(&self, capacity_words: usize, out: &mut [u32]) -> usize {
        if capacity_words < AUDIT_TOKEN_WORDS || out.len() < AUDIT_TOKEN_WORDS {
            return 0;
        }
        out[..AUDIT_TOKEN_WORDS].copy_from_slice(&self.audit_token().to_words11());
        AUDIT_TOKEN_WORDS
    }

    /// `task_info` flavor dispatch for the flavors this
    /// state serves. Only `TASK_AUDIT_TOKEN` (15) is
    /// modeled; any other flavor is `EINVAL`.
    pub fn task_info_flavor(
        &self,
        flavor: u32,
        capacity_words: usize,
        out: &mut [u32],
    ) -> Result<usize, DarwinError> {
        match flavor {
            TASK_AUDIT_TOKEN => Ok(self.task_audit_token(capacity_words, out)),
            _ => Err(errno("task_info", EINVAL)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn errno_of(result: Result<(), DarwinError>) -> i32 {
        match result {
            Err(DarwinError::SystemCall { errno, .. }) => errno,
            other => panic!("expected errno error, got {other:?}"),
        }
    }

    #[test]
    fn unset_auid_reads_minus_one_everywhere() {
        let state = ProcessAuditState::new();
        assert_eq!(state.auid(), -1);
        assert_eq!(state.auid_word(), AU_DEFAUDITID);
        assert!(state.is_unset());

        let mut out = 123u32;
        state.getauid(Some(&mut out)).unwrap();
        assert_eq!(out as i32, -1);

        let mut addr = [7u32; AUDITINFO_ADDR_WORDS];
        state.getaudit_addr(Some(&mut addr)).unwrap();
        assert_eq!(addr[0] as i32, -1);

        let mut token = [7u32; AUDIT_TOKEN_WORDS];
        assert_eq!(state.task_audit_token(8, &mut token), 8);
        assert_eq!(token[0] as i32, -1);
    }

    #[test]
    fn set_get_round_trip_as_root() {
        let mut state = ProcessAuditState::new();
        state.euid = 0;
        state.setauid(Some(&777)).unwrap();
        let mut out = 0u32;
        state.getauid(Some(&mut out)).unwrap();
        assert_eq!(out, 777);
        assert_eq!(state.auditinfo_addr_words()[0], 777);
        // Root can also return the process to unset.
        state.setauid(Some(&AU_DEFAUDITID)).unwrap();
        assert_eq!(state.auid(), -1);
    }

    #[test]
    fn setauid_non_root_is_eperm_and_changes_nothing() {
        let mut state = ProcessAuditState::new();
        assert_eq!(state.euid, 501);
        assert_eq!(errno_of(state.setauid(Some(&777))), EPERM);
        assert_eq!(state.auid(), -1);
        // Even setting the value it already holds is refused.
        assert_eq!(errno_of(state.setauid(Some(&AU_DEFAUDITID))), EPERM);
    }

    #[test]
    fn null_and_bad_pointers_are_efault() {
        let mut state = ProcessAuditState::new();
        state.euid = 0;
        assert_eq!(errno_of(state.getauid(None)), EFAULT);
        assert_eq!(errno_of(state.setauid(None)), EFAULT);
        assert_eq!(errno_of(state.getaudit_addr(None)), EFAULT);
        assert_eq!(state.getauid_at(0), Err(errno("getauid", EFAULT)));
        assert_eq!(state.getauid_at(0x1002), Err(errno("getauid", EFAULT)));
        assert_eq!(state.getauid_at(0x1000).unwrap(), AU_DEFAUDITID);
        assert_eq!(errno_of(state.setauid_at(0, Some(1))), EFAULT);
        assert_eq!(errno_of(state.setauid_at(0x1000, None)), EFAULT);
        state.setauid_at(0x1000, Some(42)).unwrap();
        assert_eq!(state.auid(), 42);
        // Bad pointer wins over the privilege check.
        state.euid = 501;
        assert_eq!(errno_of(state.setauid(None)), EFAULT);
        assert_eq!(state.auid(), 42);
    }

    #[test]
    fn task_audit_token_capacity_rule_and_word_order() {
        let mut state = ProcessAuditState::with_credentials(0, 20, 501, 20, 4242, 9, 3);
        state.setauid(Some(&777)).unwrap();

        // Capacity under 8: count 0, output untouched.
        for capacity in [0usize, 1, 7] {
            let mut out = [0xdead_beefu32; AUDIT_TOKEN_WORDS];
            assert_eq!(state.task_audit_token(capacity, &mut out), 0);
            assert_eq!(out, [0xdead_beef; AUDIT_TOKEN_WORDS]);
        }

        // Capacity 8 or more: auid, euid, egid, ruid, rgid,
        // pid, asid, pidversion.
        let mut out = [0u32; 16];
        assert_eq!(
            state
                .task_info_flavor(TASK_AUDIT_TOKEN, 16, &mut out)
                .unwrap(),
            8
        );
        assert_eq!(&out[..8], &[777, 0, 20, 501, 20, 4242, 9, 3]);
        assert_eq!(&out[8..], &[0; 8]);

        // Other flavors are not modeled here.
        let mut out = [0u32; 8];
        assert!(matches!(
            state.task_info_flavor(4, 8, &mut out),
            Err(DarwinError::SystemCall { errno: EINVAL, .. })
        ));
    }

    #[test]
    fn auditinfo_addr_word_layout() {
        let mut state = ProcessAuditState::with_credentials(0, 20, 501, 20, 4242, 9, 3);
        state.setauid(Some(&777)).unwrap();
        state.mask_success = 5;
        state.mask_failure = 9;
        state.terminal_port = 0x1234;
        state.terminal_addr = [10, 0, 0, 1];
        state.flags = 2;
        assert_eq!(
            state.auditinfo_addr_words(),
            [777, 5, 9, 0x1234, 10, 0, 0, 1, 9, 2]
        );
    }
}
