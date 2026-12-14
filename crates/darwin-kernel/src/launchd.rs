//! launchd service registry, in-process only.
//!
//! Real launchd owns the service directory for the whole system
//! and starts services on demand. There is no launchd here, so
//! this is a registry of service records: register a service,
//! look it up by name, remove it. Nothing is started; the record
//! is what a guest would hand to launchd, and the lookup is what
//! a guest would ask launchd for.
//!
//! Extension jobs carry named endpoints (their MachServices,
//! plus one entry per event stream the target asked for). A
//! job-attributes answer lists every endpoint with its flags,
//! but a send right to an endpoint goes only to the extension's
//! manager (the asker whose
//! `com.apple.private.xpc.launchd.job-manager` entitlement
//! names the job's managed-by manager): runningboardd builds
//! its launch answer from the endpoints that carry a port, so
//! a portless answer to the manager reads as "no endpoint"
//! even while the extension runs. Oracle:
//! `docs/reference/ipswrun.md`, round 25 update.
//! look it up by name, remove it. The record is what a guest
//! would hand to launchd, and the lookup is what a guest would
//! ask launchd for.
//!
//! On-demand services are advertised, not absent: an absent
//! Mach service makes real clients reconnect-spin, so
//! `register_advertised` publishes the record (visible in
//! `lookup`/`service_names`, `on_demand` set) with eager
//! startup off, and the starter runs on the first
//! `ensure_started` — the connect-side trigger, mirrored by
//! XPC connect in `xpc.rs`. Lookup and listing never start
//! anything. The two registries are independent; a service
//! that wants both a launchd record and an XPC handler
//! advertises in both.
//!
//! Mach jobs (`register_mach_job`) refine that trigger to the
//! real launchd shape: lookup only reserves the service name
//! and hands back the idle port, preserving its queue; the
//! provider starts on the first message queued to that port,
//! not at lookup. Sibling services of one job share one
//! starter and their triggers disarm together when one fires.
//! Hidden services keep their queues without being visible in
//! lookup or listings. Check-in never launches the job, and
//! legacy check-in hands the receive right out once per
//! incarnation. A job that can never start (no starter, no
//! program, or every service disabled/duplicate) is not
//! advertised at all: an advertised name nobody can answer
//! deadlocks synchronous clients.
//!
//! Bootstrap domains give each user (and the system) its
//! own service namespace and bootstrap port. A process
//! inherits its domain through spawn and exec; the domain
//! is selected before set-ID execution, so credential
//! changes never switch it, and only an explicit login
//! transition moves a process to another domain. The
//! routine-209 send right for a domain is stable across
//! asks and across snapshot/restore.

use crate::mach_ports::{MachPortRegistry, MachRight};
use crate::DarwinError;
use std::collections::{HashMap, VecDeque};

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

/// Entitlement whose value names the manager a process acts
/// as for launchd jobs (`com.apple.private.xpc.launchd.
/// job-manager`). An asker is an extension's manager when
/// this value equals the job's managed-by name.
pub const JOB_MANAGER_ENTITLEMENT: &str = "com.apple.private.xpc.launchd.job-manager";

/// The managed-by name extensions carry unless their job
/// says otherwise: runningboardd manages every extension.
pub const DEFAULT_MANAGED_BY: &str = "com.apple.runningboard";

/// Who is asking launchd for a job's attributes (routine
/// 712 carries the asker; routine 1009 does not).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct JobAsker {
    pub pid: i32,
    /// The asker's `com.apple.private.xpc.launchd.
    /// job-manager` entitlement value, when it holds one.
    pub job_manager: Option<String>,
}

impl JobAsker {
    pub fn new(pid: i32, job_manager: Option<impl Into<String>>) -> Self {
        Self {
            pid,
            job_manager: job_manager.map(Into::into),
        }
    }

    /// An asker acting as the named manager.
    pub fn manager(pid: i32, manager: impl Into<String>) -> Self {
        Self::new(pid, Some(manager.into()))
    }

    /// An asker with no job-manager entitlement.
    pub fn plain(pid: i32) -> Self {
        Self::new(pid, None::<String>)
    }
}

/// One MachServices entry of an extension job, as declared.
/// The defaults are the ones launchd reports for a plain
/// service: it needs activation, asking for it may launch
/// the provider, and it is active while its provider (the
/// extension job itself) is active.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionService {
    pub name: String,
    /// The service's provider is the target job and active.
    pub active: bool,
    pub needs_activation: bool,
    pub non_launching: bool,
}

impl ExtensionService {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            active: true,
            needs_activation: true,
            non_launching: false,
        }
    }

    /// The same service with its provider inactive: still
    /// listed as an endpoint, reported not active.
    pub fn inactive(mut self) -> Self {
        self.active = false;
        self
    }
}

/// An extension job as registered with launchd: its label,
/// pid and job handle, the manager that owns it, its
/// MachServices, and the event streams the target asked for
/// (each becomes its own endpoint entry).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtensionJob {
    pub label: String,
    pub pid: i32,
    pub handle: u64,
    pub managed_by: String,
    pub services: Vec<ExtensionService>,
    pub event_streams: Vec<String>,
}

impl ExtensionJob {
    pub fn new(label: impl Into<String>, pid: i32, handle: u64) -> Self {
        Self {
            label: label.into(),
            pid,
            handle,
            managed_by: DEFAULT_MANAGED_BY.to_string(),
            services: Vec::new(),
            event_streams: Vec::new(),
        }
    }

    pub fn managed_by(mut self, manager: impl Into<String>) -> Self {
        self.managed_by = manager.into();
        self
    }

    pub fn service(mut self, service: ExtensionService) -> Self {
        self.services.push(service);
        self
    }

    pub fn event_stream(mut self, name: impl Into<String>) -> Self {
        self.event_streams.push(name.into());
        self
    }
}

/// One endpoint in a job-attributes answer. `port` is a send
/// right to the endpoint, present only when the asker is
/// the job's manager (routine 712); a by-handle answer
/// (routine 1009) and a non-manager answer carry none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EndpointAttributes {
    pub name: String,
    pub active: bool,
    pub needs_activation: bool,
    pub non_launching: bool,
    pub event: bool,
    pub port: Option<u32>,
}

/// A job-attributes answer: the job's identity and its
/// endpoints, in declaration order (services first, then
/// event streams).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JobAttributes {
    pub label: String,
    pub pid: i32,
    pub handle: u64,
    pub managed_by: String,
    pub endpoints: Vec<EndpointAttributes>,
}

/// One endpoint as launchd holds it. The port is minted
/// lazily on the first manager ask and then reused, so the
/// endpoint keeps one stable port identity per service.
#[derive(Debug, Clone, PartialEq, Eq)]
struct EndpointRecord {
    name: String,
    active: bool,
    needs_activation: bool,
    non_launching: bool,
    event: bool,
    port: Option<u32>,
}

impl EndpointRecord {
    fn attributes(&self, port: Option<u32>) -> EndpointAttributes {
        EndpointAttributes {
            name: self.name.clone(),
            active: self.active,
            needs_activation: self.needs_activation,
            non_launching: self.non_launching,
            event: self.event,
            port,
        }
    }
}

/// An extension job as launchd holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
struct ExtensionJobRecord {
    label: String,
    pid: i32,
    handle: u64,
    managed_by: String,
    endpoints: Vec<EndpointRecord>,
}

impl ExtensionJobRecord {
    fn attributes(&self, ports: Vec<Option<u32>>) -> JobAttributes {
        JobAttributes {
            label: self.label.clone(),
            pid: self.pid,
            handle: self.handle,
            managed_by: self.managed_by.clone(),
            endpoints: self
                .endpoints
                .iter()
                .zip(ports)
                .map(|(endpoint, port)| endpoint.attributes(port))
                .collect(),
        }
    }

    fn portless_attributes(&self) -> JobAttributes {
        self.attributes(vec![None; self.endpoints.len()])
    }

    /// The public job shape this record was registered from.
    fn job(&self) -> ExtensionJob {
        ExtensionJob {
            label: self.label.clone(),
            pid: self.pid,
            handle: self.handle,
            managed_by: self.managed_by.clone(),
            services: self
                .endpoints
                .iter()
                .filter(|e| !e.event)
                .map(|e| ExtensionService {
                    name: e.name.clone(),
                    active: e.active,
                    needs_activation: e.needs_activation,
                    non_launching: e.non_launching,
                })
                .collect(),
            event_streams: self
                .endpoints
                .iter()
                .filter(|e| e.event)
                .map(|e| e.name.clone())
                .collect(),
        }
    }
}

/// Starter for an advertised on-demand service: called on the
/// first `ensure_started` (and again on the first after a
/// stop). Retained across starts, so it must be callable more
/// than once.
pub type LaunchdStarter = Box<dyn FnMut() -> Result<(), DarwinError> + Send>;

/// Advertisement state for one on-demand service.
struct Advertised {
    starter: LaunchdStarter,
    running: bool,
}

/// One Mach service declared by a job, as in a launchd plist's
/// `MachServices` dictionary. `hidden` services keep an idle
/// port and queue but are not visible in lookup or listings;
/// `disabled` services are excluded from advertisement.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachServiceSpec {
    pub name: String,
    pub hidden: bool,
    pub disabled: bool,
}

impl MachServiceSpec {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            hidden: false,
            disabled: false,
        }
    }

    pub fn hidden(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            hidden: true,
            disabled: false,
        }
    }

    pub fn disabled(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            hidden: false,
            disabled: true,
        }
    }
}

/// One launchd job providing Mach services. All services are
/// siblings: one starter, one incarnation, triggers that
/// disarm together. `run_at_load` and `prewarm` start the job
/// immediately at registration instead of on first message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachJobSpec {
    pub label: String,
    pub program: String,
    pub services: Vec<MachServiceSpec>,
    pub run_at_load: bool,
    pub prewarm: bool,
}

impl MachJobSpec {
    pub fn new(
        label: impl Into<String>,
        program: impl Into<String>,
        services: Vec<MachServiceSpec>,
    ) -> Self {
        Self {
            label: label.into(),
            program: program.into(),
            services,
            run_at_load: false,
            prewarm: false,
        }
    }
}

/// What a Mach lookup reserves: the service name and its idle
/// port. The port (and its queue) is preserved across lookups
/// and across stop/start; lookup itself starts nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachServiceReservation {
    pub name: String,
    pub job: String,
    /// Send right to the service's idle port.
    pub port: u32,
    pub running: bool,
    pub queued: usize,
}

/// Outcome of queueing one message to a Mach service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachEnqueueOutcome {
    pub name: String,
    pub port: u32,
    /// This message was the first queued to an idle service
    /// and started the job.
    pub started_job: bool,
    /// Messages now waiting for the provider, this one
    /// included, until check-in delivers them.
    pub queued: usize,
}

/// One service as handed to its provider at check-in: the
/// messages queued while idle (drained, in order) and the
/// receive right, present only on the first check-in of an
/// incarnation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckedInService {
    pub name: String,
    pub port: u32,
    pub hidden: bool,
    pub messages: Vec<Vec<u8>>,
    pub receive_right: Option<u32>,
}

/// A provider check-in answer. `running` is false when the
/// job has not been started: check-in reports that, drains
/// nothing, hands out no rights, and never launches the job.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachCheckIn {
    pub job: String,
    pub running: bool,
    pub services: Vec<CheckedInService>,
}

/// Live state for one Mach service of a job.
struct MachServiceState {
    job: String,
    /// Idle port, allocated at registration and preserved for
    /// the life of the advertisement.
    port: u32,
    hidden: bool,
    /// First-message trigger; disarmed for every sibling when
    /// one fires, re-armed for all on stop.
    trigger_armed: bool,
    queue: VecDeque<Vec<u8>>,
    /// The receive right has been handed out for this
    /// incarnation (legacy check-in never hands it twice).
    receive_handed_out: bool,
}

/// Live state for one Mach job: the shared starter and
/// whether an incarnation is up.
struct MachJobState {
    starter: LaunchdStarter,
    running: bool,
    /// Service names in declaration order (excluded disabled
    /// and duplicate names are not here).
    services: Vec<String>,
}

