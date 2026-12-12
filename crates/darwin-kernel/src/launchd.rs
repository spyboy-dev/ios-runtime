//! launchd service registry, in-process only.
//!
//! Real launchd owns the service directory for the whole system
//! and starts services on demand. There is no launchd here, so
//! this is a registry of service records: register a service,
//! look it up by name, remove it. Nothing is started; the record
//! is what a guest would hand to launchd, and the lookup is what
//! a guest would ask launchd for.

use crate::DarwinError;
use std::collections::HashMap;

/// One launchd service record, as it would appear in a launchd
/// plist: the label, the program arguments, and the two flags
/// guests most often set.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaunchdService {
    pub name: String,
    pub label: String,
    pub program_arguments: Vec<String>,
    pub on_demand: bool,
    pub keep_alive: bool,
}

impl LaunchdService {
    pub fn new(name: impl Into<String>, program: impl Into<String>) -> Self {
        let name = name.into();
        Self {
            label: name.clone(),
            name,
            program_arguments: vec![program.into()],
            on_demand: false,
            keep_alive: false,
        }
    }
}

/// One job-state report delivered to a job monitor, through
/// the send-once right the monitor armed for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobReport {
    pub job: String,
    /// Opaque job-state code (1 = running, as launchd's own
    /// job replies carry).
    pub state: u32,
    /// The send-once right the report was delivered through;
    /// spent by the delivery.
    pub via_send_once: u32,
}

/// A job monitor subscription: one-shot. Each report spends
/// the armed send-once right; the monitor must re-arm with a
/// fresh right (launchd routine 1002) before the next report
/// can reach it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct JobMonitor {
    monitor_port: u32,
    armed_send_once: Option<u32>,
}

#[derive(Debug, Default)]
pub struct LaunchdRegistry {
    services: HashMap<String, LaunchdService>,
    /// Successful lookups, in order; a guest asks launchd for a
    /// service by name and gets its record back.
    pub lookup_log: Vec<String>,
    /// Job monitors by job (service) name.
    monitors: HashMap<String, JobMonitor>,
    /// Job-state reports delivered, in order.
    pub job_reports: Vec<JobReport>,
}

