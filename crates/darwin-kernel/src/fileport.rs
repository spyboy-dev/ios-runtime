//! Fileports and a host-grounded `RLIMIT_NOFILE`.
//!
//! Darwin `fileport_makeport(fd, &port)` turns a descriptor
//! into a Mach port that keeps the underlying file description
//! alive; `fileport_makefd(port)` mints a fresh descriptor for
//! the same description. The endpoint therefore survives the
//! guest closing, duplicating over, or spawn-closing the
//! descriptor number it came from: the port holds its own
//! reference. That is the model here — an endpoint is a cloned
//! `FdTarget` (shared `Rc`, offset included) held by the
//! registry, independent of any fd-table entry.
//!
//! `RLIMIT_NOFILE` is grounded in the host limit that actually
//! bounds descriptors instead of a fixed pair: the host soft
//! and hard limits are read with `getrlimit`, and at startup
//! (before fileports or logging start, so neither runs under a
//! needlessly low ceiling) the soft limit is raised toward the
//! hard limit once per process. Guest `getrlimit` reports the
//! grounded values; guest `setrlimit` keeps the existing rules
//! (soft may not exceed hard, hard may not be raised) and only
//! moves the guest-visible pair, never the host limit.
//!
//! Failures on either path are reported once per process: the
//! first failure produces a report, later ones are counted as
//! suppressed. A low host limit would otherwise make every
//! fileport transfer fail noisily.

use crate::files::{FdTarget, GuestFdTable};
use crate::mach_ports::{MachPortRegistry, MACH_PORT_DEAD, MACH_PORT_NULL};
use crate::DarwinError;
use std::collections::HashMap;
use std::fmt;
use std::sync::OnceLock;

/// `RLIM_INFINITY` in guest terms.
pub const RLIM_INFINITY: u64 = u64::MAX;

/// Ceiling for the startup soft-limit raise. A hard limit of
/// infinity (or an absurd value) is not a useful soft limit;
/// the guest still sees the real hard limit.
pub const MAX_RAISED_SOFT: u64 = 1 << 20;

/// Guest pair used only when the host limit cannot be read at
/// all (non-Unix host or a failing `getrlimit`).
pub const FALLBACK_NOFILE: (u64, u64) = (256, 1024);

// ------------------------------------------------------------ failure reporting

/// Once-per-process failure reporting: the first failure
/// yields its message, every later one is suppressed and
/// counted.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct FailureReporter {
    reported: bool,
    suppressed: u64,
}

impl FailureReporter {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a failure. Returns the message to report for the
    /// first failure only; `None` afterwards.
    pub fn report(&mut self, message: String) -> Option<String> {
        if self.reported {
            self.suppressed += 1;
            None
        } else {
            self.reported = true;
            Some(message)
        }
    }

    pub fn has_reported(&self) -> bool {
        self.reported
    }

    pub fn suppressed(&self) -> u64 {
        self.suppressed
    }
}

// ------------------------------------------------------------ NOFILE

/// A soft/hard descriptor-limit pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HostLimits {
    pub soft: u64,
    pub hard: u64,
}

/// What the startup raise attempt did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RaiseOutcome {
    /// Soft already at (or above) the raise target.
    AlreadyRaised { soft: u64, hard: u64 },
    /// Soft limit raised from `from` to `to`.
    Raised { from: u64, to: u64 },
    /// The raise was attempted and refused by the host.
    Failed { from: u64, target: u64, errno: i32 },
    /// The host limit could not be read, so nothing was tried.
    Unavailable,
}

/// The soft limit the startup raise aims for, or `None` when
/// the current soft limit is already there. The target is the
/// hard limit capped at `MAX_RAISED_SOFT`.
pub fn plan_raise_target(soft: u64, hard: u64) -> Option<u64> {
    let target = hard.min(MAX_RAISED_SOFT);
    (soft < target).then_some(target)
}

/// Apply the raise plan through an injectable setter (the host
/// `setrlimit` in production, a stub in tests). Returns the
/// resulting pair and what happened. A refused raise leaves
/// the pair unchanged.
pub fn apply_raise(
    limits: HostLimits,
    mut set_soft: impl FnMut(u64) -> Result<(), i32>,
) -> (HostLimits, RaiseOutcome) {
    match plan_raise_target(limits.soft, limits.hard) {
        None => (
            limits,
            RaiseOutcome::AlreadyRaised {
                soft: limits.soft,
                hard: limits.hard,
            },
        ),
        Some(target) => match set_soft(target) {
            Ok(()) => (
                HostLimits {
                    soft: target,
                    hard: limits.hard,
                },
                RaiseOutcome::Raised {
                    from: limits.soft,
                    to: target,
                },
            ),
            Err(errno) => (
                limits,
                RaiseOutcome::Failed {
                    from: limits.soft,
                    target,
                    errno,
                },
            ),
        },
    }
}