pub struct LaunchdRegistry {
    services: HashMap<String, LaunchdService>,
    /// On-demand advertisement state by service name; eager
    /// records have no entry here.
    advertised: HashMap<String, Advertised>,
    /// Successful lookups, in order; a guest asks launchd for a
    /// service by name and gets its record back.
    pub lookup_log: Vec<String>,
    /// Job monitors by job (service) name.
    monitors: HashMap<String, JobMonitor>,
    /// Job-state reports delivered, in order.
    pub job_reports: Vec<JobReport>,
    /// Extension jobs by label.
    extensions: HashMap<String, ExtensionJobRecord>,
    /// Extension label by job pid (routine 712 asks by pid).
    extension_pids: HashMap<i32, String>,
    /// Extension label by job handle (routine 1009 asks by
    /// handle).
    extension_handles: HashMap<u64, String>,
    /// Mach jobs by label; their services also have records
    /// in `services` (hidden ones included, filtered from
    /// lookup and listings).
    mach_jobs: HashMap<String, MachJobState>,
    /// Mach service state by service name.
    mach_services: HashMap<String, MachServiceState>,
    /// Next idle-port id to allocate.
    next_mach_port: u32,
    /// Bootstrap domains by identity; the system domain
    /// always exists.
    domains: HashMap<BootstrapDomainId, BootstrapDomainState>,
    /// Next bootstrap-port right to allocate.
    next_bootstrap_port: u32,
}

impl std::fmt::Debug for LaunchdRegistry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Starters are closures; show which advertised services
        // are running instead.
        let running: Vec<&str> = self
            .advertised
            .iter()
            .filter(|(_, a)| a.running)
            .map(|(name, _)| name.as_str())
            .collect();
        f.debug_struct("LaunchdRegistry")
            .field("services", &self.services)
            .field("advertised_running", &running)
            .field("lookup_log", &self.lookup_log)
            .field("monitors", &self.monitors)
            .field("job_reports", &self.job_reports)
            .field("bootstrap_domains", &self.bootstrap_domains())
            .finish()
    }
}

impl Default for LaunchdRegistry {
    fn default() -> Self {
        Self {
            services: HashMap::new(),
            advertised: HashMap::new(),
            lookup_log: Vec::new(),
            monitors: HashMap::new(),
            job_reports: Vec::new(),
            extensions: HashMap::new(),
            extension_pids: HashMap::new(),
            extension_handles: HashMap::new(),
            mach_jobs: HashMap::new(),
            mach_services: HashMap::new(),
            // Idle ports start clear of MACH_PORT_NULL (0).
            next_mach_port: 0x1000,
            domains: HashMap::from([(
                BootstrapDomainId::System,
                BootstrapDomainState {
                    // Bootstrap rights start clear of the
                    // Mach idle-port range.
                    bootstrap_port: 0x8000,
                    parent: None,
                    services: HashMap::new(),
                },
            )]),
            next_bootstrap_port: 0x8001,
        }
    }
}