impl LaunchdRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, service: LaunchdService) -> Result<(), DarwinError> {
        if self.services.contains_key(&service.name) {
            return Err(DarwinError::ServiceAlreadyRegistered(service.name));
        }
        self.services.insert(service.name.clone(), service);
        Ok(())
    }

    pub fn lookup(&mut self, name: &str) -> Result<&LaunchdService, DarwinError> {
        let service = self
            .services
            .get(name)
            .ok_or_else(|| DarwinError::UnknownService(name.to_string()))?;
        self.lookup_log.push(name.to_string());
        Ok(service)
    }

    pub fn remove(&mut self, name: &str) -> Result<LaunchdService, DarwinError> {
        self.services
            .remove(name)
            .ok_or_else(|| DarwinError::UnknownService(name.to_string()))
    }

    pub fn service_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.services.keys().map(|s| s.as_str()).collect();
        names.sort_unstable();
        names
    }

    pub fn service_count(&self) -> usize {
        self.services.len()
    }

    /// Subscribe a monitor to a job (launchd routine 1001
    /// shape): the monitor hands over its port and a send-once
    /// right for the first job-state report. The job must be a
    /// registered service; one monitor per job.
    pub fn subscribe_job_monitor(
        &mut self,
        job: &str,
        monitor_port: u32,
        send_once: u32,
    ) -> Result<(), DarwinError> {
        if !self.services.contains_key(job) {
            return Err(DarwinError::UnknownService(job.to_string()));
        }
        if self.monitors.contains_key(job) {
            return Err(DarwinError::InvalidArgument {
                call: "launchd job monitor already subscribed",
                value: monitor_port as u64,
            });
        }
        self.monitors.insert(
            job.to_string(),
            JobMonitor {
                monitor_port,
                armed_send_once: Some(send_once),
            },
        );
        Ok(())
    }

    /// Re-arm a job monitor (launchd routine 1002): after each
    /// report, the monitor asks to be told once more, handing
    /// over a fresh send-once right. launchd answers by
    /// nothing except keeping the right for the next report —
    /// an unanswered re-arm breaks the monitor's connection
    /// from the first job that ends. Re-arming a job with no
    /// subscription is refused.
    pub fn rearm_job_monitor(
        &mut self,
        job: &str,
        monitor_port: u32,
        send_once: u32,
    ) -> Result<(), DarwinError> {
        let monitor = self
            .monitors
            .get_mut(job)
            .ok_or(DarwinError::InvalidArgument {
                call: "launchd job monitor rearm without subscription",
                value: monitor_port as u64,
            })?;
        monitor.monitor_port = monitor_port;
        monitor.armed_send_once = Some(send_once);
        Ok(())
    }

    /// Report a job-state change to its monitor. Delivers only
    /// when a send-once right is armed, and spends it: a second
    /// state change before re-arm reaches nobody. Returns
    /// whether a report was delivered. Jobs with no monitor
    /// are a quiet no-op, as launchd has nobody to tell.
    pub fn report_job_state(&mut self, job: &str, state: u32) -> bool {
        let Some(monitor) = self.monitors.get_mut(job) else {
            return false;
        };
        let Some(via) = monitor.armed_send_once.take() else {
            return false;
        };
        self.job_reports.push(JobReport {
            job: job.to_string(),
            state,
            via_send_once: via,
        });
        true
    }

    /// Whether a job's monitor currently holds an armed
    /// send-once right.
    pub fn job_monitor_armed(&self, job: &str) -> bool {
        self.monitors
            .get(job)
            .is_some_and(|m| m.armed_send_once.is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launchd_register_lookup_remove_round_trip() {
        let mut registry = LaunchdRegistry::new();
        let mut service = LaunchdService::new("com.spyboy.helper", "/usr/libexec/helper");
        service.on_demand = true;
        service.keep_alive = true;
        registry.register(service).unwrap();
        assert_eq!(registry.service_count(), 1);
        let found = registry.lookup("com.spyboy.helper").unwrap();
        assert_eq!(found.label, "com.spyboy.helper");
        assert_eq!(found.program_arguments, vec!["/usr/libexec/helper"]);
        assert!(found.on_demand);
        assert!(found.keep_alive);
        assert_eq!(registry.lookup_log, vec!["com.spyboy.helper"]);
        let removed = registry.remove("com.spyboy.helper").unwrap();
        assert_eq!(removed.name, "com.spyboy.helper");
        assert_eq!(registry.service_count(), 0);
    }

    #[test]
    fn launchd_unknown_service_and_double_register() {
        let mut registry = LaunchdRegistry::new();
        assert!(matches!(
            registry.lookup("com.spyboy.missing"),
            Err(DarwinError::UnknownService(_))
        ));
        assert!(matches!(
            registry.remove("com.spyboy.missing"),
            Err(DarwinError::UnknownService(_))
        ));
        registry
            .register(LaunchdService::new("com.spyboy.once", "/bin/once"))
            .unwrap();
        assert!(matches!(
            registry.register(LaunchdService::new("com.spyboy.once", "/bin/once")),
            Err(DarwinError::ServiceAlreadyRegistered(_))
        ));
    }

    #[test]
    fn probe_job_monitor_rearm_cycle() {
        // Probe gate (verify/mach-portset-rotation): monitor
        // subscriptions are one-shot. A report spends the
        // armed send-once right; the next state change reaches
        // nobody until the monitor re-arms (routine 1002), and
        // the re-armed right carries the next report.
        let mut registry = LaunchdRegistry::new();
        registry
            .register(LaunchdService::new("com.spyboy.job", "/bin/job"))
            .unwrap();
        // Unknown job and unsubscribed re-arm are refused.
        assert!(matches!(
            registry.subscribe_job_monitor("com.spyboy.missing", 10, 11),
            Err(DarwinError::UnknownService(_))
        ));
        assert!(matches!(
            registry.rearm_job_monitor("com.spyboy.job", 10, 11),
            Err(DarwinError::InvalidArgument { .. })
        ));
        registry
            .subscribe_job_monitor("com.spyboy.job", 10, 11)
            .unwrap();
        assert!(registry.job_monitor_armed("com.spyboy.job"));
        // Double subscribe is refused.
        assert!(registry
            .subscribe_job_monitor("com.spyboy.job", 10, 12)
            .is_err());
        // First report delivered through right 11, spent.
        assert!(registry.report_job_state("com.spyboy.job", 1));
        assert_eq!(registry.job_reports.len(), 1);
        assert_eq!(registry.job_reports[0].via_send_once, 11);
        assert!(!registry.job_monitor_armed("com.spyboy.job"));
        // Second state change without re-arm reaches nobody.
        assert!(!registry.report_job_state("com.spyboy.job", 0));
        assert_eq!(registry.job_reports.len(), 1);
        // Re-arm with a fresh right; next report uses it.
        registry.rearm_job_monitor("com.spyboy.job", 10, 13).unwrap();
        assert!(registry.job_monitor_armed("com.spyboy.job"));
        assert!(registry.report_job_state("com.spyboy.job", 0));
        assert_eq!(registry.job_reports.len(), 2);
        assert_eq!(registry.job_reports[1].via_send_once, 13);
        assert_eq!(registry.job_reports[1].state, 0);
        // A job with no monitor reports quietly.
        assert!(!registry.report_job_state("com.spyboy.other", 1));
    }

    #[test]
    fn launchd_service_names_are_sorted() {
        let mut registry = LaunchdRegistry::new();
        registry
            .register(LaunchdService::new("com.spyboy.zed", "/bin/zed"))
            .unwrap();
        registry
            .register(LaunchdService::new("com.spyboy.alpha", "/bin/alpha"))
            .unwrap();
        assert_eq!(
            registry.service_names(),
            vec!["com.spyboy.alpha", "com.spyboy.zed"]
        );
    }
}

// ---------------------------------------------------------------------
// Restart-on-queued-work core (round 61 adoption).
//
// Semantics, from the oracle note in docs/reference/ipswrun.md
// (KishanBagaria/ipswrun, MIT; behavior only, this is our own code):
// when a Mach service provider or socket job exits with work queued,
// eligible receive rights return to launchd before the provider is
// reaped, the queued work is preserved, and the job restarts once to
// drain it. A ResetAtClose service is the exception: its port is
// replaced at exit, queued messages on the old port are discarded,
// and they do not trigger a restart. Socket and Mach triggers for
// the same job share one restart deadline: a second trigger inside
// the window neither extends the deadline nor double-restarts.
//
// This is the state core only. It spawns nothing and owns no guest
// process: the caller reports provider exit and reap, drives time
// with `tick`, and drains queues as the restarted provider. Wiring
// guest bootstrap/MIG dispatch and real socket readiness into it is
// parent follow-up.

use std::collections::VecDeque;
use std::fmt;

/// Identity of one running provider instance of a job.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProviderId(pub u64);

/// Identity of a Mach service port. ResetAtClose replaces it at
/// provider exit, so senders holding the old identity are talking
/// to a port whose queue no longer carries over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PortIdentity(pub u64);

/// One queued Mach message or socket request. The payload is
/// opaque to launchd; order is the only thing preserved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueuedWork {
    pub id: u64,
    pub payload: Vec<u8>,
}