/// Read the host `RLIMIT_NOFILE` pair, if the host exposes it.
#[cfg(unix)]
pub fn host_nofile_limits() -> Option<HostLimits> {
    let mut raw: libc::rlimit = unsafe { std::mem::zeroed() };
    let ret = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &mut raw) };
    (ret == 0).then_some(HostLimits {
        soft: raw.rlim_cur as u64,
        hard: raw.rlim_max as u64,
    })
}

#[cfg(not(unix))]
pub fn host_nofile_limits() -> Option<HostLimits> {
    None
}

/// Raise the host soft limit to `target`, keeping the hard
/// limit as read. Errno on refusal.
#[cfg(unix)]
fn host_set_nofile_soft(target: u64) -> Result<(), i32> {
    let current = host_nofile_limits().ok_or(libc::EINVAL)?;
    let raw = libc::rlimit {
        rlim_cur: target as libc::rlim_t,
        rlim_max: current.hard as libc::rlim_t,
    };
    let ret = unsafe { libc::setrlimit(libc::RLIMIT_NOFILE, &raw) };
    if ret == 0 {
        Ok(())
    } else {
        Err(std::io::Error::last_os_error()
            .raw_os_error()
            .unwrap_or(libc::EPERM))
    }
}

#[cfg(not(unix))]
fn host_set_nofile_soft(_target: u64) -> Result<(), i32> {
    Err(1) // EPERM
}

static STARTUP_RAISE: OnceLock<RaiseOutcome> = OnceLock::new();

/// The startup point: raise the host soft descriptor limit
/// toward the hard limit, once per process. Callers run this
/// before starting fileports or log setup so neither inherits
/// a needlessly low ceiling. Later calls return the recorded
/// outcome without touching the host again.
pub fn raise_host_nofile_at_startup() -> RaiseOutcome {
    STARTUP_RAISE
        .get_or_init(|| match host_nofile_limits() {
            Some(limits) => apply_raise(limits, host_set_nofile_soft).1,
            None => RaiseOutcome::Unavailable,
        })
        .clone()
}

/// Guest-visible `RLIMIT_NOFILE` state: the grounded pair,
/// what the startup raise did, and once-per-process failure
/// reporting for this path.
#[derive(Debug, Clone)]
pub struct NofileState {
    soft: u64,
    hard: u64,
    raise_outcome: Option<RaiseOutcome>,
    failures: FailureReporter,
    pending_report: Option<String>,
}

impl NofileState {
    /// Grounded in the host: run the once-per-process startup
    /// raise, then read the pair back so the guest sees the
    /// limit actually in force. Falls back to
    /// `FALLBACK_NOFILE` only when the host pair is unreadable.
    pub fn grounded() -> Self {
        let outcome = raise_host_nofile_at_startup();
        let (soft, hard) = host_nofile_limits()
            .map(|limits| (limits.soft, limits.hard))
            .unwrap_or(FALLBACK_NOFILE);
        let mut state = Self {
            soft,
            hard,
            raise_outcome: Some(outcome.clone()),
            failures: FailureReporter::new(),
            pending_report: None,
        };
        if let RaiseOutcome::Failed {
            from,
            target,
            errno,
        } = outcome
        {
            state.record_failure(format!(
                "raising host RLIMIT_NOFILE soft limit {from} -> {target} failed (errno {errno}); guest descriptors stay bounded by {from}"
            ));
        }
        state
    }

    /// An explicit pair with no raise attempt (tests, and
    /// guests whose limit was set by the host embedder).
    pub fn with_limits(soft: u64, hard: u64) -> Self {
        Self {
            soft,
            hard,
            raise_outcome: None,
            failures: FailureReporter::new(),
            pending_report: None,
        }
    }