impl LaunchdRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register an eager service record. Conflicts with any
    /// existing record, eager or advertised.
    pub fn register(&mut self, service: LaunchdService) -> Result<(), DarwinError> {
        if self.services.contains_key(&service.name) || self.extensions.contains_key(&service.name)
        {
            return Err(DarwinError::ServiceAlreadyRegistered(service.name));
        }
        self.services.insert(service.name.clone(), service);
        Ok(())
    }

    /// Advertise an on-demand service: publish the record with
    /// eager startup off (`on_demand` is set on the stored
    /// record). Visible in `lookup`/`service_names` before
    /// anything runs; `starter` runs on the first
    /// `ensure_started`. Conflicts with any existing record,
    /// eager or advertised.
    pub fn register_advertised(
        &mut self,
        mut service: LaunchdService,
        starter: LaunchdStarter,
    ) -> Result<(), DarwinError> {
        if self.services.contains_key(&service.name) {
            return Err(DarwinError::ServiceAlreadyRegistered(service.name));
        }
        service.on_demand = true;
        self.advertised.insert(
            service.name.clone(),
            Advertised {
                starter,
                running: false,
            },
        );
        self.services.insert(service.name.clone(), service);
        Ok(())
    }

    /// Whether the service was advertised on-demand, running
    /// or not. Mach job services count, hidden ones included:
    /// advertisement is the state, visibility is separate.
    pub fn is_advertised(&self, name: &str) -> bool {
        self.advertised.contains_key(name) || self.mach_services.contains_key(name)
    }

    /// Whether the service is up: eager records always are;
    /// advertised ones only between a successful start and a
    /// stop; Mach services while their job's incarnation is
    /// up. Unknown names are not running.
    pub fn is_running(&self, name: &str) -> bool {
        if let Some(mach) = self.mach_services.get(name) {
            return self.mach_jobs.get(&mach.job).is_some_and(|job| job.running);
        }
        match self.advertised.get(name) {
            Some(a) => a.running,
            None => self.services.contains_key(name),
        }
    }

    /// Start an advertised service if it is not running; a
    /// no-op for eager and already-running services. Exactly
    /// one starter attempt per call, no internal retry: on
    /// failure the service stays advertised and unstarted, the
    /// error is `ServiceStartFailed`, and the next call may
    /// retry. Unknown names are `UnknownService`.
    pub fn ensure_started(&mut self, name: &str) -> Result<(), DarwinError> {
        if !self.services.contains_key(name) {
            return Err(DarwinError::UnknownService(name.to_string()));
        }
        // A Mach service ensured directly starts its whole
        // job, exactly as its first queued message would.
        if let Some(mach) = self.mach_services.get(name) {
            let job = mach.job.clone();
            return self.start_mach_job(&job).map(|_| ());
        }
        let Some(advertised) = self.advertised.get_mut(name) else {
            return Ok(());
        };
        if advertised.running {
            return Ok(());
        }
        match (advertised.starter)() {
            Ok(()) => {
                advertised.running = true;
                Ok(())
            }
            Err(e) => Err(DarwinError::ServiceStartFailed {
                service: name.to_string(),
                reason: e.to_string(),
            }),
        }
    }

    /// Stop an advertised service and re-arm its starter, so
    /// the next `ensure_started` starts it again, once.
    /// Stopping an already-stopped advertised service is a
    /// no-op; the record stays advertised. Eager records have
    /// no starter to re-arm and cannot be stopped this way
    /// (use `remove`); unknown names are `UnknownService`.
    pub fn stop(&mut self, name: &str) -> Result<(), DarwinError> {
        if !self.services.contains_key(name) {
            return Err(DarwinError::UnknownService(name.to_string()));
        }
        // Stopping a Mach service stops its job: sibling
        // triggers re-arm together, idle ports and queues are
        // preserved for the next incarnation.
        if let Some(mach) = self.mach_services.get(name) {
            let job = mach.job.clone();
            self.stop_mach_job(&job);
            return Ok(());
        }
        let Some(advertised) = self.advertised.get_mut(name) else {
            return Err(DarwinError::InvalidArgument {
                call: "launchd stop eager service",
                value: 0,
            });
        };
        advertised.running = false;
        Ok(())
    }

    /// Look a service up by name. Advertised-unstarted
    /// services resolve here: advertisement is visibility, and
    /// lookup never starts anything. Hidden Mach services do
    /// not resolve: they keep their queue without visibility.
    pub fn lookup(&mut self, name: &str) -> Result<&LaunchdService, DarwinError> {
        if self.mach_services.get(name).is_some_and(|m| m.hidden) {
            return Err(DarwinError::UnknownService(name.to_string()));
        }
        let service = self
            .services
            .get(name)
            .ok_or_else(|| DarwinError::UnknownService(name.to_string()))?;
        self.lookup_log.push(name.to_string());
        Ok(service)
    }

    /// Remove a service record and, for advertised services,
    /// its starter: the name becomes unknown again. Removing
    /// a Mach service removes its whole job and every sibling
    /// record with it.
    pub fn remove(&mut self, name: &str) -> Result<LaunchdService, DarwinError> {
        if let Some(mach) = self.mach_services.get(name) {
            let job = mach.job.clone();
            let siblings = self
                .mach_jobs
                .remove(&job)
                .map(|state| state.services)
                .unwrap_or_default();
            let mut removed = None;
            for sibling in siblings {
                self.mach_services.remove(&sibling);
                if let Some(record) = self.services.remove(&sibling) {
                    if sibling == name {
                        removed = Some(record);
                    }
                }
            }
            return removed.ok_or_else(|| DarwinError::UnknownService(name.to_string()));
        }
        let service = self
            .services
            .remove(name)
            .ok_or_else(|| DarwinError::UnknownService(name.to_string()))?;
        self.advertised.remove(name);
        Ok(service)
    }

    /// Visible service names, sorted. Hidden Mach services
    /// are not listed.
    pub fn service_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .services
            .keys()
            .filter(|name| !self.mach_services.get(*name).is_some_and(|m| m.hidden))
            .map(|s| s.as_str())
            .collect();
        names.sort_unstable();
        names
    }

    /// Visible services; hidden Mach services are not counted.
    pub fn service_count(&self) -> usize {
        self.service_names().len()
    }

    // ------------------------------------------------ Mach jobs
    //
    // First-message activation: lookup reserves, the first
    // queued message starts the provider.

    /// Register a Mach job and advertise its services with
    /// idle ports and armed first-message triggers, without
    /// starting anything — unless `run_at_load` or `prewarm`
    /// is set, which start the job immediately.
    ///
    /// Disabled services and duplicate names (within the job
    /// or against an existing record) are excluded; the rest
    /// still advertise. A job that can never start — no
    /// starter, no program, or no service left after
    /// exclusion — is refused and nothing is advertised: a
    /// name nobody can answer deadlocks synchronous clients.
    /// An immediate start that fails likewise leaves nothing
    /// advertised. Returns the advertised service names in
    /// declaration order.
    pub fn register_mach_job(
        &mut self,
        spec: MachJobSpec,
        starter: Option<LaunchdStarter>,
    ) -> Result<Vec<String>, DarwinError> {
        if self.mach_jobs.contains_key(&spec.label) {
            return Err(DarwinError::ServiceAlreadyRegistered(spec.label));
        }
        let Some(starter) = starter.filter(|_| !spec.program.is_empty()) else {
            return Err(DarwinError::InvalidArgument {
                call: "launchd mach job can never start",
                value: 0,
            });
        };
        let mut names: Vec<String> = Vec::new();
        for service in &spec.services {
            if service.disabled
                || names.contains(&service.name)
                || self.services.contains_key(&service.name)
            {
                continue;
            }
            names.push(service.name.clone());
        }
        if names.is_empty() {
            return Err(DarwinError::InvalidArgument {
                call: "launchd mach job has no advertisable service",
                value: 0,
            });
        }
        for name in &names {
            // First enabled declaration of the name wins.
            let service = spec
                .services
                .iter()
                .find(|s| &s.name == name && !s.disabled)
                .expect("advertised name came from an enabled service");
            let port = self.next_mach_port;
            self.next_mach_port += 1;
            self.mach_services.insert(
                service.name.clone(),
                MachServiceState {
                    job: spec.label.clone(),
                    port,
                    hidden: service.hidden,
                    trigger_armed: true,
                    queue: VecDeque::new(),
                    receive_handed_out: false,
                },
            );
            let mut record = LaunchdService::new(service.name.clone(), spec.program.clone());
            record.label = spec.label.clone();
            record.on_demand = true;
            self.services.insert(service.name.clone(), record);
        }
        self.mach_jobs.insert(
            spec.label.clone(),
            MachJobState {
                starter,
                running: false,
                services: names.clone(),
            },
        );
        if spec.run_at_load || spec.prewarm {
            if let Err(e) = self.start_mach_job(&spec.label) {
                // An immediate start that fails means the job
                // cannot answer; do not stay advertised.
                let _ = self.remove(&names[0]);
                return Err(e);
            }
        }
        Ok(names)
    }

    /// Start a Mach job's incarnation if it is not running:
    /// one starter attempt, and on success every sibling
    /// trigger disarms together. On failure the job stays
    /// advertised and unstarted with triggers still armed, so
    /// the next queued message may retry. Returns whether
    /// this call started it.
    fn start_mach_job(&mut self, label: &str) -> Result<bool, DarwinError> {
        let Some(job) = self.mach_jobs.get_mut(label) else {
            return Err(DarwinError::UnknownService(label.to_string()));
        };
        if job.running {
            return Ok(false);
        }
        match (job.starter)() {
            Ok(()) => {
                job.running = true;
                let siblings = job.services.clone();
                for sibling in siblings {
                    if let Some(state) = self.mach_services.get_mut(&sibling) {
                        state.trigger_armed = false;
                    }
                }
                Ok(true)
            }
            Err(e) => Err(DarwinError::ServiceStartFailed {
                service: label.to_string(),
                reason: e.to_string(),
            }),
        }
    }

    /// Stop a Mach job's incarnation: sibling triggers re-arm
    /// together and the receive-right handout resets for the
    /// next incarnation. Idle ports and queued messages are
    /// preserved.
    fn stop_mach_job(&mut self, label: &str) {
        let Some(job) = self.mach_jobs.get_mut(label) else {
            return;
        };
        job.running = false;
        let siblings = job.services.clone();
        for sibling in siblings {
            if let Some(state) = self.mach_services.get_mut(&sibling) {
                state.trigger_armed = true;
                state.receive_handed_out = false;
            }
        }
    }

    /// Look a Mach service up: reserves the name and returns
    /// its idle port. The same port (and queue) is preserved
    /// across lookups and incarnations, and lookup never
    /// starts the job. Hidden, disabled, and unknown names
    /// do not resolve.
    pub fn lookup_mach_service(
        &mut self,
        name: &str,
    ) -> Result<MachServiceReservation, DarwinError> {
        let state = self
            .mach_services
            .get(name)
            .filter(|m| !m.hidden)
            .ok_or_else(|| DarwinError::UnknownService(name.to_string()))?;
        let reservation = MachServiceReservation {
            name: name.to_string(),
            job: state.job.clone(),
            port: state.port,
            running: self.is_running(name),
            queued: state.queue.len(),
        };
        self.lookup_log.push(name.to_string());
        Ok(reservation)
    }

    /// Whether a Mach service's first-message trigger is
    /// armed. Unknown and non-Mach names are not armed.
    pub fn mach_trigger_armed(&self, name: &str) -> bool {
        self.mach_services
            .get(name)
            .is_some_and(|m| m.trigger_armed)
    }

    /// Messages waiting on a Mach service's idle port.
    pub fn mach_queued(&self, name: &str) -> usize {
        self.mach_services.get(name).map_or(0, |m| m.queue.len())
    }

    /// Queue a message to a Mach service's idle port. The
    /// message is queued first, so it is never lost: if the
    /// job is idle and this service's trigger is armed, that
    /// first queued message starts the job once and disarms
    /// every sibling trigger; the message stays queued for
    /// check-in delivery. While running, queueing starts
    /// nothing. A failed start leaves the message queued and
    /// the trigger armed for the next message. Hidden
    /// services accept and keep their queue the same way;
    /// only visibility differs.
    pub fn enqueue_mach_message(
        &mut self,
        name: &str,
        message: Vec<u8>,
    ) -> Result<MachEnqueueOutcome, DarwinError> {
        let (job, port, armed) = {
            let state = self
                .mach_services
                .get_mut(name)
                .ok_or_else(|| DarwinError::UnknownService(name.to_string()))?;
            state.queue.push_back(message);
            (state.job.clone(), state.port, state.trigger_armed)
        };
        let started_job = if armed && !self.is_running(name) {
            self.start_mach_job(&job)?
        } else {
            false
        };
        Ok(MachEnqueueOutcome {
            name: name.to_string(),
            port,
            started_job,
            queued: self.mach_queued(name),
        })
    }

    /// Provider check-in for a job. Never launches it: an
    /// idle job answers `running: false` with nothing drained
    /// and no rights handed out. A running job's check-in
    /// drains each service's queued messages in order
    /// (hidden services included) and hands each receive
    /// right out on the first check-in of the incarnation
    /// only.
    pub fn check_in(&mut self, label: &str) -> Result<MachCheckIn, DarwinError> {
        let Some(job) = self.mach_jobs.get(label) else {
            return Err(DarwinError::UnknownService(label.to_string()));
        };
        if !job.running {
            return Ok(MachCheckIn {
                job: label.to_string(),
                running: false,
                services: Vec::new(),
            });
        }
        let names = job.services.clone();
        let mut services = Vec::new();
        for name in names {
            let state = self
                .mach_services
                .get_mut(&name)
                .expect("job service state exists");
            let receive_right = if state.receive_handed_out {
                None
            } else {
                state.receive_handed_out = true;
                Some(state.port)
            };
            services.push(CheckedInService {
                name,
                port: state.port,
                hidden: state.hidden,
                messages: state.queue.drain(..).collect(),
                receive_right,
            });
        }
        Ok(MachCheckIn {
            job: label.to_string(),
            running: true,
            services,
        })
    }

    /// Legacy check-in for one Mach service: hands the
    /// receive right out once per incarnation, never twice.
    /// Does not launch the job; while idle it hands out
    /// nothing and consumes nothing, so the right is still
    /// available after the first message starts the job.
    pub fn legacy_check_in(&mut self, name: &str) -> Result<Option<u32>, DarwinError> {
        if !self.mach_services.contains_key(name) {
            return Err(DarwinError::UnknownService(name.to_string()));
        }
        if !self.is_running(name) {
            return Ok(None);
        }
        let state = self.mach_services.get_mut(name).expect("checked above");
        if state.receive_handed_out {
            return Ok(None);
        }
        state.receive_handed_out = true;
        Ok(Some(state.port))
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
        if !self.services.contains_key(job) && !self.extensions.contains_key(job) {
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

    /// Register an extension job with its endpoints. The
    /// label shares the one job namespace with plain
    /// services; pid and handle must be unique among
    /// extension jobs, and endpoint names unique within the
    /// job (an event stream may not reuse a service name).
    /// No endpoint port exists yet: ports are minted lazily
    /// on the first manager ask.
    pub fn register_extension(&mut self, job: ExtensionJob) -> Result<(), DarwinError> {
        if self.services.contains_key(&job.label) || self.extensions.contains_key(&job.label) {
            return Err(DarwinError::ServiceAlreadyRegistered(job.label));
        }
        if self.extension_pids.contains_key(&job.pid) {
            return Err(DarwinError::InvalidArgument {
                call: "launchd extension job pid already registered",
                value: job.pid as u64,
            });
        }
        if self.extension_handles.contains_key(&job.handle) {
            return Err(DarwinError::InvalidArgument {
                call: "launchd extension job handle already registered",
                value: job.handle,
            });
        }
        let mut endpoints: Vec<EndpointRecord> = Vec::new();
        for service in &job.services {
            if service.name.is_empty() {
                return Err(DarwinError::InvalidArgument {
                    call: "launchd extension service name empty",
                    value: 0,
                });
            }
            if endpoints.iter().any(|e| e.name == service.name) {
                return Err(DarwinError::InvalidArgument {
                    call: "launchd extension endpoint name repeated",
                    value: 0,
                });
            }
            endpoints.push(EndpointRecord {
                name: service.name.clone(),
                active: service.active,
                needs_activation: service.needs_activation,
                non_launching: service.non_launching,
                event: false,
                port: None,
            });
        }
        for stream in &job.event_streams {
            if stream.is_empty() {
                return Err(DarwinError::InvalidArgument {
                    call: "launchd extension event stream name empty",
                    value: 0,
                });
            }
            if endpoints.iter().any(|e| &e.name == stream) {
                return Err(DarwinError::InvalidArgument {
                    call: "launchd extension endpoint name repeated",
                    value: 0,
                });
            }
            // An event stream the target asked for is its
            // own endpoint entry: the target is its provider
            // and it is already subscribed, so it needs no
            // activation and asking never launches anything.
            endpoints.push(EndpointRecord {
                name: stream.clone(),
                active: true,
                needs_activation: false,
                non_launching: true,
                event: true,
                port: None,
            });
        }
        self.extension_pids.insert(job.pid, job.label.clone());
        self.extension_handles.insert(job.handle, job.label.clone());
        self.extensions.insert(
            job.label.clone(),
            ExtensionJobRecord {
                label: job.label,
                pid: job.pid,
                handle: job.handle,
                managed_by: job.managed_by,
                endpoints,
            },
        );
        Ok(())
    }

    /// Remove an extension job, deallocating any endpoint
    /// ports minted for it. Returns the job as registered.
    pub fn remove_extension(
        &mut self,
        label: &str,
        ports: &mut MachPortRegistry,
    ) -> Result<ExtensionJob, DarwinError> {
        let record = self
            .extensions
            .remove(label)
            .ok_or_else(|| DarwinError::UnknownService(label.to_string()))?;
        self.extension_pids.remove(&record.pid);
        self.extension_handles.remove(&record.handle);
        for endpoint in &record.endpoints {
            if let Some(port) = endpoint.port {
                let _ = ports.deallocate(port);
            }
        }
        Ok(record.job())
    }

    /// Mark one of an extension's services active or
    /// inactive (its provider started or stopped serving
    /// it). The endpoint stays listed either way; only its
    /// reported Active flag moves.
    pub fn set_service_active(
        &mut self,
        label: &str,
        service: &str,
        active: bool,
    ) -> Result<(), DarwinError> {
        let record = self
            .extensions
            .get_mut(label)
            .ok_or_else(|| DarwinError::UnknownService(label.to_string()))?;
        let endpoint = record
            .endpoints
            .iter_mut()
            .find(|e| !e.event && e.name == service)
            .ok_or(DarwinError::InvalidArgument {
                call: "launchd extension endpoint unknown",
                value: 0,
            })?;
        endpoint.active = active;
        Ok(())
    }

    /// Whether an extension job is registered under `label`.
    pub fn has_extension(&self, label: &str) -> bool {
        self.extensions.contains_key(label)
    }

    /// The port minted for one endpoint so far, if any.
    /// Peeking never mints: a port exists only after a
    /// manager ask created it.
    pub fn endpoint_port(&self, label: &str, endpoint: &str) -> Option<u32> {
        self.extensions
            .get(label)?
            .endpoints
            .iter()
            .find(|e| e.name == endpoint)?
            .port
    }

    /// A job's attributes by pid (launchd routine 712
    /// shape): the answer lists every endpoint with its
    /// flags, and carries a send right to each endpoint
    /// only when the asker is the job's manager (its
    /// job-manager entitlement equals the job's managed-by
    /// name). A non-manager asker gets the same endpoints
    /// with no ports, and no port is minted for it. Each
    /// manager ask hands the asker a fresh send right to
    /// the endpoint's one stable port, minted on the first
    /// manager ask.
    pub fn job_attributes_by_pid(
        &mut self,
        pid: i32,
        asker: &JobAsker,
        ports: &mut MachPortRegistry,
    ) -> Result<JobAttributes, DarwinError> {
        let label = self
            .extension_pids
            .get(&pid)
            .cloned()
            .ok_or(DarwinError::InvalidArgument {
                call: "launchd job attributes unknown pid",
                value: pid as u64,
            })?;
        let record = self
            .extensions
            .get_mut(&label)
            .expect("pid index points at a registered extension");
        let is_manager = asker.job_manager.as_deref() == Some(record.managed_by.as_str());
        if !is_manager {
            return Ok(record.portless_attributes());
        }
        let mut granted = Vec::with_capacity(record.endpoints.len());
        for endpoint in &mut record.endpoints {
            let port = match endpoint.port {
                Some(port) if ports.is_allocated(port) => port,
                _ => {
                    let port = ports.allocate();
                    endpoint.port = Some(port);
                    port
                }
            };
            // The asker receives a send right to the port.
            ports.mod_refs(port, MachRight::Send, 1)?;
            granted.push(Some(port));
        }
        Ok(record.attributes(granted))
    }

    /// A job's attributes by handle (launchd routine 1009
    /// shape): no asker is carried, so the answer never
    /// includes endpoint ports and never mints one, even
    /// after a manager ask minted ports for the job.
    pub fn job_attributes_by_handle(&self, handle: u64) -> Result<JobAttributes, DarwinError> {
        let label = self
            .extension_handles
            .get(&handle)
            .ok_or(DarwinError::InvalidArgument {
                call: "launchd job attributes unknown handle",
                value: handle,
            })?;
        let record = self
            .extensions
            .get(label)
            .expect("handle index points at a registered extension");
        Ok(record.portless_attributes())
    }
}

// ------------------------------------------------ Bootstrap domains
//
// launchd bootstrap domains: the system domain plus one
// per-user domain, each with its own service namespace and
// its own bootstrap port. A process carries the domain it
// was spawned in; that domain, selected before any set-ID
// execution, serves its parent right and its default service
// lookup through spawn, exec, and snapshot restore. A
// credential change (setuid, set-ID exec) never switches
// domain; only an explicit login transition does, and it is
// authoritative over whatever credentials the process holds.

/// Identity of one bootstrap domain: the system domain, or
/// the per-user domain for one uid. `User(0)` is distinct
/// from `System`: root's user domain is not the system
/// domain.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BootstrapDomainId {
    System,
    User(u32),
}

