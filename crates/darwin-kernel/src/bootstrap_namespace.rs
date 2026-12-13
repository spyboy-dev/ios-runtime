//! launchd bootstrap namespace: pre-created Mach service ports,
//! look-up/check-in rights split, recycle vs ResetAtClose,
//! HideUntilCheckIn, and subset bootstrap contexts.
//!
//! Semantics (oracle: `docs/reference/freebsd-launchd-mach.md`,
//! round 82; behavior only, code is ours): launchd creates the
//! MachServices port and publishes the name before the job's
//! process exists, so clients hold a name, never a PID.
//! `bootstrap_look_up` returns a send right; the first message
//! queues on the port whose receive right launchd still holds,
//! and pending traffic on a dormant job is the on-demand launch
//! trigger (here: `activation_pending`). `bootstrap_check_in`
//! hands the job the receive right with queued messages intact.
//! Job exit or receive-right close recycles the receive right
//! back to launchd — the name stays registered and clients keep
//! their send right — unless the service opted into
//! `ResetAtClose`, in which case outstanding send rights die
//! (port-death notification) and a fresh port is recreated
//! atomically under the same name. `HideUntilCheckIn` reserves
//! the name but look-up fails until the job checks in. A task's
//! bootstrap context scopes which names it can look up: the
//! root context sees everything, a subset context only its
//! granted names.
//!
//! This is the namespace core only. It sits beside
//! `launchd::LaunchdRegistry` (name-to-program records, Mach
//! job advertisement, restart core) without changing that API;
//! guest C dispatch (`bootstrap_look_up`/`bootstrap_check_in`
//! MIG routines) and real spawn wiring are follow-ups. Port
//! identities are local ids tagged with `mach_ports::MachRight`
//! kinds; wiring them into `MachPortRegistry` refcounts is a
//! follow-up too.

use crate::mach_ports::MachRight;
use std::collections::{HashMap, HashSet, VecDeque};
use std::fmt;

/// `kern_return_t` values from `servers/bootstrap.h`.
pub const BOOTSTRAP_SUCCESS: u32 = 0;
pub const BOOTSTRAP_NOT_PRIVILEGED: u32 = 1100;
pub const BOOTSTRAP_NAME_IN_USE: u32 = 1101;
pub const BOOTSTRAP_UNKNOWN_SERVICE: u32 = 1102;
pub const BOOTSTRAP_SERVICE_ACTIVE: u32 = 1103;

/// Typed bootstrap failure. The split that matters to guests:
/// `UnknownService` (name not published / not visible in this
/// context / hidden until check-in) vs `ServiceActive`
/// (already checked in).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BootstrapError {
    UnknownService(String),
    ServiceActive(String),
    NameInUse(String),
    NotPrivileged,
    /// Send attempted through a right whose port generation was
    /// reset at close: the right is now a dead name.
    DeadName {
        service: String,
        generation: u64,
    },
}

impl BootstrapError {
    pub fn kern_return(&self) -> u32 {
        match self {
            Self::UnknownService(_) => BOOTSTRAP_UNKNOWN_SERVICE,
            Self::ServiceActive(_) => BOOTSTRAP_SERVICE_ACTIVE,
            Self::NameInUse(_) => BOOTSTRAP_NAME_IN_USE,
            Self::NotPrivileged => BOOTSTRAP_NOT_PRIVILEGED,
            // MACH_SEND_INVALID_DEST; no bootstrap code covers a
            // dead send right, it is a Mach-level failure.
            Self::DeadName { .. } => 0x1000_000a,
        }
    }
}

impl fmt::Display for BootstrapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownService(n) => write!(f, "BOOTSTRAP_UNKNOWN_SERVICE: {n}"),
            Self::ServiceActive(n) => write!(f, "BOOTSTRAP_SERVICE_ACTIVE: {n}"),
            Self::NameInUse(n) => write!(f, "BOOTSTRAP_NAME_IN_USE: {n}"),
            Self::NotPrivileged => write!(f, "BOOTSTRAP_NOT_PRIVILEGED"),
            Self::DeadName {
                service,
                generation,
            } => {
                write!(f, "dead name: {service} generation {generation}")
            }
        }
    }
}

impl std::error::Error for BootstrapError {}