    /// An explicit pair plus a raise attempt through an
    /// injectable setter, so low soft/hard limits are
    /// exercisable without touching the host process limit.
    pub fn with_limits_and_raise(
        soft: u64,
        hard: u64,
        set_soft: impl FnMut(u64) -> Result<(), i32>,
    ) -> Self {
        let (limits, outcome) = apply_raise(HostLimits { soft, hard }, set_soft);
        let mut state = Self {
            soft: limits.soft,
            hard: limits.hard,
            raise_outcome: Some(outcome.clone()),
            failures: FailureReporter::new(),
            pending_report: None,
        };
        if let RaiseOutcome::Failed {
            from,
            target,
            errno,
        } = outcome
        {
            state.record_failure(format!(
                "raising host RLIMIT_NOFILE soft limit {from} -> {target} failed (errno {errno}); guest descriptors stay bounded by {from}"
            ));
        }
        state
    }

    /// The guest-visible (soft, hard) pair.
    pub fn get(&self) -> (u64, u64) {
        (self.soft, self.hard)
    }

    pub fn raise_outcome(&self) -> Option<&RaiseOutcome> {
        self.raise_outcome.as_ref()
    }

    /// Guest `setrlimit(RLIMIT_NOFILE, ...)`: the rules the
    /// batch has always enforced — soft may not exceed hard,
    /// and the hard limit may not be raised. Moves only the
    /// guest-visible pair; the host limit is untouched.
    pub fn set(&mut self, soft: u64, hard: u64) -> Result<(), DarwinError> {
        if soft > hard || hard > self.hard {
            return Err(DarwinError::InvalidArgument {
                call: "setrlimit above hard limit",
                value: soft,
            });
        }
        self.soft = soft;
        self.hard = hard;
        Ok(())
    }

    fn record_failure(&mut self, message: String) {
        if let Some(report) = self.failures.report(message) {
            self.pending_report = Some(report);
        }
    }

    /// Report a failure on this path; only the first report
    /// per process is returned.
    pub fn report_failure_once(&mut self, message: String) -> Option<String> {
        self.failures.report(message)
    }

    /// Take the pending first-failure report, if any.
    pub fn take_failure_report(&mut self) -> Option<String> {
        self.pending_report.take()
    }

    pub fn suppressed_failures(&self) -> u64 {
        self.failures.suppressed()
    }
}

impl Default for NofileState {
    fn default() -> Self {
        Self::grounded()
    }
}

// ------------------------------------------------------------ fileports

/// Typed fileport failures. `BadFd` is guest `EBADF`;
/// the port cases are guest `EINVAL`, matching Darwin
/// `fileport_makeport`/`fileport_makefd`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileportError {
    /// `fileport_makeport` on a descriptor that is not open.
    BadFd(i32),
    /// `fileport_makefd` on a port with no fileport endpoint
    /// (never made, or already destroyed).
    BadPort(u32),
    /// `MACH_PORT_NULL` passed to `fileport_makefd`.
    NullPort,
    /// `MACH_PORT_DEAD` passed to `fileport_makefd`.
    DeadPort,
}

impl FileportError {
    pub fn errno(&self) -> i32 {
        match self {
            Self::BadFd(_) => 9,                                      // EBADF
            Self::BadPort(_) | Self::NullPort | Self::DeadPort => 22, // EINVAL
        }
    }
}

impl fmt::Display for FileportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadFd(fd) => write!(f, "fileport_makeport on unopened fd {fd}"),
            Self::BadPort(port) => write!(f, "fileport_makefd on unknown port {port}"),
            Self::NullPort => write!(f, "fileport_makefd on MACH_PORT_NULL"),
            Self::DeadPort => write!(f, "fileport_makefd on MACH_PORT_DEAD"),
        }
    }
}

impl std::error::Error for FileportError {}

impl From<FileportError> for DarwinError {
    fn from(error: FileportError) -> Self {
        DarwinError::SystemCall {
            call: match error {
                FileportError::BadFd(_) => "fileport_makeport",
                _ => "fileport_makefd",
            },
            errno: error.errno(),
        }
    }
}

/// One preserved endpoint: the file description a fileport
/// keeps alive, independent of any descriptor number.
#[derive(Debug, Clone)]
pub struct FileportEndpoint {
    target: FdTarget,
    append: bool,
    origin_fd: i32,
}

impl FileportEndpoint {
    /// The descriptor the endpoint was made from. That number
    /// may since have been closed or reused; the endpoint is
    /// unaffected either way.
    pub fn origin_fd(&self) -> i32 {
        self.origin_fd
    }