impl QueuedWork {
    pub fn new(id: u64, payload: impl Into<Vec<u8>>) -> Self {
        Self {
            id,
            payload: payload.into(),
        }
    }
}

/// Who currently holds a service's receive right.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceiveRightHolder {
    Launchd,
    Provider(ProviderId),
}

/// Lifecycle phase of a job's provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JobPhase {
    Running,
    /// Provider exited; receive rights are already back with
    /// launchd, but the provider has not been reaped yet. A
    /// scheduled restart does not fire in this phase.
    ExitedAwaitingReap,
    /// Provider reaped; job is down until queued work restarts it.
    Down,
}

/// Typed refusals from the restart core.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LaunchdRestartError {
    UnknownJob(String),
    UnknownService(String),
    UnknownSocket(String),
    JobAlreadyRegistered(String),
    ServiceAlreadyRegistered(String),
    SocketAlreadyRegistered(String),
    /// Exit, reap, or drain named a job with no running provider
    /// in the phase that operation needs.
    ProviderNotRunning {
        job: String,
        phase: JobPhase,
    },
    /// Drain was attempted by a provider instance that is not the
    /// job's current one (for example the exited instance).
    ProviderMismatch {
        job: String,
        current: ProviderId,
        attempted: ProviderId,
    },
}

impl fmt::Display for LaunchdRestartError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownJob(j) => write!(f, "unknown launchd job {j}"),
            Self::UnknownService(s) => write!(f, "unknown Mach service {s}"),
            Self::UnknownSocket(s) => write!(f, "unknown launchd socket {s}"),
            Self::JobAlreadyRegistered(j) => {
                write!(f, "launchd job {j} is already registered")
            }
            Self::ServiceAlreadyRegistered(s) => {
                write!(f, "Mach service {s} is already registered")
            }
            Self::SocketAlreadyRegistered(s) => {
                write!(f, "launchd socket {s} is already registered")
            }
            Self::ProviderNotRunning { job, phase } => {
                write!(f, "provider for job {job} is not running ({phase:?})")
            }
            Self::ProviderMismatch {
                job,
                current,
                attempted,
            } => write!(
                f,
                "job {job} is provided by {:?}, not {:?}",
                current, attempted
            ),
        }
    }
}

impl std::error::Error for LaunchdRestartError {}

/// What queueing one item did to the job's restart state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QueueOutcome {
    /// Provider is running; it drains the queue itself.
    QueuedForRunningProvider,
    /// Job was down with no restart pending; this item scheduled
    /// the one restart at the returned deadline.
    RestartScheduled { deadline_ms: u64 },
    /// A restart was already pending inside the shared window;
    /// the deadline is unchanged and no second restart exists.
    RestartAlreadyScheduled { deadline_ms: u64 },
}

/// One ResetAtClose port replacement at provider exit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResetPort {
    pub service: String,
    pub old_port: PortIdentity,
    pub new_port: PortIdentity,
    pub discarded: usize,
}

/// Result of reporting a provider exit. Receive rights are back
/// with launchd when this returns, before any reap.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExitOutcome {
    pub job: String,
    pub exited_provider: ProviderId,
    /// Services whose receive right returned to launchd.
    pub receive_rights_returned: Vec<String>,
    pub reset_ports: Vec<ResetPort>,
    /// Queued work preserved across the exit, by trigger kind.
    pub preserved_mach: usize,
    pub preserved_socket: usize,
    /// The job's single restart deadline, if queued work (or an
    /// earlier trigger in the same window) scheduled one.
    pub restart_deadline_ms: Option<u64>,
}

/// One restart fired by `tick`: a fresh provider instance now
/// holds the job's receive rights and can drain the queues.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestartEvent {
    pub job: String,
    pub previous_provider: Option<ProviderId>,
    pub provider: ProviderId,
    /// 1 for the first provider, +1 per restart.
    pub instance: u64,
    pub deadline_ms: u64,
    pub restarted_at_ms: u64,
    pub queued_mach: usize,
    pub queued_socket: usize,
}

#[derive(Debug)]
struct MachServiceState {
    job: String,
    port: PortIdentity,
    reset_at_close: bool,
    queue: VecDeque<QueuedWork>,
}

#[derive(Debug)]
struct SocketState {
    job: String,
    queue: VecDeque<QueuedWork>,
}

#[derive(Debug)]
struct JobState {
    provider: Option<ProviderId>,
    last_provider: Option<ProviderId>,
    instance: u64,
    phase: JobPhase,
    /// The one deadline shared by Mach and socket triggers.
    restart_deadline_ms: Option<u64>,
    restart_count: u64,
}

/// launchd restart-on-queued-work state for every registered job.
#[derive(Debug)]
pub struct LaunchdRestartCore {
    jobs: HashMap<String, JobState>,
    services: HashMap<String, MachServiceState>,
    sockets: HashMap<String, SocketState>,
    next_port: u64,
    next_provider: u64,
    restart_delay_ms: u64,
}

/// Default delay from a restart trigger to its deadline, on the
/// caller-supplied clock. The window is what Mach and socket
/// triggers share; it is not a respawn throttle policy.
pub const DEFAULT_RESTART_DELAY_MS: u64 = 100;

impl Default for LaunchdRestartCore {
    fn default() -> Self {
        Self::new()
    }
}

impl LaunchdRestartCore {
    pub fn new() -> Self {
        Self::with_restart_delay_ms(DEFAULT_RESTART_DELAY_MS)
    }

    pub fn with_restart_delay_ms(restart_delay_ms: u64) -> Self {
        Self {
            jobs: HashMap::new(),
            services: HashMap::new(),
            sockets: HashMap::new(),
            next_port: 1,
            next_provider: 1,
            restart_delay_ms,
        }
    }