/// Per-service options, mirroring the launchd plist keys of the
/// same names inside a `MachServices` entry.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ServiceOptions {
    /// On job exit / receive-right close, kill outstanding send
    /// rights (death notification) and recreate the port
    /// atomically instead of recycling it.
    pub reset_at_close: bool,
    /// Reserve the name but fail look-up until first check-in
    /// (and again after each exit, until the next check-in).
    pub hide_until_check_in: bool,
}

impl ServiceOptions {
    pub fn reset_at_close() -> Self {
        Self {
            reset_at_close: true,
            hide_until_check_in: false,
        }
    }
    pub fn hide_until_check_in() -> Self {
        Self {
            reset_at_close: false,
            hide_until_check_in: true,
        }
    }
}

/// A bootstrap context: the scope a task's bootstrap port
/// grants. `ROOT` is the privileged context (direct launchd
/// descendants); subsets see only their granted names.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BootstrapContext(pub u64);

impl BootstrapContext {
    pub const ROOT: Self = Self(0);
}

/// A send right handed out by look-up. `generation` pins it to
/// one incarnation of the service port: a ResetAtClose exit
/// bumps the generation and every older right is a dead name,
/// while a recycled port keeps the generation so existing
/// rights stay valid across job restarts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendRight {
    /// Unique id of this issued right (death notifications name
    /// rights by it).
    pub id: u64,
    pub service: String,
    pub port: u32,
    pub generation: u64,
    pub kind: MachRight,
}

/// The receive right handed to the job at check-in, with the
/// messages queued while dormant, drained in order.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceiveRight {
    pub service: String,
    pub port: u32,
    pub generation: u64,
    pub kind: MachRight,
    pub queued_messages: Vec<Vec<u8>>,
}

/// Outcome of queueing one message through a send right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendOutcome {
    pub queued: usize,
    /// This message landed on a dormant job and armed on-demand
    /// activation (first such message only reports `true` once
    /// per dormant period via `activation_triggered`).
    pub activation_pending: bool,
    pub activation_triggered: bool,
}

/// Outcome of a job exit / receive-right close.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExitOutcome {
    pub service: String,
    /// True when ResetAtClose recreated the port: `port` is the
    /// fresh identity and `death_notifications` lists the send
    /// rights that died. False when the port was recycled:
    /// same port, same generation, clients unaffected.
    pub reset: bool,
    pub port: u32,
    pub generation: u64,
    pub death_notifications: Vec<u64>,
    /// Messages still queued for the next incarnation.
    pub queued: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ServiceState {
    /// Port pre-created, receive right held by launchd, job not
    /// checked in (may not even exist yet).
    Dormant,
    /// Job holds the receive right.
    CheckedIn,
}

struct Service {
    options: ServiceOptions,
    port: u32,
    generation: u64,
    state: ServiceState,
    queue: VecDeque<Vec<u8>>,
    activation_pending: bool,
    /// Ids of send rights issued for the current generation.
    live_send_rights: HashSet<u64>,
}

/// The bootstrap namespace: published service names, their
/// pre-created ports, and the contexts that scope visibility.
pub struct BootstrapNamespace {
    services: HashMap<String, Service>,
    /// Subset grants by context id. Root (0) is implicit: all.
    subsets: HashMap<u64, HashSet<String>>,
    next_port: u32,
    next_right_id: u64,
    next_context: u64,
}

impl Default for BootstrapNamespace {
    fn default() -> Self {
        Self::new()
    }
}

impl BootstrapNamespace {
    pub fn new() -> Self {
        Self {
            services: HashMap::new(),
            subsets: HashMap::new(),
            // Port 0 is MACH_PORT_NULL; start above it.
            next_port: 0x100,
            next_right_id: 1,
            next_context: 1,
        }
    }

    fn alloc_port(&mut self) -> u32 {
        let port = self.next_port;
        self.next_port += 1;
        port
    }

    /// Publish a service name with its port pre-created, before
    /// any job process exists. Returns the port identity.
    /// Re-publishing a live name is `BOOTSTRAP_NAME_IN_USE`.
    pub fn register_service(
        &mut self,
        name: impl Into<String>,
        options: ServiceOptions,
    ) -> Result<u32, BootstrapError> {
        let name = name.into();
        if self.services.contains_key(&name) {
            return Err(BootstrapError::NameInUse(name));
        }
        let port = self.alloc_port();
        self.services.insert(
            name,
            Service {
                options,
                port,
                generation: 0,
                state: ServiceState::Dormant,
                queue: VecDeque::new(),
                activation_pending: false,
                live_send_rights: HashSet::new(),
            },
        );
        Ok(port)
    }