    pub fn append(&self) -> bool {
        self.append
    }
}

/// A `posix_spawn` file action as it bears on inherited
/// endpoints: the child closes a descriptor, or duplicates one
/// over another. Neither may kill an endpoint the parent (or
/// the child, via a received fileport) still holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SpawnFileAction {
    Close(i32),
    Dup2 { from: i32, to: i32 },
}

/// The fileport registry: Mach port name -> preserved
/// endpoint, with once-per-process failure reporting.
#[derive(Debug)]
pub struct FileportRegistry {
    ports: MachPortRegistry,
    endpoints: HashMap<u32, FileportEndpoint>,
    failures: FailureReporter,
    pending_report: Option<String>,
}

impl Default for FileportRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl FileportRegistry {
    pub fn new() -> Self {
        Self {
            // `new()`, not `default()`: port names start at 1,
            // never `MACH_PORT_NULL`.
            ports: MachPortRegistry::new(),
            endpoints: HashMap::new(),
            failures: FailureReporter::new(),
            pending_report: None,
        }
    }

    pub fn endpoint_count(&self) -> usize {
        self.endpoints.len()
    }

    pub fn is_fileport(&self, port: u32) -> bool {
        self.endpoints.contains_key(&port)
    }

    fn record_failure(&mut self, error: FileportError) {
        if let Some(report) = self.failures.report(error.to_string()) {
            self.pending_report = Some(report);
        }
    }

    /// Take the pending first-failure report, if any. Later
    /// failures are counted by `suppressed_failures` instead
    /// of producing new reports.
    pub fn take_failure_report(&mut self) -> Option<String> {
        self.pending_report.take()
    }

    pub fn suppressed_failures(&self) -> u64 {
        self.failures.suppressed()
    }

    /// `fileport_makeport(fd) -> port`: preserve the
    /// descriptor's file description behind a fresh Mach
    /// port. The descriptor itself stays open; closing it
    /// later does not affect the endpoint.
    pub fn makeport(&mut self, table: &GuestFdTable, fd: i32) -> Result<u32, FileportError> {
        let Some((target, append)) = table.target_clone(fd) else {
            let error = FileportError::BadFd(fd);
            self.record_failure(error);
            return Err(error);
        };
        let port = self.ports.allocate();
        self.endpoints.insert(
            port,
            FileportEndpoint {
                target,
                append,
                origin_fd: fd,
            },
        );
        Ok(port)
    }

    /// `fileport_makefd(port) -> fd`: mint a fresh descriptor
    /// for the preserved description, sharing its offset the
    /// way `dup` does. The port stays usable; each call mints
    /// another descriptor.
    pub fn makefd(&mut self, table: &mut GuestFdTable, port: u32) -> Result<i32, FileportError> {
        let endpoint = match port {
            MACH_PORT_NULL => {
                let error = FileportError::NullPort;
                self.record_failure(error);
                return Err(error);
            }
            MACH_PORT_DEAD => {
                let error = FileportError::DeadPort;
                self.record_failure(error);
                return Err(error);
            }
            _ => match self.endpoints.get(&port) {
                Some(endpoint) => endpoint.clone(),
                None => {
                    let error = FileportError::BadPort(port);
                    self.record_failure(error);
                    return Err(error);
                }
            },
        };
        Ok(table.install_target(endpoint.target, endpoint.append))
    }

    /// Drop a fileport: the endpoint is released and the port
    /// name deallocated. Descriptors already minted from it
    /// keep the description alive on their own.
    pub fn destroy(&mut self, port: u32) -> Result<(), FileportError> {
        if self.endpoints.remove(&port).is_none() {
            let error = FileportError::BadPort(port);
            self.record_failure(error);
            return Err(error);
        }
        let _ = self.ports.deallocate(port);
        Ok(())
    }

    /// Guest `close(fd)`: drops the descriptor number only.
    /// Endpoints made from it stay usable through `makefd`.
    pub fn guest_close(&mut self, table: &mut GuestFdTable, fd: i32) -> Result<(), DarwinError> {
        table.close(fd)
    }

    /// Guest `dup(fd)`: a second descriptor number for the
    /// same description; endpoints are untouched.
    pub fn guest_dup(&mut self, table: &mut GuestFdTable, fd: i32) -> Result<i32, DarwinError> {
        table.dup(fd)
    }