impl BootstrapDomainId {
    pub fn user(uid: u32) -> Self {
        Self::User(uid)
    }

    /// The uid the domain belongs to (0 for the system
    /// domain).
    pub fn uid(self) -> u32 {
        match self {
            Self::System => 0,
            Self::User(uid) => uid,
        }
    }

    pub fn is_system(self) -> bool {
        matches!(self, Self::System)
    }
}

impl std::fmt::Display for BootstrapDomainId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::System => write!(f, "system"),
            Self::User(uid) => write!(f, "user:{uid}"),
        }
    }
}

/// Typed refusals from the bootstrap-domain surface. A
/// lookup that misses inside a known domain is
/// `UnknownService`; naming a domain that does not exist is
/// `UnknownDomain`, never a silent fallthrough to another
/// domain's namespace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootstrapError {
    UnknownDomain(BootstrapDomainId),
    DomainAlreadyExists(BootstrapDomainId),
    UnknownService(String),
    ServiceAlreadyRegistered(String),
    /// A bootstrap right belonging to some other domain was
    /// presented where the caller's own (or its parent's)
    /// right was required.
    CrossDomainBootstrapRight {
        caller: BootstrapDomainId,
        presented: u32,
    },
    /// The caller's domain has no parent (the system
    /// domain), so it has no parent right to serve.
    NoParentDomain(BootstrapDomainId),
    /// A snapshot carried two domains with one bootstrap
    /// right; rights are domain identity and must be unique.
    DuplicateBootstrapRight(u32),
}

impl std::fmt::Display for BootstrapError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnknownDomain(id) => write!(f, "unknown bootstrap domain {id}"),
            Self::DomainAlreadyExists(id) => {
                write!(f, "bootstrap domain {id} already exists")
            }
            Self::UnknownService(name) => write!(f, "unknown service {name}"),
            Self::ServiceAlreadyRegistered(name) => {
                write!(f, "service {name} is already registered")
            }
            Self::CrossDomainBootstrapRight { caller, presented } => write!(
                f,
                "bootstrap right {presented:#x} does not belong to domain {caller} or its parent"
            ),
            Self::NoParentDomain(id) => {
                write!(f, "bootstrap domain {id} has no parent domain")
            }
            Self::DuplicateBootstrapRight(right) => {
                write!(f, "duplicate bootstrap right {right:#x}")
            }
        }
    }
}

impl std::error::Error for BootstrapError {}

/// A process's bootstrap identity: the domain it belongs
/// to, plus its real and effective uids. The domain is
/// fixed at spawn and survives exec and credential changes;
/// only `LaunchdRegistry::login_transition` moves it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BootstrapContext {
    domain: BootstrapDomainId,
    uid: u32,
    euid: u32,
}

impl BootstrapContext {
    pub fn domain(&self) -> BootstrapDomainId {
        self.domain
    }

    pub fn uid(&self) -> u32 {
        self.uid
    }

    pub fn euid(&self) -> u32 {
        self.euid
    }

    /// Spawn inherits the domain (and credentials) exactly:
    /// the child's default lookup and parent right are the
    /// parent's.
    pub fn spawn_child(&self) -> Self {
        *self
    }

    /// Exec keeps the inherited domain. The domain is
    /// selected before set-ID execution, so a set-ID image
    /// (`set_id_uid` is the file owner's uid) changes the
    /// effective uid and nothing about the domain: a
    /// setuid-root helper spawned from a user domain still
    /// looks services up in that user domain.
    pub fn exec(&self, set_id_uid: Option<u32>) -> Self {
        let mut next = *self;
        if let Some(owner) = set_id_uid {
            next.euid = owner;
        }
        next
    }

    /// A credential change alone never switches domain.
    pub fn apply_setuid(&mut self, euid: u32) {
        self.euid = euid;
    }
}

/// Live state for one bootstrap domain: its stable
/// bootstrap port, its parent domain, and its own service
/// namespace.
struct BootstrapDomainState {
    /// Stable send-right identity for this domain's
    /// bootstrap port (routine 209): allocated once at
    /// domain creation, the same on every ask, preserved
    /// through snapshot/restore.
    bootstrap_port: u32,
    parent: Option<BootstrapDomainId>,
    services: HashMap<String, LaunchdService>,
}

/// One domain as captured in a snapshot: identity, stable
/// bootstrap right, parent, and namespace contents.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootstrapDomainSnapshot {
    pub id: BootstrapDomainId,
    pub bootstrap_port: u32,
    pub parent: Option<BootstrapDomainId>,
    /// Services in the domain's namespace, sorted by name.
    pub services: Vec<LaunchdService>,
}

/// A snapshot of every bootstrap domain. Restoring it
/// preserves domain identity exactly, stable rights
/// included, so contexts taken before the snapshot resolve
/// the same right and the same namespace afterwards.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BootstrapSnapshot {
    /// Domains sorted by identity, system first.
    pub domains: Vec<BootstrapDomainSnapshot>,
}

impl LaunchdRegistry {
    /// Create a bootstrap domain under `parent` (per-user
    /// domains parent to the system domain) and return its
    /// stable bootstrap send right. The parent must exist;
    /// creating a domain that already exists is refused
    /// rather than re-allocating its right.
    pub fn create_bootstrap_domain(
        &mut self,
        id: BootstrapDomainId,
        parent: Option<BootstrapDomainId>,
    ) -> Result<u32, BootstrapError> {
        if self.domains.contains_key(&id) {
            return Err(BootstrapError::DomainAlreadyExists(id));
        }
        if let Some(parent) = parent {
            if !self.domains.contains_key(&parent) {
                return Err(BootstrapError::UnknownDomain(parent));
            }
        }
        let bootstrap_port = self.next_bootstrap_port;
        self.next_bootstrap_port += 1;
        self.domains.insert(
            id,
            BootstrapDomainState {
                bootstrap_port,
                parent,
                services: HashMap::new(),
            },
        );
        Ok(bootstrap_port)
    }

    pub fn bootstrap_domain_exists(&self, id: BootstrapDomainId) -> bool {
        self.domains.contains_key(&id)
    }

    /// Every domain identity, sorted, system first.
    pub fn bootstrap_domains(&self) -> Vec<BootstrapDomainId> {
        let mut ids: Vec<BootstrapDomainId> = self.domains.keys().copied().collect();
        ids.sort_unstable();
        ids
    }

    /// A process context in an existing domain. Unknown
    /// domains are refused: a context is never silently
    /// placed in the system domain instead.
    pub fn bootstrap_context(
        &self,
        domain: BootstrapDomainId,
        uid: u32,
    ) -> Result<BootstrapContext, BootstrapError> {
        if !self.domains.contains_key(&domain) {
            return Err(BootstrapError::UnknownDomain(domain));
        }
        Ok(BootstrapContext {
            domain,
            uid,
            euid: uid,
        })
    }

    /// The stable send right for a domain's bootstrap port
    /// (routine 209): the same right identity on every ask,
    /// distinct per domain.
    pub fn bootstrap_send_right_for(
        &self,
        domain: BootstrapDomainId,
    ) -> Result<u32, BootstrapError> {
        self.domains
            .get(&domain)
            .map(|state| state.bootstrap_port)
            .ok_or(BootstrapError::UnknownDomain(domain))
    }

    /// Routine 209 for a caller: the stable send right of
    /// the caller's inherited domain, whatever its current
    /// credentials are.
    pub fn bootstrap_send_right(&self, caller: &BootstrapContext) -> Result<u32, BootstrapError> {
        self.bootstrap_send_right_for(caller.domain)
    }

    /// The parent domain of a domain, if it has one.
    pub fn bootstrap_parent(
        &self,
        domain: BootstrapDomainId,
    ) -> Result<Option<BootstrapDomainId>, BootstrapError> {
        self.domains
            .get(&domain)
            .map(|state| state.parent)
            .ok_or(BootstrapError::UnknownDomain(domain))
    }

    /// The parent right the caller's inherited domain
    /// serves: the stable send right of its parent domain.
    /// The system domain has no parent and refuses typed.
    pub fn parent_bootstrap_right(&self, caller: &BootstrapContext) -> Result<u32, BootstrapError> {
        let parent = self
            .bootstrap_parent(caller.domain)?
            .ok_or(BootstrapError::NoParentDomain(caller.domain))?;
        self.bootstrap_send_right_for(parent)
    }

    /// Validate a presented parent right: it must be the
    /// parent domain's stable right exactly. A sibling
    /// domain's right, or the caller's own right presented
    /// as its parent's, is cross-domain misuse.
    pub fn validate_parent_right(
        &self,
        caller: &BootstrapContext,
        presented: u32,
    ) -> Result<(), BootstrapError> {
        if presented == self.parent_bootstrap_right(caller)? {
            Ok(())
        } else {
            Err(BootstrapError::CrossDomainBootstrapRight {
                caller: caller.domain,
                presented,
            })
        }
    }

    /// Register a service in one domain's namespace. The
    /// same name may exist in other domains; a duplicate
    /// inside this domain is refused.
    pub fn register_in_domain(
        &mut self,
        domain: BootstrapDomainId,
        service: LaunchdService,
    ) -> Result<(), BootstrapError> {
        let state = self
            .domains
            .get_mut(&domain)
            .ok_or(BootstrapError::UnknownDomain(domain))?;
        if state.services.contains_key(&service.name) {
            return Err(BootstrapError::ServiceAlreadyRegistered(service.name));
        }
        state.services.insert(service.name.clone(), service);
        Ok(())
    }

    /// Default service lookup: resolves in the caller's
    /// inherited domain only. A name registered solely in
    /// another domain is unknown here, never resolved
    /// across domains.
    pub fn lookup_in_domain(
        &mut self,
        caller: &BootstrapContext,
        name: &str,
    ) -> Result<&LaunchdService, BootstrapError> {
        let state = self
            .domains
            .get(&caller.domain)
            .ok_or(BootstrapError::UnknownDomain(caller.domain))?;
        let service = state
            .services
            .get(name)
            .ok_or_else(|| BootstrapError::UnknownService(name.to_string()))?;
        self.lookup_log.push(name.to_string());
        Ok(service)
    }

    /// Lookup through a presented bootstrap right: the
    /// right must be the caller's own domain right. Using
    /// another domain's right to reach its namespace is
    /// cross-domain misuse and refused before any lookup.
    pub fn lookup_with_bootstrap_right(
        &mut self,
        caller: &BootstrapContext,
        presented: u32,
        name: &str,
    ) -> Result<&LaunchdService, BootstrapError> {
        if presented != self.bootstrap_send_right(caller)? {
            return Err(BootstrapError::CrossDomainBootstrapRight {
                caller: caller.domain,
                presented,
            });
        }
        self.lookup_in_domain(caller, name)
    }

    /// Visible service names in one domain's namespace,
    /// sorted.
    pub fn service_names_in_domain(
        &self,
        domain: BootstrapDomainId,
    ) -> Result<Vec<&str>, BootstrapError> {
        let state = self
            .domains
            .get(&domain)
            .ok_or(BootstrapError::UnknownDomain(domain))?;
        let mut names: Vec<&str> = state.services.keys().map(|s| s.as_str()).collect();
        names.sort_unstable();
        Ok(names)
    }

    /// Remove a service from one domain's namespace; other
    /// domains' records of the same name are untouched.
    pub fn remove_from_domain(
        &mut self,
        domain: BootstrapDomainId,
        name: &str,
    ) -> Result<LaunchdService, BootstrapError> {
        let state = self
            .domains
            .get_mut(&domain)
            .ok_or(BootstrapError::UnknownDomain(domain))?;
        state
            .services
            .remove(name)
            .ok_or_else(|| BootstrapError::UnknownService(name.to_string()))
    }

    /// Explicit login transition: authoritative. The
    /// context moves to `domain` regardless of the
    /// credentials it currently holds, and its uid/euid
    /// become the domain's. A per-user domain that does
    /// not exist yet is created under the system domain,
    /// as at login; the system domain always exists.
    /// Returns the domain moved from.
    pub fn login_transition(
        &mut self,
        caller: &mut BootstrapContext,
        domain: BootstrapDomainId,
    ) -> Result<BootstrapDomainId, BootstrapError> {
        if !self.domains.contains_key(&domain) {
            match domain {
                BootstrapDomainId::User(_) => {
                    self.create_bootstrap_domain(domain, Some(BootstrapDomainId::System))?;
                }
                BootstrapDomainId::System => {
                    return Err(BootstrapError::UnknownDomain(domain));
                }
            }
        }
        let previous = caller.domain;
        caller.domain = domain;
        caller.uid = domain.uid();
        caller.euid = domain.uid();
        Ok(previous)
    }