    /// Create a subset bootstrap context that can look up only
    /// `names` (names need not be registered yet; visibility is
    /// checked at look-up time).
    pub fn create_subset(
        &mut self,
        names: impl IntoIterator<Item = impl Into<String>>,
    ) -> BootstrapContext {
        let id = self.next_context;
        self.next_context += 1;
        self.subsets
            .insert(id, names.into_iter().map(Into::into).collect());
        BootstrapContext(id)
    }

    fn visible(&self, ctx: BootstrapContext, name: &str) -> bool {
        if ctx == BootstrapContext::ROOT {
            return true;
        }
        self.subsets
            .get(&ctx.0)
            .is_some_and(|granted| granted.contains(name))
    }

    /// Names visible in `ctx` right now: published, in scope,
    /// and not hidden-until-check-in while dormant. Sorted.
    pub fn visible_names(&self, ctx: BootstrapContext) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .services
            .iter()
            .filter(|(name, svc)| {
                self.visible(ctx, name)
                    && !(svc.options.hide_until_check_in && svc.state == ServiceState::Dormant)
            })
            .map(|(name, _)| name.as_str())
            .collect();
        names.sort_unstable();
        names
    }

    /// `bootstrap_look_up`: resolve a name in `ctx` to a send
    /// right. Works before the job exists (that is the point);
    /// fails `UnknownService` for unpublished names, names
    /// outside a subset context, and HideUntilCheckIn services
    /// that have not checked in.
    pub fn look_up(
        &mut self,
        ctx: BootstrapContext,
        name: &str,
    ) -> Result<SendRight, BootstrapError> {
        if !self.visible(ctx, name) {
            return Err(BootstrapError::UnknownService(name.to_string()));
        }
        let svc = self
            .services
            .get_mut(name)
            .ok_or_else(|| BootstrapError::UnknownService(name.to_string()))?;
        if svc.options.hide_until_check_in && svc.state == ServiceState::Dormant {
            return Err(BootstrapError::UnknownService(name.to_string()));
        }
        let id = self.next_right_id;
        self.next_right_id += 1;
        svc.live_send_rights.insert(id);
        Ok(SendRight {
            id,
            service: name.to_string(),
            port: svc.port,
            generation: svc.generation,
            kind: MachRight::Send,
        })
    }

    /// Queue one message through a send right. On a dormant
    /// service the message waits on the launchd-held port and
    /// arms activation; on a checked-in service it queues for
    /// the provider's next `receive`.
    pub fn send(
        &mut self,
        right: &SendRight,
        message: Vec<u8>,
    ) -> Result<SendOutcome, BootstrapError> {
        let svc = self
            .services
            .get_mut(&right.service)
            .ok_or_else(|| BootstrapError::UnknownService(right.service.clone()))?;
        if right.generation != svc.generation || !svc.live_send_rights.contains(&right.id) {
            return Err(BootstrapError::DeadName {
                service: right.service.clone(),
                generation: right.generation,
            });
        }
        svc.queue.push_back(message);
        let mut triggered = false;
        if svc.state == ServiceState::Dormant && !svc.activation_pending {
            svc.activation_pending = true;
            triggered = true;
        }
        Ok(SendOutcome {
            queued: svc.queue.len(),
            activation_pending: svc.activation_pending,
            activation_triggered: triggered,
        })
    }

    /// Whether a send right is still live (not killed by a
    /// ResetAtClose reset).
    pub fn is_send_right_valid(&self, right: &SendRight) -> bool {
        self.services.get(&right.service).is_some_and(|svc| {
            right.generation == svc.generation && svc.live_send_rights.contains(&right.id)
        })
    }

    /// `bootstrap_check_in`: hand the job its receive right with
    /// queued messages intact. Unknown name (not in the job's
    /// MachServices) is `UnknownService`; a second check-in
    /// while active is `ServiceActive`. Check-in also unhides a
    /// HideUntilCheckIn service and clears activation-pending.
    pub fn check_in(&mut self, name: &str) -> Result<ReceiveRight, BootstrapError> {
        let svc = self
            .services
            .get_mut(name)
            .ok_or_else(|| BootstrapError::UnknownService(name.to_string()))?;
        if svc.state == ServiceState::CheckedIn {
            return Err(BootstrapError::ServiceActive(name.to_string()));
        }
        svc.state = ServiceState::CheckedIn;
        svc.activation_pending = false;
        Ok(ReceiveRight {
            service: name.to_string(),
            port: svc.port,
            generation: svc.generation,
            kind: MachRight::Receive,
            queued_messages: svc.queue.drain(..).collect(),
        })
    }

    /// Drain messages queued since check-in. Only the checked-in
    /// provider may receive; a dormant service has no receiver.
    pub fn receive(&mut self, name: &str) -> Result<Vec<Vec<u8>>, BootstrapError> {
        let svc = self
            .services
            .get_mut(name)
            .ok_or_else(|| BootstrapError::UnknownService(name.to_string()))?;
        if svc.state != ServiceState::CheckedIn {
            return Err(BootstrapError::UnknownService(name.to_string()));
        }
        Ok(svc.queue.drain(..).collect())
    }

    /// Job exit or receive-right close. Default: the receive
    /// right recycles to launchd — name, port, generation, queue
    /// and client send rights all survive, and queued traffic
    /// re-arms activation. ResetAtClose: outstanding send rights
    /// die (returned as death notifications), the queue is
    /// discarded, and a fresh port replaces the old one
    /// atomically under the same name.
    pub fn job_exit(&mut self, name: &str) -> Result<ExitOutcome, BootstrapError> {
        // Allocate the replacement port before borrowing the
        // service, so reset is a single swap.
        let fresh_port = self.alloc_port();
        let svc = self
            .services
            .get_mut(name)
            .ok_or_else(|| BootstrapError::UnknownService(name.to_string()))?;
        svc.state = ServiceState::Dormant;
        if svc.options.reset_at_close {
            let mut death: Vec<u64> = svc.live_send_rights.drain().collect();
            death.sort_unstable();
            svc.port = fresh_port;
            svc.generation += 1;
            svc.queue.clear();
            svc.activation_pending = false;
            Ok(ExitOutcome {
                service: name.to_string(),
                reset: true,
                port: svc.port,
                generation: svc.generation,
                death_notifications: death,
                queued: 0,
            })
        } else {
            svc.activation_pending = !svc.queue.is_empty();
            Ok(ExitOutcome {
                service: name.to_string(),
                reset: false,
                port: svc.port,
                generation: svc.generation,
                death_notifications: Vec::new(),
                queued: svc.queue.len(),
            })
        }
    }

    /// Pending traffic on a dormant job: the on-demand launch
    /// trigger, for the spawn wiring to consume.
    pub fn activation_pending(&self, name: &str) -> bool {
        self.services
            .get(name)
            .is_some_and(|s| s.activation_pending)
    }

    /// Names with activation pending, sorted: the spawn worklist.
    pub fn pending_activations(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .services
            .iter()
            .filter(|(_, s)| s.activation_pending)
            .map(|(n, _)| n.as_str())
            .collect();
        names.sort_unstable();
        names
    }

    pub fn is_checked_in(&self, name: &str) -> bool {
        self.services
            .get(name)
            .is_some_and(|s| s.state == ServiceState::CheckedIn)
    }

    pub fn queued_len(&self, name: &str) -> Option<usize> {
        self.services.get(name).map(|s| s.queue.len())
    }

    pub fn port_of(&self, name: &str) -> Option<u32> {
        self.services.get(name).map(|s| s.port)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ns_with(name: &str, options: ServiceOptions) -> BootstrapNamespace {
        let mut ns = BootstrapNamespace::new();
        ns.register_service(name, options).unwrap();
        ns
    }

    #[test]
    fn look_up_before_spawn_queues_and_arms_activation() {
        // Name + port exist before any job: look-up succeeds,
        // first message queues and marks activation pending,
        // second message does not re-trigger.
        let mut ns = ns_with("com.example.svc", ServiceOptions::default());
        let right = ns
            .look_up(BootstrapContext::ROOT, "com.example.svc")
            .unwrap();
        assert_eq!(right.kind, MachRight::Send);
        assert!(!ns.activation_pending("com.example.svc"));

        let first = ns.send(&right, b"one".to_vec()).unwrap();
        assert_eq!(first.queued, 1);
        assert!(first.activation_pending);
        assert!(first.activation_triggered);
        assert!(ns.activation_pending("com.example.svc"));
        assert_eq!(ns.pending_activations(), vec!["com.example.svc"]);

        let second = ns.send(&right, b"two".to_vec()).unwrap();
        assert_eq!(second.queued, 2);
        assert!(second.activation_pending);
        assert!(!second.activation_triggered);
    }

    #[test]
    fn check_in_preserves_queued_messages_in_order() {
        let mut ns = ns_with("com.example.svc", ServiceOptions::default());
        let right = ns
            .look_up(BootstrapContext::ROOT, "com.example.svc")
            .unwrap();
        ns.send(&right, b"one".to_vec()).unwrap();
        ns.send(&right, b"two".to_vec()).unwrap();

        let recv = ns.check_in("com.example.svc").unwrap();
        assert_eq!(recv.kind, MachRight::Receive);
        assert_eq!(recv.port, right.port);
        assert_eq!(recv.queued_messages, vec![b"one".to_vec(), b"two".to_vec()]);
        assert!(!ns.activation_pending("com.example.svc"));
        assert!(ns.is_checked_in("com.example.svc"));

        // Traffic after check-in queues for receive(), no
        // activation re-arm while the provider is up.
        let out = ns.send(&right, b"three".to_vec()).unwrap();
        assert!(!out.activation_pending);
        assert_eq!(
            ns.receive("com.example.svc").unwrap(),
            vec![b"three".to_vec()]
        );
    }

    #[test]
    fn double_check_in_is_service_active() {
        let mut ns = ns_with("com.example.svc", ServiceOptions::default());
        ns.check_in("com.example.svc").unwrap();
        let err = ns.check_in("com.example.svc").unwrap_err();
        assert_eq!(err, BootstrapError::ServiceActive("com.example.svc".into()));
        assert_eq!(err.kern_return(), BOOTSTRAP_SERVICE_ACTIVE);
    }

    #[test]
    fn unknown_name_is_unknown_service_everywhere() {
        let mut ns = BootstrapNamespace::new();
        let err = ns
            .look_up(BootstrapContext::ROOT, "com.example.nope")
            .unwrap_err();
        assert_eq!(
            err,
            BootstrapError::UnknownService("com.example.nope".into())
        );
        assert_eq!(err.kern_return(), BOOTSTRAP_UNKNOWN_SERVICE);
        assert_eq!(
            ns.check_in("com.example.nope").unwrap_err(),
            BootstrapError::UnknownService("com.example.nope".into())
        );
        assert!(matches!(
            ns.job_exit("com.example.nope"),
            Err(BootstrapError::UnknownService(_))
        ));
    }

    #[test]
    fn recycle_after_exit_keeps_client_send_right_valid() {
        let mut ns = ns_with("com.example.svc", ServiceOptions::default());
        let right = ns
            .look_up(BootstrapContext::ROOT, "com.example.svc")
            .unwrap();
        ns.send(&right, b"one".to_vec()).unwrap();
        ns.check_in("com.example.svc").unwrap();
        // Undrained traffic at exit survives the recycle.
        ns.send(&right, b"two".to_vec()).unwrap();

        let exit = ns.job_exit("com.example.svc").unwrap();
        assert!(!exit.reset);
        assert_eq!(exit.port, right.port);
        assert_eq!(exit.generation, right.generation);
        assert!(exit.death_notifications.is_empty());
        assert_eq!(exit.queued, 1);
        assert!(ns.is_send_right_valid(&right));
        // Queued traffic re-arms activation for the next spawn.
        assert!(ns.activation_pending("com.example.svc"));

        // Same client right, no re-look-up: next message queues
        // on the same port and the new incarnation drains both.
        ns.send(&right, b"three".to_vec()).unwrap();
        let recv = ns.check_in("com.example.svc").unwrap();
        assert_eq!(recv.port, right.port);
        assert_eq!(
            recv.queued_messages,
            vec![b"two".to_vec(), b"three".to_vec()]
        );
    }

    #[test]
    fn reset_at_close_invalidates_and_recreates_atomically() {
        let mut ns = ns_with("com.example.svc", ServiceOptions::reset_at_close());
        let right = ns
            .look_up(BootstrapContext::ROOT, "com.example.svc")
            .unwrap();
        let other = ns
            .look_up(BootstrapContext::ROOT, "com.example.svc")
            .unwrap();
        ns.send(&right, b"one".to_vec()).unwrap();
        ns.check_in("com.example.svc").unwrap();
        ns.send(&right, b"two".to_vec()).unwrap();

        let exit = ns.job_exit("com.example.svc").unwrap();
        assert!(exit.reset);
        assert_ne!(exit.port, right.port);
        assert_eq!(exit.generation, right.generation + 1);
        assert_eq!(exit.queued, 0);
        // Both outstanding rights get the death notification.
        assert_eq!(exit.death_notifications, vec![right.id, other.id]);
        assert!(!ns.is_send_right_valid(&right));
        assert!(matches!(
            ns.send(&right, b"late".to_vec()),
            Err(BootstrapError::DeadName { .. })
        ));

        // Name never disappeared: fresh look-up lands on the new
        // port/generation and works.
        assert_eq!(ns.port_of("com.example.svc"), Some(exit.port));
        let fresh = ns
            .look_up(BootstrapContext::ROOT, "com.example.svc")
            .unwrap();
        assert_eq!(fresh.port, exit.port);
        assert_eq!(fresh.generation, exit.generation);
        assert!(
            ns.send(&fresh, b"again".to_vec())
                .unwrap()
                .activation_triggered
        );
    }

    #[test]
    fn hide_until_check_in_fails_look_up_then_succeeds() {
        let mut ns = ns_with("com.example.hidden", ServiceOptions::hide_until_check_in());
        // Reserved but invisible: look-up and listing fail/omit.
        assert_eq!(
            ns.look_up(BootstrapContext::ROOT, "com.example.hidden")
                .unwrap_err(),
            BootstrapError::UnknownService("com.example.hidden".into())
        );
        assert!(ns.visible_names(BootstrapContext::ROOT).is_empty());

        ns.check_in("com.example.hidden").unwrap();
        let right = ns
            .look_up(BootstrapContext::ROOT, "com.example.hidden")
            .unwrap();
        assert_eq!(
            ns.visible_names(BootstrapContext::ROOT),
            vec!["com.example.hidden"]
        );
        ns.send(&right, b"hi".to_vec()).unwrap();

        // After exit it hides again until the next check-in; the
        // already-issued send right still queues (recycle).
        ns.job_exit("com.example.hidden").unwrap();
        assert!(ns
            .look_up(BootstrapContext::ROOT, "com.example.hidden")
            .is_err());
        assert!(ns.is_send_right_valid(&right));
    }

    #[test]
    fn subset_context_cannot_see_out_of_scope_name() {
        let mut ns = BootstrapNamespace::new();
        ns.register_service("com.example.allowed", ServiceOptions::default())
            .unwrap();
        ns.register_service("com.example.secret", ServiceOptions::default())
            .unwrap();
        let subset = ns.create_subset(["com.example.allowed"]);

        assert!(ns.look_up(subset, "com.example.allowed").is_ok());
        // Out of scope reads exactly like unpublished.
        assert_eq!(
            ns.look_up(subset, "com.example.secret").unwrap_err(),
            BootstrapError::UnknownService("com.example.secret".into())
        );
        assert_eq!(ns.visible_names(subset), vec!["com.example.allowed"]);
        // Root still sees both.
        assert!(ns
            .look_up(BootstrapContext::ROOT, "com.example.secret")
            .is_ok());
        assert_eq!(
            ns.visible_names(BootstrapContext::ROOT),
            vec!["com.example.allowed", "com.example.secret"]
        );
    }

    #[test]
    fn duplicate_registration_is_name_in_use() {
        let mut ns = ns_with("com.example.svc", ServiceOptions::default());
        let err = ns
            .register_service("com.example.svc", ServiceOptions::default())
            .unwrap_err();
        assert_eq!(err, BootstrapError::NameInUse("com.example.svc".into()));
        assert_eq!(err.kern_return(), BOOTSTRAP_NAME_IN_USE);
    }
}