    fn fresh_port(&mut self) -> PortIdentity {
        let port = PortIdentity(self.next_port);
        self.next_port += 1;
        port
    }

    fn note_provider(&mut self, provider: ProviderId) {
        self.next_provider = self.next_provider.max(provider.0.saturating_add(1));
    }

    /// Register a job with its first running provider instance.
    pub fn register_job(
        &mut self,
        label: impl Into<String>,
        provider: ProviderId,
    ) -> Result<(), LaunchdRestartError> {
        let label = label.into();
        if self.jobs.contains_key(&label) {
            return Err(LaunchdRestartError::JobAlreadyRegistered(label));
        }
        self.note_provider(provider);
        self.jobs.insert(
            label,
            JobState {
                provider: Some(provider),
                last_provider: Some(provider),
                instance: 1,
                phase: JobPhase::Running,
                restart_deadline_ms: None,
                restart_count: 0,
            },
        );
        Ok(())
    }

    fn ensure_job(&mut self, label: &str, provider: ProviderId) -> Result<(), LaunchdRestartError> {
        match self.jobs.get(label) {
            None => self.register_job(label.to_string(), provider),
            Some(job) => match job.provider {
                Some(current) if current == provider => Ok(()),
                Some(current) => Err(LaunchdRestartError::ProviderMismatch {
                    job: label.to_string(),
                    current,
                    attempted: provider,
                }),
                None => Err(LaunchdRestartError::ProviderNotRunning {
                    job: label.to_string(),
                    phase: job.phase,
                }),
            },
        }
    }

    /// Attach a Mach service to a registered job. Returns the
    /// service port's initial identity.
    pub fn add_mach_service(
        &mut self,
        job_label: &str,
        service: impl Into<String>,
        reset_at_close: bool,
    ) -> Result<PortIdentity, LaunchdRestartError> {
        if !self.jobs.contains_key(job_label) {
            return Err(LaunchdRestartError::UnknownJob(job_label.to_string()));
        }
        let service = service.into();
        if self.services.contains_key(&service) {
            return Err(LaunchdRestartError::ServiceAlreadyRegistered(service));
        }
        let port = self.fresh_port();
        self.services.insert(
            service,
            MachServiceState {
                job: job_label.to_string(),
                port,
                reset_at_close,
                queue: VecDeque::new(),
            },
        );
        Ok(port)
    }

    /// Register a Mach service and its provider in one step,
    /// creating the job if this is its first service or socket.
    pub fn register_mach_service(
        &mut self,
        job_label: &str,
        service: impl Into<String>,
        reset_at_close: bool,
        provider: ProviderId,
    ) -> Result<PortIdentity, LaunchdRestartError> {
        self.ensure_job(job_label, provider)?;
        self.add_mach_service(job_label, service, reset_at_close)
    }

    /// Attach a launchd socket to a registered job.
    pub fn add_socket(
        &mut self,
        job_label: &str,
        socket: impl Into<String>,
    ) -> Result<(), LaunchdRestartError> {
        if !self.jobs.contains_key(job_label) {
            return Err(LaunchdRestartError::UnknownJob(job_label.to_string()));
        }
        let socket = socket.into();
        if self.sockets.contains_key(&socket) {
            return Err(LaunchdRestartError::SocketAlreadyRegistered(socket));
        }
        self.sockets.insert(
            socket,
            SocketState {
                job: job_label.to_string(),
                queue: VecDeque::new(),
            },
        );
        Ok(())
    }

    /// Register a socket job and its provider in one step,
    /// creating the job if this is its first service or socket.
    pub fn register_socket_job(
        &mut self,
        job_label: &str,
        socket: impl Into<String>,
        provider: ProviderId,
    ) -> Result<(), LaunchdRestartError> {
        self.ensure_job(job_label, provider)?;
        self.add_socket(job_label, socket)
    }

    /// Schedule the job's one restart if none is pending.
    /// Returns the deadline and whether this call set it.
    fn schedule_restart(&mut self, job_label: &str, now_ms: u64) -> (u64, bool) {
        let job = self.jobs.get_mut(job_label).expect("job checked by caller");
        match job.restart_deadline_ms {
            Some(deadline) => (deadline, false),
            None => {
                let deadline = now_ms.saturating_add(self.restart_delay_ms);
                job.restart_deadline_ms = Some(deadline);
                (deadline, true)
            }
        }
    }

    fn queue_outcome(&mut self, job_label: &str, now_ms: u64) -> QueueOutcome {
        let running = self
            .jobs
            .get(job_label)
            .map(|job| job.phase == JobPhase::Running)
            .unwrap_or(false);
        if running {
            return QueueOutcome::QueuedForRunningProvider;
        }
        let (deadline_ms, newly) = self.schedule_restart(job_label, now_ms);
        if newly {
            QueueOutcome::RestartScheduled { deadline_ms }
        } else {
            QueueOutcome::RestartAlreadyScheduled { deadline_ms }
        }
    }

    /// Queue a Mach message for a service. While the provider is
    /// down the message lands on the port launchd holds and
    /// triggers (or joins) the job's one restart.
    pub fn queue_mach_message(
        &mut self,
        service: &str,
        work: QueuedWork,
        now_ms: u64,
    ) -> Result<QueueOutcome, LaunchdRestartError> {
        let state = self
            .services
            .get_mut(service)
            .ok_or_else(|| LaunchdRestartError::UnknownService(service.to_string()))?;
        let job_label = state.job.clone();
        state.queue.push_back(work);
        Ok(self.queue_outcome(&job_label, now_ms))
    }