    /// Capture every domain's identity, stable right,
    /// parent, and namespace for snapshot/restore.
    pub fn snapshot_bootstrap(&self) -> BootstrapSnapshot {
        let mut domains: Vec<BootstrapDomainSnapshot> = self
            .domains
            .iter()
            .map(|(id, state)| {
                let mut services: Vec<LaunchdService> = state.services.values().cloned().collect();
                services.sort_by(|a, b| a.name.cmp(&b.name));
                BootstrapDomainSnapshot {
                    id: *id,
                    bootstrap_port: state.bootstrap_port,
                    parent: state.parent,
                    services,
                }
            })
            .collect();
        domains.sort_by_key(|domain| domain.id);
        BootstrapSnapshot { domains }
    }

    /// Restore a bootstrap snapshot, preserving domain
    /// identity and stable rights exactly. Validated
    /// before anything changes: the system domain must be
    /// present, identities and rights unique, every parent
    /// inside the snapshot. A refused restore leaves the
    /// current domains untouched. The right allocator
    /// moves past every restored right, so domains created
    /// after a restore never collide with restored ones.
    pub fn restore_bootstrap(&mut self, snapshot: BootstrapSnapshot) -> Result<(), BootstrapError> {
        if !snapshot
            .domains
            .iter()
            .any(|domain| domain.id == BootstrapDomainId::System)
        {
            return Err(BootstrapError::UnknownDomain(BootstrapDomainId::System));
        }
        let mut restored: HashMap<BootstrapDomainId, BootstrapDomainState> = HashMap::new();
        let mut rights: Vec<u32> = Vec::new();
        for domain in &snapshot.domains {
            if restored.contains_key(&domain.id) {
                return Err(BootstrapError::DomainAlreadyExists(domain.id));
            }
            if rights.contains(&domain.bootstrap_port) {
                return Err(BootstrapError::DuplicateBootstrapRight(
                    domain.bootstrap_port,
                ));
            }
            rights.push(domain.bootstrap_port);
            let mut seen: Vec<&str> = Vec::new();
            for service in &domain.services {
                if seen.contains(&service.name.as_str()) {
                    return Err(BootstrapError::ServiceAlreadyRegistered(
                        service.name.clone(),
                    ));
                }
                seen.push(service.name.as_str());
            }
            restored.insert(
                domain.id,
                BootstrapDomainState {
                    bootstrap_port: domain.bootstrap_port,
                    parent: domain.parent,
                    services: domain
                        .services
                        .iter()
                        .map(|service| (service.name.clone(), service.clone()))
                        .collect(),
                },
            );
        }
        for domain in &snapshot.domains {
            if let Some(parent) = domain.parent {
                if !restored.contains_key(&parent) {
                    return Err(BootstrapError::UnknownDomain(parent));
                }
            }
        }
        if let Some(max_right) = rights.iter().max() {
            self.next_bootstrap_port = self.next_bootstrap_port.max(max_right + 1);
        }
        self.domains = restored;
        Ok(())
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
        registry
            .rearm_job_monitor("com.spyboy.job", 10, 13)
            .unwrap();
        assert!(registry.job_monitor_armed("com.spyboy.job"));
        assert!(registry.report_job_state("com.spyboy.job", 0));
        assert_eq!(registry.job_reports.len(), 2);
        assert_eq!(registry.job_reports[1].via_send_once, 13);
        assert_eq!(registry.job_reports[1].state, 0);
        // A job with no monitor reports quietly.
        assert!(!registry.report_job_state("com.spyboy.other", 1));
    }

    fn wallpaper_extension() -> ExtensionJob {
        ExtensionJob::new("com.spyboy.wallpaper", 4242, 77)
            .service(ExtensionService::new("com.spyboy.wallpaper.service"))
            .service(ExtensionService::new("com.spyboy.wallpaper.legacy").inactive())
            .event_stream("com.spyboy.wallpaper.events")
    }

    #[test]
    fn probe_extension_endpoints_manager_gating() {
        // Probe gate (verify/extension-endpoints): routine
        // 712 lists an extension's endpoints with flags to
        // anyone, but endpoint send rights go only to the
        // job's manager; routine 1009 never carries ports.
        let mut registry = LaunchdRegistry::new();
        let mut ports = MachPortRegistry::new();
        registry.register_extension(wallpaper_extension()).unwrap();

        // Non-manager ask: same endpoints, no ports, and
        // nothing minted for it.
        let answer = registry
            .job_attributes_by_pid(4242, &JobAsker::plain(200), &mut ports)
            .unwrap();
        assert_eq!(answer.label, "com.spyboy.wallpaper");
        assert_eq!(answer.pid, 4242);
        assert_eq!(answer.handle, 77);
        assert_eq!(answer.managed_by, DEFAULT_MANAGED_BY);
        assert_eq!(answer.endpoints.len(), 3);
        let service = &answer.endpoints[0];
        assert_eq!(service.name, "com.spyboy.wallpaper.service");
        assert!(service.active);
        assert!(service.needs_activation);
        assert!(!service.non_launching);
        assert!(!service.event);
        assert_eq!(service.port, None);
        // Inactive service: listed, Active false.
        let legacy = &answer.endpoints[1];
        assert_eq!(legacy.name, "com.spyboy.wallpaper.legacy");
        assert!(!legacy.active);
        assert!(legacy.needs_activation);
        assert_eq!(legacy.port, None);
        // Event stream: its own endpoint entry.
        let events = &answer.endpoints[2];
        assert_eq!(events.name, "com.spyboy.wallpaper.events");
        assert!(events.event);
        assert!(events.active);
        assert!(!events.needs_activation);
        assert!(events.non_launching);
        assert_eq!(events.port, None);
        assert_eq!(ports.port_count(), 0);
        assert_eq!(
            registry.endpoint_port("com.spyboy.wallpaper", "com.spyboy.wallpaper.service"),
            None
        );

        // Manager ask: every endpoint carries a send right.
        let manager = JobAsker::manager(100, DEFAULT_MANAGED_BY);
        let answer = registry
            .job_attributes_by_pid(4242, &manager, &mut ports)
            .unwrap();
        assert_eq!(answer.endpoints.len(), 3);
        for endpoint in &answer.endpoints {
            let port = endpoint.port.expect("manager answer carries ports");
            let rights = ports.rights(port).expect("minted port is registered");
            assert_eq!(rights.get(&MachRight::Receive), Some(&1));
            assert_eq!(rights.get(&MachRight::Send), Some(&1));
        }
        // Flags are the same as the portless answer.
        assert!(answer.endpoints[0].active);
        assert!(!answer.endpoints[1].active);
        assert!(answer.endpoints[2].event);
        assert_eq!(ports.port_count(), 3);

        // By-handle ask: portless even now that ports exist.
        let answer = registry.job_attributes_by_handle(77).unwrap();
        assert_eq!(answer.endpoints.len(), 3);
        assert!(answer.endpoints.iter().all(|e| e.port.is_none()));
        assert!(!answer.endpoints[1].active);
    }

    #[test]
    fn probe_extension_endpoint_port_stable_and_lazy() {
        // Ports are minted on the first manager ask and
        // reused: identity is stable per endpoint, each
        // manager ask adds one send right, and only the
        // job's own manager counts as manager.
        let mut registry = LaunchdRegistry::new();
        let mut ports = MachPortRegistry::new();
        registry.register_extension(wallpaper_extension()).unwrap();
        let manager = JobAsker::manager(100, DEFAULT_MANAGED_BY);

        let first = registry
            .job_attributes_by_pid(4242, &manager, &mut ports)
            .unwrap();
        let second = registry
            .job_attributes_by_pid(4242, &manager, &mut ports)
            .unwrap();
        for (a, b) in first.endpoints.iter().zip(&second.endpoints) {
            assert_eq!(a.port, b.port, "port identity is stable per endpoint");
        }
        assert_ne!(first.endpoints[0].port, first.endpoints[1].port);
        assert_ne!(first.endpoints[0].port, first.endpoints[2].port);
        let service_port = first.endpoints[0].port.unwrap();
        let rights = ports.rights(service_port).unwrap();
        assert_eq!(rights.get(&MachRight::Send), Some(&2));
        assert_eq!(
            registry.endpoint_port("com.spyboy.wallpaper", "com.spyboy.wallpaper.service"),
            Some(service_port)
        );

        // An asker managing some other name is not this
        // job's manager: portless, and no new send right.
        let other = JobAsker::manager(201, "com.apple.other");
        let answer = registry
            .job_attributes_by_pid(4242, &other, &mut ports)
            .unwrap();
        assert!(answer.endpoints.iter().all(|e| e.port.is_none()));
        let rights = ports.rights(service_port).unwrap();
        assert_eq!(rights.get(&MachRight::Send), Some(&2));

        // A job managed by someone else answers ports only
        // to that manager.
        registry
            .register_extension(
                ExtensionJob::new("com.spyboy.widget", 5151, 88)
                    .managed_by("com.spyboy.widgetmanager")
                    .service(ExtensionService::new("com.spyboy.widget.service")),
            )
            .unwrap();
        let answer = registry
            .job_attributes_by_pid(5151, &manager, &mut ports)
            .unwrap();
        assert!(answer.endpoints.iter().all(|e| e.port.is_none()));
        let widget_manager = JobAsker::manager(300, "com.spyboy.widgetmanager");
        let answer = registry
            .job_attributes_by_pid(5151, &widget_manager, &mut ports)
            .unwrap();
        assert!(answer.endpoints[0].port.is_some());

        // Activity flips show in later answers; the
        // endpoint stays listed.
        registry
            .set_service_active("com.spyboy.wallpaper", "com.spyboy.wallpaper.legacy", true)
            .unwrap();
        let answer = registry.job_attributes_by_handle(77).unwrap();
        assert!(answer.endpoints[1].active);
        registry
            .set_service_active(
                "com.spyboy.wallpaper",
                "com.spyboy.wallpaper.service",
                false,
            )
            .unwrap();
        let answer = registry
            .job_attributes_by_pid(4242, &manager, &mut ports)
            .unwrap();
        assert!(!answer.endpoints[0].active);
        assert_eq!(answer.endpoints[0].port, Some(service_port));
    }