    /// Guest `dup2(from, to)`: `to` is closed and reused as an
    /// alias of `from`. An endpoint whose origin was `to`
    /// survives the reuse of its number.
    pub fn guest_dup2(
        &mut self,
        table: &mut GuestFdTable,
        from: i32,
        to: i32,
    ) -> Result<i32, DarwinError> {
        table.dup2(from, to).map(|(fd, _closed)| fd)
    }

    /// Apply `posix_spawn` file actions to a child descriptor
    /// table (see `GuestFdTable::fork`). Actions run in order;
    /// a failing action stops the sequence with its error and
    /// earlier actions stay applied, as in the real spawn.
    /// Inherited endpoints are never touched: after a spawn
    /// that closes or duplicates over the origin number, the
    /// child can still `makefd` the endpoint it was handed.
    pub fn apply_spawn_file_actions(
        &mut self,
        child: &mut GuestFdTable,
        actions: &[SpawnFileAction],
    ) -> Result<(), DarwinError> {
        for action in actions {
            match *action {
                SpawnFileAction::Close(fd) => child.close(fd)?,
                SpawnFileAction::Dup2 { from, to } => {
                    child.dup2(from, to)?;
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::files::{O_RDONLY, O_RDWR};

    fn table_with_file() -> (GuestFdTable, i32) {
        let mut table = GuestFdTable::new();
        table.add_file("/docs/a.txt", b"alpha beta");
        let fd = table.open("/docs/a.txt", O_RDWR).unwrap();
        (table, fd)
    }

    #[test]
    fn makeport_makefd_round_trip_shares_description() {
        let (mut table, fd) = table_with_file();
        let mut registry = FileportRegistry::new();
        let port = registry.makeport(&table, fd).unwrap();
        assert!(registry.is_fileport(port));
        // Advance the shared offset, then mint a descriptor:
        // it continues where the original left off.
        assert_eq!(table.read(fd, 6).unwrap(), b"alpha ");
        let minted = registry.makefd(&mut table, port).unwrap();
        assert_ne!(minted, fd);
        assert_eq!(table.read(minted, 4).unwrap(), b"beta");
        // The port stays usable for another mint.
        let again = registry.makefd(&mut table, port).unwrap();
        assert_ne!(again, minted);
        assert_eq!(registry.endpoint_count(), 1);
    }

    #[test]
    fn bad_inputs_are_typed_and_reported_once() {
        let (mut table, _fd) = table_with_file();
        let mut registry = FileportRegistry::new();
        assert_eq!(registry.makeport(&table, 99), Err(FileportError::BadFd(99)));
        assert_eq!(FileportError::BadFd(99).errno(), 9);
        assert_eq!(
            registry.makefd(&mut table, 4242),
            Err(FileportError::BadPort(4242))
        );
        assert_eq!(
            registry.makefd(&mut table, MACH_PORT_NULL),
            Err(FileportError::NullPort)
        );
        assert_eq!(
            registry.makefd(&mut table, MACH_PORT_DEAD),
            Err(FileportError::DeadPort)
        );
        assert_eq!(FileportError::BadPort(1).errno(), 22);
        // One report for the process, the rest suppressed.
        let report = registry.take_failure_report().unwrap();
        assert!(report.contains("fd 99"), "{report}");
        assert!(registry.take_failure_report().is_none());
        assert_eq!(registry.suppressed_failures(), 3);
        // Typed errors convert to the guest error surface.
        assert!(matches!(
            DarwinError::from(FileportError::BadFd(7)),
            DarwinError::SystemCall {
                call: "fileport_makeport",
                errno: 9
            }
        ));
    }

    #[test]
    fn close_of_original_keeps_endpoint_usable() {
        let (mut table, fd) = table_with_file();
        let mut registry = FileportRegistry::new();
        let port = registry.makeport(&table, fd).unwrap();
        registry.guest_close(&mut table, fd).unwrap();
        assert!(!table.is_open(fd));
        let minted = registry.makefd(&mut table, port).unwrap();
        assert_eq!(table.read(minted, 5).unwrap(), b"alpha");
    }

    #[test]
    fn dup_and_spawn_actions_preserve_endpoints() {
        // A queue endpoint: the pipe read end is the inherited
        // endpoint a spawn must not kill.
        let mut table = GuestFdTable::new();
        let (read_end, write_end) = table.pipe();
        table.write(write_end, b"queued").unwrap();
        let mut registry = FileportRegistry::new();
        let port = registry.makeport(&table, read_end).unwrap();

        // dup, then dup2 over the origin number: endpoint lives.
        let duped = registry.guest_dup(&mut table, read_end).unwrap();
        registry
            .guest_dup2(&mut table, write_end, read_end)
            .unwrap();
        assert!(table.is_open(duped));

        // Spawn: child closes the origin number and duplicates
        // the write end over another slot, then still mints a
        // working read descriptor from the inherited port.
        let mut child = table.fork();
        registry
            .apply_spawn_file_actions(
                &mut child,
                &[
                    SpawnFileAction::Close(read_end),
                    SpawnFileAction::Dup2 {
                        from: write_end,
                        to: duped,
                    },
                ],
            )
            .unwrap();
        let child_read = registry.makefd(&mut child, port).unwrap();
        assert_eq!(child.read(child_read, 6).unwrap(), b"queued");
        // Parent table was not touched by the child's actions.
        assert!(table.is_open(read_end));
    }

    #[test]
    fn destroy_releases_endpoint_but_not_minted_fds() {
        let (mut table, fd) = table_with_file();
        let mut registry = FileportRegistry::new();
        let port = registry.makeport(&table, fd).unwrap();
        let minted = registry.makefd(&mut table, port).unwrap();
        registry.destroy(port).unwrap();
        assert_eq!(
            registry.makefd(&mut table, port),
            Err(FileportError::BadPort(port))
        );
        assert_eq!(registry.destroy(port), Err(FileportError::BadPort(port)));
        assert_eq!(table.read(minted, 5).unwrap(), b"alpha");
        let _ = O_RDONLY;
    }

    #[test]
    fn low_soft_limit_raise_attempt_and_reporting_once() {
        // Low soft, higher hard: raise lands on the hard limit.
        let mut raised_to = None;
        let state = NofileState::with_limits_and_raise(64, 1024, |target| {
            raised_to = Some(target);
            Ok(())
        });
        assert_eq!(raised_to, Some(1024));
        assert_eq!(state.get(), (1024, 1024));
        assert_eq!(
            state.raise_outcome(),
            Some(&RaiseOutcome::Raised { from: 64, to: 1024 })
        );

        // Low hard limit caps the raise; nothing to do at hard.
        assert_eq!(plan_raise_target(64, 128), Some(128));
        assert_eq!(plan_raise_target(128, 128), None);
        // Infinite hard raises only to the ceiling.
        assert_eq!(plan_raise_target(256, RLIM_INFINITY), Some(MAX_RAISED_SOFT));

        // A refused raise keeps the low pair and reports once.
        let mut state = NofileState::with_limits_and_raise(64, 1024, |_| Err(1));
        assert_eq!(state.get(), (64, 1024));
        let report = state.take_failure_report().unwrap();
        assert!(report.contains("64 -> 1024"), "{report}");
        assert!(state.take_failure_report().is_none());
        assert!(state.report_failure_once("again".into()).is_none());
        assert_eq!(state.suppressed_failures(), 1);
    }

    #[test]
    fn setrlimit_rules_preserved_on_grounded_pair() {
        let mut state = NofileState::with_limits(512, 4096);
        state.set(256, 4096).unwrap();
        assert_eq!(state.get(), (256, 4096));
        // Soft above hard refused; hard raise refused; the
        // pair is unchanged after either refusal.
        assert!(state.set(8192, 4096).is_err());
        assert!(state.set(256, 8192).is_err());
        assert_eq!(state.get(), (256, 4096));
        // Lowering hard then binds later sets.
        state.set(256, 1024).unwrap();
        assert!(state.set(512, 2048).is_err());
    }

    #[test]
    fn grounded_state_matches_host_limits() {
        let Some(host) = host_nofile_limits() else {
            // No host pair to ground in; fallback is the pair.
            assert_eq!(NofileState::grounded().get(), FALLBACK_NOFILE);
            return;
        };
        let state = NofileState::grounded();
        // After the startup raise the guest pair is the host
        // pair in force, hard limit included — not 256/1024
        // unless the host really says so.
        let now = host_nofile_limits().unwrap();
        assert_eq!(state.get(), (now.soft, now.hard));
        assert_eq!(state.get().1, host.hard);
        assert!(state.raise_outcome().is_some());
        // Startup raise is once-per-process and stable.
        assert_eq!(
            raise_host_nofile_at_startup(),
            raise_host_nofile_at_startup()
        );
    }
}