    /// Queue a socket request for a socket job; same restart
    /// trigger and shared deadline as a Mach message.
    pub fn queue_socket_request(
        &mut self,
        socket: &str,
        work: QueuedWork,
        now_ms: u64,
    ) -> Result<QueueOutcome, LaunchdRestartError> {
        let state = self
            .sockets
            .get_mut(socket)
            .ok_or_else(|| LaunchdRestartError::UnknownSocket(socket.to_string()))?;
        let job_label = state.job.clone();
        state.queue.push_back(work);
        Ok(self.queue_outcome(&job_label, now_ms))
    }

    /// Report that the job's provider exited. Eligible receive
    /// rights return to launchd here, before `reap_provider`;
    /// queued Mach messages and socket requests are preserved,
    /// ResetAtClose queues are discarded onto a fresh port, and
    /// preserved work schedules exactly one restart.
    pub fn provider_exit(
        &mut self,
        job_label: &str,
        now_ms: u64,
    ) -> Result<ExitOutcome, LaunchdRestartError> {
        let exited_provider = {
            let job = self
                .jobs
                .get(job_label)
                .ok_or_else(|| LaunchdRestartError::UnknownJob(job_label.to_string()))?;
            match job.provider {
                Some(provider) if job.phase == JobPhase::Running => provider,
                _ => {
                    return Err(LaunchdRestartError::ProviderNotRunning {
                        job: job_label.to_string(),
                        phase: job.phase,
                    })
                }
            }
        };

        let mut receive_rights_returned = Vec::new();
        let mut reset_ports = Vec::new();
        let mut preserved_mach = 0usize;
        let service_names: Vec<String> = self
            .services
            .iter()
            .filter(|(_, state)| state.job == job_label)
            .map(|(name, _)| name.clone())
            .collect();
        for name in service_names {
            receive_rights_returned.push(name.clone());
            let (reset, queued) = {
                let state = self.services.get(&name).expect("service listed above");
                (state.reset_at_close, state.queue.len())
            };
            if reset {
                let new_port = self.fresh_port();
                let state = self.services.get_mut(&name).expect("service listed above");
                let old_port = std::mem::replace(&mut state.port, new_port);
                let discarded = state.queue.len();
                state.queue.clear();
                reset_ports.push(ResetPort {
                    service: name,
                    old_port,
                    new_port,
                    discarded,
                });
            } else {
                preserved_mach += queued;
            }
        }
        receive_rights_returned.sort_unstable();
        reset_ports.sort_by(|a, b| a.service.cmp(&b.service));

        let preserved_socket: usize = self
            .sockets
            .values()
            .filter(|state| state.job == job_label)
            .map(|state| state.queue.len())
            .sum();

        {
            let job = self.jobs.get_mut(job_label).expect("job checked above");
            job.provider = None;
            job.phase = JobPhase::ExitedAwaitingReap;
        }

        let restart_deadline_ms = if preserved_mach + preserved_socket > 0 {
            Some(self.schedule_restart(job_label, now_ms).0)
        } else {
            self.jobs
                .get(job_label)
                .and_then(|job| job.restart_deadline_ms)
        };

        Ok(ExitOutcome {
            job: job_label.to_string(),
            exited_provider,
            receive_rights_returned,
            reset_ports,
            preserved_mach,
            preserved_socket,
            restart_deadline_ms,
        })
    }

    /// Report that the exited provider has been reaped. Only
    /// after this can a scheduled restart fire in `tick`.
    pub fn reap_provider(&mut self, job_label: &str) -> Result<(), LaunchdRestartError> {
        let job = self
            .jobs
            .get_mut(job_label)
            .ok_or_else(|| LaunchdRestartError::UnknownJob(job_label.to_string()))?;
        if job.phase != JobPhase::ExitedAwaitingReap {
            return Err(LaunchdRestartError::ProviderNotRunning {
                job: job_label.to_string(),
                phase: job.phase,
            });
        }
        job.phase = JobPhase::Down;
        Ok(())
    }

    /// Fire every restart whose shared deadline has arrived and
    /// whose provider has been reaped. Each job restarts at most
    /// once per deadline, however many triggers queued into it.
    pub fn tick(&mut self, now_ms: u64) -> Vec<RestartEvent> {
        let mut due: Vec<String> = self
            .jobs
            .iter()
            .filter(|(_, job)| {
                job.phase == JobPhase::Down
                    && job
                        .restart_deadline_ms
                        .map(|deadline| deadline <= now_ms)
                        .unwrap_or(false)
            })
            .map(|(label, _)| label.clone())
            .collect();
        due.sort_unstable();

        let mut events = Vec::new();
        for label in due {
            let provider = ProviderId(self.next_provider);
            self.next_provider += 1;
            let (previous_provider, instance, deadline_ms) = {
                let job = self.jobs.get_mut(&label).expect("job listed above");
                let deadline_ms = job.restart_deadline_ms.take().expect("due job");
                job.provider = Some(provider);
                let previous = job.last_provider.replace(provider);
                job.instance += 1;
                job.restart_count += 1;
                job.phase = JobPhase::Running;
                (previous, job.instance, deadline_ms)
            };
            events.push(RestartEvent {
                queued_mach: self.queued_mach_for_job(&label),
                queued_socket: self.queued_socket_for_job(&label),
                job: label,
                previous_provider,
                provider,
                instance,
                deadline_ms,
                restarted_at_ms: now_ms,
            });
        }
        events
    }

    fn queued_mach_for_job(&self, job_label: &str) -> usize {
        self.services
            .values()
            .filter(|state| state.job == job_label)
            .map(|state| state.queue.len())
            .sum()
    }

    fn queued_socket_for_job(&self, job_label: &str) -> usize {
        self.sockets
            .values()
            .filter(|state| state.job == job_label)
            .map(|state| state.queue.len())
            .sum()
    }