    #[test]
    fn probe_extension_unknown_job_and_registration_refusals() {
        let mut registry = LaunchdRegistry::new();
        let mut ports = MachPortRegistry::new();
        // Unknown job refused typed on both query shapes.
        assert!(matches!(
            registry.job_attributes_by_pid(9999, &JobAsker::plain(1), &mut ports),
            Err(DarwinError::InvalidArgument { .. })
        ));
        assert!(matches!(
            registry.job_attributes_by_handle(9999),
            Err(DarwinError::InvalidArgument { .. })
        ));
        assert!(matches!(
            registry.set_service_active("com.spyboy.missing", "svc", true),
            Err(DarwinError::UnknownService(_))
        ));
        assert!(matches!(
            registry.remove_extension("com.spyboy.missing", &mut ports),
            Err(DarwinError::UnknownService(_))
        ));

        registry.register_extension(wallpaper_extension()).unwrap();
        // Unknown endpoint on a known job is refused typed.
        assert!(matches!(
            registry.set_service_active("com.spyboy.wallpaper", "com.spyboy.nope", true),
            Err(DarwinError::InvalidArgument { .. })
        ));
        // Event streams are not services for activity flips.
        assert!(matches!(
            registry.set_service_active(
                "com.spyboy.wallpaper",
                "com.spyboy.wallpaper.events",
                false
            ),
            Err(DarwinError::InvalidArgument { .. })
        ));
        // Duplicate label / pid / handle are refused.
        assert!(matches!(
            registry.register_extension(wallpaper_extension()),
            Err(DarwinError::ServiceAlreadyRegistered(_))
        ));
        assert!(matches!(
            registry.register_extension(ExtensionJob::new("com.spyboy.other", 4242, 99)),
            Err(DarwinError::InvalidArgument { .. })
        ));
        assert!(matches!(
            registry.register_extension(ExtensionJob::new("com.spyboy.other", 6000, 77)),
            Err(DarwinError::InvalidArgument { .. })
        ));
        // Repeated endpoint names are refused, including an
        // event stream reusing a service name.
        assert!(matches!(
            registry.register_extension(
                ExtensionJob::new("com.spyboy.dup", 6001, 100)
                    .service(ExtensionService::new("com.spyboy.dup.svc"))
                    .service(ExtensionService::new("com.spyboy.dup.svc")),
            ),
            Err(DarwinError::InvalidArgument { .. })
        ));
        assert!(matches!(
            registry.register_extension(
                ExtensionJob::new("com.spyboy.dup", 6001, 100)
                    .service(ExtensionService::new("com.spyboy.dup.svc"))
                    .event_stream("com.spyboy.dup.svc"),
            ),
            Err(DarwinError::InvalidArgument { .. })
        ));
        // The label namespace is shared with plain services.
        assert!(matches!(
            registry.register(LaunchdService::new(
                "com.spyboy.wallpaper",
                "/bin/wallpaper"
            )),
            Err(DarwinError::ServiceAlreadyRegistered(_))
        ));
        registry
            .register(LaunchdService::new("com.spyboy.plain", "/bin/plain"))
            .unwrap();
        assert!(matches!(
            registry.register_extension(ExtensionJob::new("com.spyboy.plain", 6002, 101)),
            Err(DarwinError::ServiceAlreadyRegistered(_))
        ));

        // Removal deallocates minted ports and frees the
        // pid/handle for a fresh registration.
        let manager = JobAsker::manager(100, DEFAULT_MANAGED_BY);
        let answer = registry
            .job_attributes_by_pid(4242, &manager, &mut ports)
            .unwrap();
        let minted: Vec<u32> = answer.endpoints.iter().filter_map(|e| e.port).collect();
        assert_eq!(minted.len(), 3);
        let removed = registry
            .remove_extension("com.spyboy.wallpaper", &mut ports)
            .unwrap();
        assert_eq!(removed.label, "com.spyboy.wallpaper");
        assert_eq!(removed.services.len(), 2);
        assert_eq!(removed.event_streams, vec!["com.spyboy.wallpaper.events"]);
        assert!(!registry.has_extension("com.spyboy.wallpaper"));
        for port in minted {
            assert!(!ports.is_allocated(port));
        }
        assert!(matches!(
            registry.job_attributes_by_pid(4242, &manager, &mut ports),
            Err(DarwinError::InvalidArgument { .. })
        ));
        registry.register_extension(wallpaper_extension()).unwrap();
        assert!(registry.has_extension("com.spyboy.wallpaper"));
    }