    fn check_drainer(
        &self,
        job_label: &str,
        provider: ProviderId,
    ) -> Result<(), LaunchdRestartError> {
        let job = self
            .jobs
            .get(job_label)
            .ok_or_else(|| LaunchdRestartError::UnknownJob(job_label.to_string()))?;
        match job.provider {
            Some(current) if current == provider => Ok(()),
            Some(current) => Err(LaunchdRestartError::ProviderMismatch {
                job: job_label.to_string(),
                current,
                attempted: provider,
            }),
            None => Err(LaunchdRestartError::ProviderNotRunning {
                job: job_label.to_string(),
                phase: job.phase,
            }),
        }
    }

    /// Drain a service's preserved queue, in arrival order, as
    /// the job's current provider instance.
    pub fn drain_mach(
        &mut self,
        service: &str,
        provider: ProviderId,
    ) -> Result<Vec<QueuedWork>, LaunchdRestartError> {
        let job_label = self
            .services
            .get(service)
            .map(|state| state.job.clone())
            .ok_or_else(|| LaunchdRestartError::UnknownService(service.to_string()))?;
        self.check_drainer(&job_label, provider)?;
        let state = self
            .services
            .get_mut(service)
            .expect("service checked above");
        Ok(state.queue.drain(..).collect())
    }

    /// Drain a socket's preserved requests, in arrival order, as
    /// the job's current provider instance.
    pub fn drain_socket(
        &mut self,
        socket: &str,
        provider: ProviderId,
    ) -> Result<Vec<QueuedWork>, LaunchdRestartError> {
        let job_label = self
            .sockets
            .get(socket)
            .map(|state| state.job.clone())
            .ok_or_else(|| LaunchdRestartError::UnknownSocket(socket.to_string()))?;
        self.check_drainer(&job_label, provider)?;
        let state = self.sockets.get_mut(socket).expect("socket checked above");
        Ok(state.queue.drain(..).collect())
    }

    pub fn port_identity(&self, service: &str) -> Result<PortIdentity, LaunchdRestartError> {
        self.services
            .get(service)
            .map(|state| state.port)
            .ok_or_else(|| LaunchdRestartError::UnknownService(service.to_string()))
    }

    pub fn receive_right_holder(
        &self,
        service: &str,
    ) -> Result<ReceiveRightHolder, LaunchdRestartError> {
        let state = self
            .services
            .get(service)
            .ok_or_else(|| LaunchdRestartError::UnknownService(service.to_string()))?;
        let job = self.jobs.get(&state.job).expect("service job registered");
        Ok(match job.provider {
            Some(provider) if job.phase == JobPhase::Running => {
                ReceiveRightHolder::Provider(provider)
            }
            _ => ReceiveRightHolder::Launchd,
        })
    }

    pub fn queued_mach_len(&self, service: &str) -> Result<usize, LaunchdRestartError> {
        self.services
            .get(service)
            .map(|state| state.queue.len())
            .ok_or_else(|| LaunchdRestartError::UnknownService(service.to_string()))
    }

    pub fn queued_socket_len(&self, socket: &str) -> Result<usize, LaunchdRestartError> {
        self.sockets
            .get(socket)
            .map(|state| state.queue.len())
            .ok_or_else(|| LaunchdRestartError::UnknownSocket(socket.to_string()))
    }

    fn job(&self, job_label: &str) -> Result<&JobState, LaunchdRestartError> {
        self.jobs
            .get(job_label)
            .ok_or_else(|| LaunchdRestartError::UnknownJob(job_label.to_string()))
    }

    pub fn phase(&self, job_label: &str) -> Result<JobPhase, LaunchdRestartError> {
        Ok(self.job(job_label)?.phase)
    }

    pub fn current_provider(
        &self,
        job_label: &str,
    ) -> Result<Option<ProviderId>, LaunchdRestartError> {
        Ok(self.job(job_label)?.provider)
    }

    pub fn restart_deadline_ms(&self, job_label: &str) -> Result<Option<u64>, LaunchdRestartError> {
        Ok(self.job(job_label)?.restart_deadline_ms)
    }

    pub fn restart_count(&self, job_label: &str) -> Result<u64, LaunchdRestartError> {
        Ok(self.job(job_label)?.restart_count)
    }
}

#[cfg(test)]
mod restart_tests {
    use super::*;

    fn work(id: u64) -> QueuedWork {
        QueuedWork::new(id, vec![id as u8])
    }

    fn ids(items: &[QueuedWork]) -> Vec<u64> {
        items.iter().map(|item| item.id).collect()
    }

    #[test]
    fn exit_with_queued_mach_returns_right_before_reap_and_restarts_once() {
        let mut core = LaunchdRestartCore::with_restart_delay_ms(100);
        let provider = ProviderId(7);
        let port = core
            .register_mach_service("com.example.daemon", "com.example.svc", false, provider)
            .unwrap();
        assert_eq!(
            core.receive_right_holder("com.example.svc").unwrap(),
            ReceiveRightHolder::Provider(provider)
        );
        for id in [1, 2, 3] {
            assert_eq!(
                core.queue_mach_message("com.example.svc", work(id), 1_000)
                    .unwrap(),
                QueueOutcome::QueuedForRunningProvider
            );
        }

        // Exit: rights are launchd's immediately, before reap,
        // the queue and the port identity survive, one restart
        // is scheduled.
        let exit = core.provider_exit("com.example.daemon", 1_010).unwrap();
        assert_eq!(exit.exited_provider, provider);
        assert_eq!(exit.receive_rights_returned, vec!["com.example.svc"]);
        assert_eq!(exit.preserved_mach, 3);
        assert_eq!(exit.preserved_socket, 0);
        assert_eq!(exit.restart_deadline_ms, Some(1_110));
        assert!(exit.reset_ports.is_empty());
        assert_eq!(
            core.phase("com.example.daemon").unwrap(),
            JobPhase::ExitedAwaitingReap
        );
        assert_eq!(
            core.receive_right_holder("com.example.svc").unwrap(),
            ReceiveRightHolder::Launchd
        );
        assert_eq!(core.port_identity("com.example.svc").unwrap(), port);
        assert_eq!(core.queued_mach_len("com.example.svc").unwrap(), 3);

        // A message arriving while launchd holds the right queues
        // behind the preserved ones and joins the same restart.
        assert_eq!(
            core.queue_mach_message("com.example.svc", work(4), 1_050)
                .unwrap(),
            QueueOutcome::RestartAlreadyScheduled { deadline_ms: 1_110 }
        );

        // Deadline passes but the provider is unreaped: no restart.
        assert!(core.tick(1_200).is_empty());
        assert_eq!(core.restart_count("com.example.daemon").unwrap(), 0);

        core.reap_provider("com.example.daemon").unwrap();
        let events = core.tick(1_200);
        assert_eq!(events.len(), 1);
        let event = &events[0];
        assert_eq!(event.previous_provider, Some(provider));
        assert_ne!(event.provider, provider);
        assert_eq!(event.instance, 2);
        assert_eq!(event.deadline_ms, 1_110);
        assert_eq!(event.queued_mach, 4);
        assert_eq!(
            core.receive_right_holder("com.example.svc").unwrap(),
            ReceiveRightHolder::Provider(event.provider)
        );

        // Exactly one restart: later ticks fire nothing, the old
        // instance cannot drain, the new one drains in order.
        assert!(core.tick(9_999).is_empty());
        assert_eq!(core.restart_count("com.example.daemon").unwrap(), 1);
        assert!(matches!(
            core.drain_mach("com.example.svc", provider),
            Err(LaunchdRestartError::ProviderMismatch { .. })
        ));
        let drained = core.drain_mach("com.example.svc", event.provider).unwrap();
        assert_eq!(ids(&drained), vec![1, 2, 3, 4]);
        assert_eq!(core.queued_mach_len("com.example.svc").unwrap(), 0);
    }

    #[test]
    fn reset_at_close_discards_queue_replaces_port_and_does_not_restart() {
        let mut core = LaunchdRestartCore::with_restart_delay_ms(100);
        let provider = ProviderId(3);
        let old_port = core
            .register_mach_service("com.example.reset", "com.example.reset.svc", true, provider)
            .unwrap();
        core.queue_mach_message("com.example.reset.svc", work(1), 0)
            .unwrap();
        core.queue_mach_message("com.example.reset.svc", work(2), 0)
            .unwrap();

        let exit = core.provider_exit("com.example.reset", 10).unwrap();
        assert_eq!(exit.preserved_mach, 0);
        assert_eq!(exit.restart_deadline_ms, None);
        assert_eq!(exit.reset_ports.len(), 1);
        let reset = &exit.reset_ports[0];
        assert_eq!(reset.old_port, old_port);
        assert_ne!(reset.new_port, old_port);
        assert_eq!(reset.discarded, 2);
        assert_eq!(
            core.port_identity("com.example.reset.svc").unwrap(),
            reset.new_port
        );
        assert_eq!(core.queued_mach_len("com.example.reset.svc").unwrap(), 0);
        assert_eq!(
            core.receive_right_holder("com.example.reset.svc").unwrap(),
            ReceiveRightHolder::Launchd
        );

        core.reap_provider("com.example.reset").unwrap();
        assert!(core.tick(10_000).is_empty());
        assert_eq!(core.restart_count("com.example.reset").unwrap(), 0);

        // Fresh work on the replacement port is a new trigger and
        // only the fresh message is drained after that restart.
        assert_eq!(
            core.queue_mach_message("com.example.reset.svc", work(9), 20_000)
                .unwrap(),
            QueueOutcome::RestartScheduled {
                deadline_ms: 20_100
            }
        );
        let events = core.tick(20_100);
        assert_eq!(events.len(), 1);
        let drained = core
            .drain_mach("com.example.reset.svc", events[0].provider)
            .unwrap();
        assert_eq!(ids(&drained), vec![9]);
    }

    #[test]
    fn empty_queue_on_exit_triggers_no_restart() {
        let mut core = LaunchdRestartCore::with_restart_delay_ms(100);
        let provider = ProviderId(5);
        core.register_mach_service("com.example.idle", "com.example.idle.svc", false, provider)
            .unwrap();
        core.register_socket_job("com.example.idle", "com.example.idle.sock", provider)
            .unwrap();

        let exit = core.provider_exit("com.example.idle", 500).unwrap();
        assert_eq!(exit.preserved_mach, 0);
        assert_eq!(exit.preserved_socket, 0);
        assert_eq!(exit.restart_deadline_ms, None);
        core.reap_provider("com.example.idle").unwrap();
        assert!(core.tick(1_000_000).is_empty());
        assert_eq!(core.restart_count("com.example.idle").unwrap(), 0);
        assert_eq!(core.current_provider("com.example.idle").unwrap(), None);
        assert_eq!(
            core.receive_right_holder("com.example.idle.svc").unwrap(),
            ReceiveRightHolder::Launchd
        );
    }