    #[test]
    fn probe_advertised_visible_unstarted_then_starts_once() {
        // Probe gate (verify/on-demand-xpc): advertised record
        // resolves in lookup/names without starting; first
        // ensure_started runs the starter once, repeats reuse,
        // stop re-arms, remove makes the name unknown again.
        use std::sync::atomic::AtomicU32;
        use std::sync::Arc;
        let starts = Arc::new(AtomicU32::new(0));
        let counter = starts.clone();
        let mut registry = LaunchdRegistry::new();
        registry
            .register_advertised(
                LaunchdService::new("com.spyboy.lazy", "/usr/libexec/lazy"),
                Box::new(move || {
                    counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    Ok(())
                }),
            )
            .unwrap();
        assert!(registry.is_advertised("com.spyboy.lazy"));
        assert!(!registry.is_running("com.spyboy.lazy"));
        assert_eq!(registry.service_names(), vec!["com.spyboy.lazy"]);
        let found = registry.lookup("com.spyboy.lazy").unwrap();
        assert!(found.on_demand, "advertised records are on-demand");
        assert_eq!(
            starts.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "lookup/names must not start"
        );

        registry.ensure_started("com.spyboy.lazy").unwrap();
        assert_eq!(starts.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert!(registry.is_running("com.spyboy.lazy"));
        registry.ensure_started("com.spyboy.lazy").unwrap();
        assert_eq!(
            starts.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "running service must not restart"
        );

        registry.stop("com.spyboy.lazy").unwrap();
        assert!(!registry.is_running("com.spyboy.lazy"));
        assert!(registry.lookup("com.spyboy.lazy").is_ok());
        registry.ensure_started("com.spyboy.lazy").unwrap();
        assert_eq!(
            starts.load(std::sync::atomic::Ordering::SeqCst),
            2,
            "ensure after stop restarts once"
        );

        registry.remove("com.spyboy.lazy").unwrap();
        assert!(!registry.is_advertised("com.spyboy.lazy"));
        assert!(matches!(
            registry.ensure_started("com.spyboy.lazy"),
            Err(DarwinError::UnknownService(_))
        ));
    }

    #[test]
    fn probe_advertised_starter_failure_and_conflicts() {
        use std::sync::atomic::AtomicU32;
        use std::sync::Arc;
        let attempts = Arc::new(AtomicU32::new(0));
        let counter = attempts.clone();
        let mut registry = LaunchdRegistry::new();
        registry
            .register_advertised(
                LaunchdService::new("com.spyboy.flaky", "/bin/flaky"),
                Box::new(move || {
                    counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    if counter.load(std::sync::atomic::Ordering::SeqCst) == 1 {
                        Err(DarwinError::Persistence("not ready".to_string()))
                    } else {
                        Ok(())
                    }
                }),
            )
            .unwrap();
        assert!(matches!(
            registry.ensure_started("com.spyboy.flaky"),
            Err(DarwinError::ServiceStartFailed { ref service, .. })
                if service == "com.spyboy.flaky"
        ));
        assert_eq!(
            attempts.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "one attempt per ensure"
        );
        assert!(!registry.is_running("com.spyboy.flaky"));
        registry.ensure_started("com.spyboy.flaky").unwrap();
        assert!(registry.is_running("com.spyboy.flaky"));

        // Conflicts both ways; eager stop refused; unknown
        // ensure/stop stay UnknownService.
        assert!(matches!(
            registry.register(LaunchdService::new("com.spyboy.flaky", "/bin/flaky")),
            Err(DarwinError::ServiceAlreadyRegistered(_))
        ));
        assert!(matches!(
            registry.register_advertised(
                LaunchdService::new("com.spyboy.flaky", "/bin/flaky"),
                Box::new(|| Ok(())),
            ),
            Err(DarwinError::ServiceAlreadyRegistered(_))
        ));
        registry
            .register(LaunchdService::new("com.spyboy.eager", "/bin/eager"))
            .unwrap();
        assert!(registry.is_running("com.spyboy.eager"));
        assert!(matches!(
            registry.stop("com.spyboy.eager"),
            Err(DarwinError::InvalidArgument { .. })
        ));
        registry.ensure_started("com.spyboy.eager").unwrap();
        assert!(matches!(
            registry.ensure_started("com.spyboy.missing"),
            Err(DarwinError::UnknownService(_))
        ));
        assert!(matches!(
            registry.stop("com.spyboy.missing"),
            Err(DarwinError::UnknownService(_))
        ));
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

    fn counting_starter(starts: std::sync::Arc<std::sync::atomic::AtomicU32>) -> LaunchdStarter {
        Box::new(move || {
            starts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(())
        })
    }

    #[test]
    fn probe_mach_lookup_reserves_first_message_starts_once() {
        // Probe gate (verify/first-message-activation):
        // lookup reserves the name and idle port without
        // starting; the first queued message starts the job
        // once, disarms sibling triggers, and is delivered at
        // check-in. A second message starts nothing.
        use std::sync::atomic::{AtomicU32, Ordering};
        use std::sync::Arc;
        let starts = Arc::new(AtomicU32::new(0));
        let mut registry = LaunchdRegistry::new();
        let names = registry
            .register_mach_job(
                MachJobSpec::new(
                    "com.spyboy.provider",
                    "/usr/libexec/provider",
                    vec![
                        MachServiceSpec::new("com.spyboy.provider.main"),
                        MachServiceSpec::new("com.spyboy.provider.aux"),
                    ],
                ),
                Some(counting_starter(starts.clone())),
            )
            .unwrap();
        assert_eq!(
            names,
            vec!["com.spyboy.provider.main", "com.spyboy.provider.aux"]
        );
        assert_eq!(
            starts.load(Ordering::SeqCst),
            0,
            "registration must not start"
        );

        // Lookup reserves: same idle port twice, still idle.
        let first = registry
            .lookup_mach_service("com.spyboy.provider.main")
            .unwrap();
        let second = registry
            .lookup_mach_service("com.spyboy.provider.main")
            .unwrap();
        assert_eq!(first.port, second.port, "idle port is preserved");
        assert_ne!(first.port, 0);
        assert!(!first.running);
        assert!(registry.lookup("com.spyboy.provider.main").is_ok());
        assert_eq!(starts.load(Ordering::SeqCst), 0, "lookup must not start");
        assert!(registry.mach_trigger_armed("com.spyboy.provider.main"));
        assert!(registry.mach_trigger_armed("com.spyboy.provider.aux"));

        // First queued message starts the job once.
        let outcome = registry
            .enqueue_mach_message("com.spyboy.provider.main", b"hello".to_vec())
            .unwrap();
        assert!(outcome.started_job);
        assert_eq!(outcome.port, first.port, "message lands on the idle port");
        assert_eq!(outcome.queued, 1);
        assert_eq!(starts.load(Ordering::SeqCst), 1);
        assert!(registry.is_running("com.spyboy.provider.main"));
        assert!(registry.is_running("com.spyboy.provider.aux"));
        // Sibling triggers disarmed together.
        assert!(!registry.mach_trigger_armed("com.spyboy.provider.main"));
        assert!(
            !registry.mach_trigger_armed("com.spyboy.provider.aux"),
            "sibling trigger must disarm when one fires"
        );

        // Second message, to the sibling, starts nothing.
        let outcome = registry
            .enqueue_mach_message("com.spyboy.provider.aux", b"aux".to_vec())
            .unwrap();
        assert!(!outcome.started_job);
        assert_eq!(starts.load(Ordering::SeqCst), 1, "starts once");

        // Check-in delivers both queued messages in order.
        let check = registry.check_in("com.spyboy.provider").unwrap();
        assert!(check.running);
        assert_eq!(check.services.len(), 2);
        assert_eq!(check.services[0].messages, vec![b"hello".to_vec()]);
        assert_eq!(check.services[1].messages, vec![b"aux".to_vec()]);
        assert_eq!(check.services[0].receive_right, Some(first.port));
        assert_eq!(registry.mach_queued("com.spyboy.provider.main"), 0);

        // Stop re-arms every trigger and preserves port/queue:
        // a queued message to the sibling now starts it again.
        registry.stop("com.spyboy.provider.main").unwrap();
        assert!(!registry.is_running("com.spyboy.provider.aux"));
        assert!(registry.mach_trigger_armed("com.spyboy.provider.main"));
        assert!(registry.mach_trigger_armed("com.spyboy.provider.aux"));
        let again = registry
            .lookup_mach_service("com.spyboy.provider.main")
            .unwrap();
        assert_eq!(again.port, first.port, "port survives incarnations");
        let outcome = registry
            .enqueue_mach_message("com.spyboy.provider.aux", b"again".to_vec())
            .unwrap();
        assert!(outcome.started_job);
        assert_eq!(starts.load(Ordering::SeqCst), 2);
    }

    #[test]
    fn probe_mach_hidden_queue_check_in_and_legacy_right() {
        // Hidden services keep queues without visibility;
        // check-in does not launch; legacy check-in never
        // hands the receive right out twice.
        use std::sync::atomic::{AtomicU32, Ordering};
        use std::sync::Arc;
        let starts = Arc::new(AtomicU32::new(0));
        let mut registry = LaunchdRegistry::new();
        registry
            .register_mach_job(
                MachJobSpec::new(
                    "com.spyboy.mixed",
                    "/usr/libexec/mixed",
                    vec![
                        MachServiceSpec::new("com.spyboy.mixed.open"),
                        MachServiceSpec::hidden("com.spyboy.mixed.secret"),
                    ],
                ),
                Some(counting_starter(starts.clone())),
            )
            .unwrap();
        // Hidden: not listed, not counted, lookup does not resolve.
        assert_eq!(registry.service_names(), vec!["com.spyboy.mixed.open"]);
        assert_eq!(registry.service_count(), 1);
        assert!(matches!(
            registry.lookup("com.spyboy.mixed.secret"),
            Err(DarwinError::UnknownService(_))
        ));
        assert!(matches!(
            registry.lookup_mach_service("com.spyboy.mixed.secret"),
            Err(DarwinError::UnknownService(_))
        ));
        assert!(registry.is_advertised("com.spyboy.mixed.secret"));

        // Check-in before any message: reports idle, launches
        // nothing, hands out nothing.
        let check = registry.check_in("com.spyboy.mixed").unwrap();
        assert!(!check.running);
        assert!(check.services.is_empty());
        assert_eq!(starts.load(Ordering::SeqCst), 0, "check-in must not launch");
        assert_eq!(
            registry.legacy_check_in("com.spyboy.mixed.open").unwrap(),
            None,
            "legacy check-in while idle hands out nothing"
        );
        assert_eq!(starts.load(Ordering::SeqCst), 0);

        // A message to the hidden service queues, starts the
        // job, and is preserved for check-in delivery.
        let outcome = registry
            .enqueue_mach_message("com.spyboy.mixed.secret", b"secret".to_vec())
            .unwrap();
        assert!(outcome.started_job);
        assert_eq!(registry.mach_queued("com.spyboy.mixed.secret"), 1);
        assert_eq!(
            registry.service_names(),
            vec!["com.spyboy.mixed.open"],
            "hidden stays invisible while running"
        );
        let check = registry.check_in("com.spyboy.mixed").unwrap();
        let secret = check
            .services
            .iter()
            .find(|s| s.name == "com.spyboy.mixed.secret")
            .unwrap();
        assert!(secret.hidden);
        assert_eq!(secret.messages, vec![b"secret".to_vec()]);
        assert!(secret.receive_right.is_some());

        // Legacy check-in: the open service's right was not
        // consumed by the idle check-in above, but check-in
        // already handed it out, so legacy gets nothing; and
        // a second legacy check-in never re-hands a right.
        assert_eq!(
            registry.legacy_check_in("com.spyboy.mixed.open").unwrap(),
            None
        );
        assert_eq!(
            registry.legacy_check_in("com.spyboy.mixed.secret").unwrap(),
            None
        );

        // Next incarnation: legacy hands the right once.
        registry.stop("com.spyboy.mixed.open").unwrap();
        registry
            .enqueue_mach_message("com.spyboy.mixed.open", b"wake".to_vec())
            .unwrap();
        let port = registry
            .lookup_mach_service("com.spyboy.mixed.open")
            .unwrap()
            .port;
        assert_eq!(
            registry.legacy_check_in("com.spyboy.mixed.open").unwrap(),
            Some(port)
        );
        assert_eq!(
            registry.legacy_check_in("com.spyboy.mixed.open").unwrap(),
            None,
            "legacy check-in must not hand the receive right twice"
        );
        // Unknown check-ins stay typed errors.
        assert!(matches!(
            registry.check_in("com.spyboy.missing"),
            Err(DarwinError::UnknownService(_))
        ));
        assert!(matches!(
            registry.legacy_check_in("com.spyboy.missing"),
            Err(DarwinError::UnknownService(_))
        ));
        assert!(matches!(
            registry.enqueue_mach_message("com.spyboy.missing", vec![]),
            Err(DarwinError::UnknownService(_))
        ));
    }

    #[test]
    fn probe_mach_exclusions_immediate_and_never_start() {
        // Disabled/duplicate names are excluded; RunAtLoad
        // and prewarm start immediately; a job that can never
        // start is not advertised.
        use std::sync::atomic::{AtomicU32, Ordering};
        use std::sync::Arc;
        let starts = Arc::new(AtomicU32::new(0));
        let mut registry = LaunchdRegistry::new();
        registry
            .register(LaunchdService::new("com.spyboy.taken", "/bin/taken"))
            .unwrap();
        let names = registry
            .register_mach_job(
                MachJobSpec::new(
                    "com.spyboy.filtered",
                    "/usr/libexec/filtered",
                    vec![
                        MachServiceSpec::new("com.spyboy.filtered.main"),
                        MachServiceSpec::new("com.spyboy.filtered.main"),
                        MachServiceSpec::disabled("com.spyboy.filtered.off"),
                        MachServiceSpec::new("com.spyboy.taken"),
                    ],
                ),
                Some(counting_starter(starts.clone())),
            )
            .unwrap();
        assert_eq!(names, vec!["com.spyboy.filtered.main"]);
        assert!(matches!(
            registry.lookup_mach_service("com.spyboy.filtered.off"),
            Err(DarwinError::UnknownService(_))
        ));
        assert_eq!(starts.load(Ordering::SeqCst), 0);

        // RunAtLoad and prewarm are immediate, triggers disarmed.
        for (label, run_at_load, prewarm) in [
            ("com.spyboy.atload", true, false),
            ("com.spyboy.prewarmed", false, true),
        ] {
            let mut spec = MachJobSpec::new(
                label,
                "/usr/libexec/immediate",
                vec![MachServiceSpec::new(format!("{label}.svc"))],
            );
            spec.run_at_load = run_at_load;
            spec.prewarm = prewarm;
            registry
                .register_mach_job(spec, Some(counting_starter(starts.clone())))
                .unwrap();
            assert!(registry.is_running(&format!("{label}.svc")));
            assert!(!registry.mach_trigger_armed(&format!("{label}.svc")));
        }
        assert_eq!(starts.load(Ordering::SeqCst), 2);

        // Can never start: no starter, no program, or nothing
        // advertisable. Nothing stays advertised.
        for spec in [
            MachJobSpec::new(
                "com.spyboy.nostarter",
                "/bin/x",
                vec![MachServiceSpec::new("com.spyboy.nostarter.svc")],
            ),
            MachJobSpec::new(
                "com.spyboy.noprogram",
                "",
                vec![MachServiceSpec::new("com.spyboy.noprogram.svc")],
            ),
            MachJobSpec::new(
                "com.spyboy.alloff",
                "/bin/x",
                vec![MachServiceSpec::disabled("com.spyboy.alloff.svc")],
            ),
        ] {
            let svc = spec.services[0].name.clone();
            let starter = if spec.label == "com.spyboy.nostarter" {
                None
            } else {
                Some(counting_starter(starts.clone()))
            };
            assert!(registry.register_mach_job(spec, starter).is_err());
            assert!(
                matches!(registry.lookup(&svc), Err(DarwinError::UnknownService(_))),
                "{svc} must not stay advertised"
            );
            assert!(!registry.is_advertised(&svc));
        }

        // Immediate start failure also leaves nothing advertised.
        let mut spec = MachJobSpec::new(
            "com.spyboy.broken",
            "/bin/broken",
            vec![MachServiceSpec::new("com.spyboy.broken.svc")],
        );
        spec.run_at_load = true;
        assert!(matches!(
            registry.register_mach_job(
                spec,
                Some(Box::new(|| Err(DarwinError::Persistence(
                    "nope".to_string()
                )))),
            ),
            Err(DarwinError::ServiceStartFailed { .. })
        ));
        assert!(matches!(
            registry.lookup("com.spyboy.broken.svc"),
            Err(DarwinError::UnknownService(_))
        ));

        // On-demand starter failure: message stays queued,
        // trigger stays armed, next message retries and both
        // messages deliver in order.
        let attempts = Arc::new(AtomicU32::new(0));
        let counter = attempts.clone();
        registry
            .register_mach_job(
                MachJobSpec::new(
                    "com.spyboy.flakyjob",
                    "/bin/flaky",
                    vec![MachServiceSpec::new("com.spyboy.flakyjob.svc")],
                ),
                Some(Box::new(move || {
                    if counter.fetch_add(1, Ordering::SeqCst) == 0 {
                        Err(DarwinError::Persistence("not ready".to_string()))
                    } else {
                        Ok(())
                    }
                })),
            )
            .unwrap();
        assert!(matches!(
            registry.enqueue_mach_message("com.spyboy.flakyjob.svc", b"one".to_vec()),
            Err(DarwinError::ServiceStartFailed { .. })
        ));
        assert_eq!(registry.mach_queued("com.spyboy.flakyjob.svc"), 1);
        assert!(registry.mach_trigger_armed("com.spyboy.flakyjob.svc"));
        let outcome = registry
            .enqueue_mach_message("com.spyboy.flakyjob.svc", b"two".to_vec())
            .unwrap();
        assert!(outcome.started_job);
        assert_eq!(outcome.queued, 2);
        let check = registry.check_in("com.spyboy.flakyjob").unwrap();
        assert_eq!(
            check.services[0].messages,
            vec![b"one".to_vec(), b"two".to_vec()]
        );

        // Removing one sibling removes the whole job.
        registry.remove("com.spyboy.filtered.main").unwrap();
        assert!(matches!(
            registry.lookup("com.spyboy.filtered.main"),
            Err(DarwinError::UnknownService(_))
        ));
        assert!(matches!(
            registry.check_in("com.spyboy.filtered"),
            Err(DarwinError::UnknownService(_))
        ));
    }
    fn domain_registry() -> LaunchdRegistry {
        // System domain (built in) plus two per-user domains
        // under it, each with a same-named service pointing
        // at a different program, and one user-only service.
        let mut registry = LaunchdRegistry::new();
        registry
            .create_bootstrap_domain(
                BootstrapDomainId::user(501),
                Some(BootstrapDomainId::System),
            )
            .unwrap();
        registry
            .create_bootstrap_domain(
                BootstrapDomainId::user(502),
                Some(BootstrapDomainId::System),
            )
            .unwrap();
        for (domain, program) in [
            (BootstrapDomainId::System, "/usr/libexec/system-agent"),
            (BootstrapDomainId::user(501), "/Users/a/agent"),
            (BootstrapDomainId::user(502), "/Users/b/agent"),
        ] {
            registry
                .register_in_domain(domain, LaunchdService::new("com.spyboy.agent", program))
                .unwrap();
        }
        registry
            .register_in_domain(
                BootstrapDomainId::user(501),
                LaunchdService::new("com.spyboy.a-only", "/Users/a/only"),
            )
            .unwrap();
        registry
    }

    #[test]
    fn probe_bootstrap_lookup_isolation_between_domains() {
        // Probe gate (verify/bootstrap-domain): default
        // lookup resolves in the caller's domain only. The
        // same name in three domains is three records; a
        // name registered solely in another domain is
        // unknown, never resolved across domains.
        let mut registry = domain_registry();
        for (domain, uid, program) in [
            (BootstrapDomainId::System, 0, "/usr/libexec/system-agent"),
            (BootstrapDomainId::user(501), 501, "/Users/a/agent"),
            (BootstrapDomainId::user(502), 502, "/Users/b/agent"),
        ] {
            let caller = registry.bootstrap_context(domain, uid).unwrap();
            let found = registry
                .lookup_in_domain(&caller, "com.spyboy.agent")
                .unwrap();
            assert_eq!(found.program_arguments, vec![program]);
        }
        let caller_b = registry
            .bootstrap_context(BootstrapDomainId::user(502), 502)
            .unwrap();
        assert!(matches!(
            registry.lookup_in_domain(&caller_b, "com.spyboy.a-only"),
            Err(BootstrapError::UnknownService(_))
        ));
        let caller_system = registry
            .bootstrap_context(BootstrapDomainId::System, 0)
            .unwrap();
        assert!(matches!(
            registry.lookup_in_domain(&caller_system, "com.spyboy.a-only"),
            Err(BootstrapError::UnknownService(_))
        ));
        // Namespaces list separately; duplicate inside one
        // domain refused, same name elsewhere already fine
        // (registered above in all three).
        assert_eq!(
            registry
                .service_names_in_domain(BootstrapDomainId::user(501))
                .unwrap(),
            vec!["com.spyboy.a-only", "com.spyboy.agent"]
        );
        assert_eq!(
            registry
                .service_names_in_domain(BootstrapDomainId::System)
                .unwrap(),
            vec!["com.spyboy.agent"]
        );
        assert!(matches!(
            registry.register_in_domain(
                BootstrapDomainId::user(501),
                LaunchdService::new("com.spyboy.agent", "/bin/dup"),
            ),
            Err(BootstrapError::ServiceAlreadyRegistered(_))
        ));
        // Removal touches only its own domain.
        registry
            .remove_from_domain(BootstrapDomainId::user(501), "com.spyboy.agent")
            .unwrap();
        let caller_a = registry
            .bootstrap_context(BootstrapDomainId::user(501), 501)
            .unwrap();
        assert!(matches!(
            registry.lookup_in_domain(&caller_a, "com.spyboy.agent"),
            Err(BootstrapError::UnknownService(_))
        ));
        assert!(registry
            .lookup_in_domain(&caller_b, "com.spyboy.agent")
            .is_ok());
    }

    #[test]
    fn probe_bootstrap_stable_right_and_parent_right() {
        // Routine 209: the same send-right identity on every
        // ask, distinct per domain. The inherited domain
        // serves its parent's right; a sibling's right (or
        // the caller's own) presented as the parent right,
        // or used to reach another namespace, is typed
        // cross-domain misuse.
        let mut registry = domain_registry();
        let caller_a = registry
            .bootstrap_context(BootstrapDomainId::user(501), 501)
            .unwrap();
        let first = registry.bootstrap_send_right(&caller_a).unwrap();
        for _ in 0..3 {
            assert_eq!(registry.bootstrap_send_right(&caller_a).unwrap(), first);
        }
        assert_ne!(first, 0);
        let system_right = registry
            .bootstrap_send_right_for(BootstrapDomainId::System)
            .unwrap();
        let sibling_right = registry
            .bootstrap_send_right_for(BootstrapDomainId::user(502))
            .unwrap();
        assert_ne!(first, system_right);
        assert_ne!(first, sibling_right);
        assert_ne!(system_right, sibling_right);

        // Parent right is the system domain's stable right.
        assert_eq!(
            registry.parent_bootstrap_right(&caller_a).unwrap(),
            system_right
        );
        registry
            .validate_parent_right(&caller_a, system_right)
            .unwrap();
        for presented in [sibling_right, first] {
            assert!(matches!(
                registry.validate_parent_right(&caller_a, presented),
                Err(BootstrapError::CrossDomainBootstrapRight {
                    caller: BootstrapDomainId::User(501),
                    presented: p,
                }) if p == presented
            ));
        }
        // Lookup through another domain's right refused
        // before lookup; through the caller's own resolves.
        assert!(matches!(
            registry.lookup_with_bootstrap_right(&caller_a, sibling_right, "com.spyboy.agent"),
            Err(BootstrapError::CrossDomainBootstrapRight { .. })
        ));
        let found = registry
            .lookup_with_bootstrap_right(&caller_a, first, "com.spyboy.agent")
            .unwrap();
        assert_eq!(found.program_arguments, vec!["/Users/a/agent"]);

        // The system domain has no parent right to serve.
        let caller_system = registry
            .bootstrap_context(BootstrapDomainId::System, 0)
            .unwrap();
        assert!(matches!(
            registry.parent_bootstrap_right(&caller_system),
            Err(BootstrapError::NoParentDomain(BootstrapDomainId::System))
        ));
        assert!(matches!(
            registry.validate_parent_right(&caller_system, system_right),
            Err(BootstrapError::NoParentDomain(BootstrapDomainId::System))
        ));
    }

    #[test]
    fn probe_bootstrap_setuid_and_exec_keep_domain() {
        // The domain is selected before set-ID execution:
        // spawn, set-ID exec, and setuid change credentials
        // only. A setuid-root helper from user 501's domain
        // still resolves 501's namespace and 501's right.
        let mut registry = domain_registry();
        let caller = registry
            .bootstrap_context(BootstrapDomainId::user(501), 501)
            .unwrap();
        let right = registry.bootstrap_send_right(&caller).unwrap();

        let child = caller.spawn_child();
        assert_eq!(child.domain(), BootstrapDomainId::user(501));

        let setid_root = child.exec(Some(0));
        assert_eq!(setid_root.euid(), 0);
        assert_eq!(setid_root.uid(), 501);
        assert_eq!(setid_root.domain(), BootstrapDomainId::user(501));
        assert_eq!(registry.bootstrap_send_right(&setid_root).unwrap(), right);
        let found = registry
            .lookup_in_domain(&setid_root, "com.spyboy.agent")
            .unwrap();
        assert_eq!(
            found.program_arguments,
            vec!["/Users/a/agent"],
            "set-ID exec must not fall through to the system namespace"
        );
        assert!(registry
            .lookup_in_domain(&setid_root, "com.spyboy.a-only")
            .is_ok());

        // Set-ID to another user, and plain setuid, same rule.
        let setid_other = caller.exec(Some(502));
        assert_eq!(setid_other.domain(), BootstrapDomainId::user(501));
        let mut setuid = caller;
        setuid.apply_setuid(0);
        assert_eq!(setuid.domain(), BootstrapDomainId::user(501));
        assert_eq!(registry.bootstrap_send_right(&setuid).unwrap(), right);
        // Non-set-ID exec keeps credentials and domain.
        let plain = caller.exec(None);
        assert_eq!(plain, caller);
    }

    #[test]
    fn probe_bootstrap_login_transition_switches_authoritatively() {
        // Only an explicit login transition moves the
        // domain, and it wins over held credentials: a
        // root-euid process logging in as 502 lands in 502's
        // domain with 502's credentials and namespace. A
        // first login creates the per-user domain.
        let mut registry = domain_registry();
        let mut caller = registry
            .bootstrap_context(BootstrapDomainId::System, 0)
            .unwrap();
        let previous = registry
            .login_transition(&mut caller, BootstrapDomainId::user(501))
            .unwrap();
        assert_eq!(previous, BootstrapDomainId::System);
        assert_eq!(caller.domain(), BootstrapDomainId::user(501));
        assert_eq!((caller.uid(), caller.euid()), (501, 501));
        assert_eq!(
            registry
                .lookup_in_domain(&caller, "com.spyboy.agent")
                .unwrap()
                .program_arguments,
            vec!["/Users/a/agent"]
        );

        caller.apply_setuid(0);
        registry
            .login_transition(&mut caller, BootstrapDomainId::user(502))
            .unwrap();
        assert_eq!(caller.domain(), BootstrapDomainId::user(502));
        assert_eq!(
            (caller.uid(), caller.euid()),
            (502, 502),
            "login overrides held credentials"
        );
        assert!(matches!(
            registry.lookup_in_domain(&caller, "com.spyboy.a-only"),
            Err(BootstrapError::UnknownService(_))
        ));

        // First login for a new user creates the domain
        // under the system domain, with its own right.
        assert!(!registry.bootstrap_domain_exists(BootstrapDomainId::user(503)));
        registry
            .login_transition(&mut caller, BootstrapDomainId::user(503))
            .unwrap();
        assert!(registry.bootstrap_domain_exists(BootstrapDomainId::user(503)));
        assert_eq!(
            registry
                .bootstrap_parent(BootstrapDomainId::user(503))
                .unwrap(),
            Some(BootstrapDomainId::System)
        );
        let right_503 = registry.bootstrap_send_right(&caller).unwrap();
        assert_ne!(
            right_503,
            registry
                .bootstrap_send_right_for(BootstrapDomainId::user(502))
                .unwrap()
        );

        // Login back to the system domain.
        registry
            .login_transition(&mut caller, BootstrapDomainId::System)
            .unwrap();
        assert_eq!(caller.domain(), BootstrapDomainId::System);
        assert_eq!((caller.uid(), caller.euid()), (0, 0));
    }

    #[test]
    fn probe_bootstrap_snapshot_restore_preserves_identity() {
        // Snapshot/restore preserves domain identity: same
        // domains, same stable rights, same parents, same
        // namespaces. A context from before the snapshot
        // resolves identically after restore into a fresh
        // registry, and new domains never reuse a restored
        // right.
        let mut registry = domain_registry();
        let caller_a = registry
            .bootstrap_context(BootstrapDomainId::user(501), 501)
            .unwrap();
        let right_a = registry.bootstrap_send_right(&caller_a).unwrap();
        let snapshot = registry.snapshot_bootstrap();
        assert_eq!(
            snapshot.domains.iter().map(|d| d.id).collect::<Vec<_>>(),
            vec![
                BootstrapDomainId::System,
                BootstrapDomainId::user(501),
                BootstrapDomainId::user(502),
            ]
        );

        let mut restored = LaunchdRegistry::new();
        restored.restore_bootstrap(snapshot.clone()).unwrap();
        assert_eq!(restored.snapshot_bootstrap(), snapshot);
        assert_eq!(restored.bootstrap_send_right(&caller_a).unwrap(), right_a);
        assert_eq!(
            restored
                .lookup_in_domain(&caller_a, "com.spyboy.agent")
                .unwrap()
                .program_arguments,
            vec!["/Users/a/agent"]
        );
        assert_eq!(
            restored.parent_bootstrap_right(&caller_a).unwrap(),
            registry
                .bootstrap_send_right_for(BootstrapDomainId::System)
                .unwrap()
        );
        // Allocator moved past restored rights.
        let new_right = restored
            .create_bootstrap_domain(
                BootstrapDomainId::user(504),
                Some(BootstrapDomainId::System),
            )
            .unwrap();
        assert!(snapshot
            .domains
            .iter()
            .all(|d| d.bootstrap_port != new_right));

        // Refused restores change nothing: unknown parent,
        // duplicate right, missing system domain.
        let before = restored.snapshot_bootstrap();
        let mut bad_parent = snapshot.clone();
        bad_parent.domains[1].parent = Some(BootstrapDomainId::user(999));
        assert!(matches!(
            restored.restore_bootstrap(bad_parent),
            Err(BootstrapError::UnknownDomain(BootstrapDomainId::User(999)))
        ));
        let mut dup_right = snapshot.clone();
        dup_right.domains[2].bootstrap_port = dup_right.domains[1].bootstrap_port;
        assert!(matches!(
            restored.restore_bootstrap(dup_right),
            Err(BootstrapError::DuplicateBootstrapRight(_))
        ));
        let mut no_system = snapshot.clone();
        no_system.domains.retain(|d| !d.id.is_system());
        assert!(matches!(
            restored.restore_bootstrap(no_system),
            Err(BootstrapError::UnknownDomain(BootstrapDomainId::System))
        ));
        assert_eq!(restored.snapshot_bootstrap(), before);
    }

    #[test]
    fn probe_bootstrap_unknown_domain_refusals() {
        // Unknown domains refuse typed everywhere, including
        // a stale context whose domain a restore removed;
        // nothing falls through to the system domain.
        let mut registry = domain_registry();
        let unknown = BootstrapDomainId::user(999);
        assert!(matches!(
            registry.bootstrap_context(unknown, 999),
            Err(BootstrapError::UnknownDomain(BootstrapDomainId::User(999)))
        ));
        assert!(matches!(
            registry.bootstrap_send_right_for(unknown),
            Err(BootstrapError::UnknownDomain(_))
        ));
        assert!(matches!(
            registry.register_in_domain(unknown, LaunchdService::new("com.spyboy.x", "/bin/x")),
            Err(BootstrapError::UnknownDomain(_))
        ));
        assert!(matches!(
            registry.service_names_in_domain(unknown),
            Err(BootstrapError::UnknownDomain(_))
        ));
        assert!(matches!(
            registry.remove_from_domain(unknown, "com.spyboy.agent"),
            Err(BootstrapError::UnknownDomain(_))
        ));
        // Creating under an unknown parent, and re-creating
        // an existing domain, refuse without allocating.
        assert!(matches!(
            registry.create_bootstrap_domain(BootstrapDomainId::user(600), Some(unknown)),
            Err(BootstrapError::UnknownDomain(BootstrapDomainId::User(999)))
        ));
        assert!(!registry.bootstrap_domain_exists(BootstrapDomainId::user(600)));
        assert!(matches!(
            registry.create_bootstrap_domain(
                BootstrapDomainId::user(501),
                Some(BootstrapDomainId::System),
            ),
            Err(BootstrapError::DomainAlreadyExists(
                BootstrapDomainId::User(501)
            ))
        ));

        // Stale context after a restore without its domain.
        let caller_a = registry
            .bootstrap_context(BootstrapDomainId::user(501), 501)
            .unwrap();
        let system_only = BootstrapSnapshot {
            domains: vec![BootstrapDomainSnapshot {
                id: BootstrapDomainId::System,
                bootstrap_port: 0x8000,
                parent: None,
                services: Vec::new(),
            }],
        };
        registry.restore_bootstrap(system_only).unwrap();
        assert!(matches!(
            registry.bootstrap_send_right(&caller_a),
            Err(BootstrapError::UnknownDomain(BootstrapDomainId::User(501)))
        ));
        assert!(matches!(
            registry.lookup_in_domain(&caller_a, "com.spyboy.agent"),
            Err(BootstrapError::UnknownDomain(BootstrapDomainId::User(501)))
        ));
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
struct RestartMachServiceState {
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
    services: HashMap<String, RestartMachServiceState>,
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
            RestartMachServiceState {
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