    #[test]
    fn socket_exit_with_queued_requests_restarts_and_drains_in_order() {
        let mut core = LaunchdRestartCore::with_restart_delay_ms(50);
        let provider = ProviderId(11);
        core.register_socket_job("com.example.sockd", "Listeners", provider)
            .unwrap();
        core.queue_socket_request("Listeners", work(1), 0).unwrap();
        core.queue_socket_request("Listeners", work(2), 0).unwrap();

        let exit = core.provider_exit("com.example.sockd", 10).unwrap();
        assert_eq!(exit.preserved_socket, 2);
        assert_eq!(exit.restart_deadline_ms, Some(60));
        core.reap_provider("com.example.sockd").unwrap();
        assert!(core.tick(59).is_empty());
        let events = core.tick(60);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].queued_socket, 2);
        let drained = core.drain_socket("Listeners", events[0].provider).unwrap();
        assert_eq!(ids(&drained), vec![1, 2]);
    }

    #[test]
    fn mach_and_socket_triggers_share_one_deadline() {
        // Mach queues first at exit; a socket request inside the
        // window joins the same deadline, one restart drains both.
        let mut core = LaunchdRestartCore::with_restart_delay_ms(100);
        let provider = ProviderId(21);
        core.register_mach_service("com.example.both", "com.example.both.svc", false, provider)
            .unwrap();
        core.register_socket_job("com.example.both", "com.example.both.sock", provider)
            .unwrap();
        core.queue_mach_message("com.example.both.svc", work(1), 0)
            .unwrap();
        let exit = core.provider_exit("com.example.both", 0).unwrap();
        assert_eq!(exit.restart_deadline_ms, Some(100));
        assert_eq!(
            core.queue_socket_request("com.example.both.sock", work(2), 90)
                .unwrap(),
            QueueOutcome::RestartAlreadyScheduled { deadline_ms: 100 }
        );
        assert_eq!(
            core.restart_deadline_ms("com.example.both").unwrap(),
            Some(100)
        );
        core.reap_provider("com.example.both").unwrap();
        let events = core.tick(100);
        assert_eq!(events.len(), 1);
        assert_eq!(events[0].queued_mach, 1);
        assert_eq!(events[0].queued_socket, 1);
        assert!(core.tick(10_000).is_empty());
        assert_eq!(core.restart_count("com.example.both").unwrap(), 1);
        assert_eq!(
            ids(&core
                .drain_mach("com.example.both.svc", events[0].provider)
                .unwrap()),
            vec![1]
        );
        assert_eq!(
            ids(&core
                .drain_socket("com.example.both.sock", events[0].provider)
                .unwrap()),
            vec![2]
        );

        // Reverse order: socket work at exit, Mach work joins.
        let mut core = LaunchdRestartCore::with_restart_delay_ms(100);
        core.register_mach_service("com.example.both", "com.example.both.svc", false, provider)
            .unwrap();
        core.register_socket_job("com.example.both", "com.example.both.sock", provider)
            .unwrap();
        core.queue_socket_request("com.example.both.sock", work(1), 0)
            .unwrap();
        core.queue_mach_message("com.example.both.svc", work(2), 0)
            .unwrap();
        // Both kinds queued at exit still schedule one deadline.
        let exit = core.provider_exit("com.example.both", 0).unwrap();
        assert_eq!(exit.preserved_mach, 1);
        assert_eq!(exit.preserved_socket, 1);
        assert_eq!(exit.restart_deadline_ms, Some(100));
        core.reap_provider("com.example.both").unwrap();
        assert_eq!(core.tick(100).len(), 1);
        assert_eq!(core.restart_count("com.example.both").unwrap(), 1);
    }

    #[test]
    fn unknown_and_wrong_phase_operations_are_typed_refusals() {
        let mut core = LaunchdRestartCore::new();
        assert_eq!(
            core.queue_mach_message("com.example.missing", work(1), 0),
            Err(LaunchdRestartError::UnknownService(
                "com.example.missing".to_string()
            ))
        );
        assert_eq!(
            core.queue_socket_request("missing.sock", work(1), 0),
            Err(LaunchdRestartError::UnknownSocket(
                "missing.sock".to_string()
            ))
        );
        assert_eq!(
            core.provider_exit("com.example.missing", 0),
            Err(LaunchdRestartError::UnknownJob(
                "com.example.missing".to_string()
            ))
        );
        assert_eq!(
            core.reap_provider("com.example.missing"),
            Err(LaunchdRestartError::UnknownJob(
                "com.example.missing".to_string()
            ))
        );
        assert!(matches!(
            core.add_mach_service("com.example.missing", "svc", false),
            Err(LaunchdRestartError::UnknownJob(_))
        ));
        assert!(matches!(
            core.add_socket("com.example.missing", "sock"),
            Err(LaunchdRestartError::UnknownJob(_))
        ));

        let provider = ProviderId(31);
        core.register_mach_service("com.example.job", "com.example.job.svc", false, provider)
            .unwrap();
        assert!(matches!(
            core.register_job("com.example.job", ProviderId(32)),
            Err(LaunchdRestartError::JobAlreadyRegistered(_))
        ));
        assert!(matches!(
            core.register_mach_service(
                "com.example.other",
                "com.example.job.svc",
                false,
                ProviderId(32)
            ),
            Err(LaunchdRestartError::ServiceAlreadyRegistered(_))
        ));
        // Reap before exit, and a second exit, are refused.
        assert!(matches!(
            core.reap_provider("com.example.job"),
            Err(LaunchdRestartError::ProviderNotRunning {
                phase: JobPhase::Running,
                ..
            })
        ));
        core.provider_exit("com.example.job", 0).unwrap();
        assert!(matches!(
            core.provider_exit("com.example.job", 1),
            Err(LaunchdRestartError::ProviderNotRunning {
                phase: JobPhase::ExitedAwaitingReap,
                ..
            })
        ));
        assert!(matches!(
            core.drain_mach("com.example.job.svc", provider),
            Err(LaunchdRestartError::ProviderNotRunning { .. })
        ));
    }
}
