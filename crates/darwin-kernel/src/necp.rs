//! NECP path-monitor core: the descriptor Network.framework path
//! monitors block on.
//!
//! Semantics (oracle: iDroid NECP monitor behavior, GPL-3.0,
//! semantics only): a monitor descriptor stays readable while any
//! registered client holds an unread path result. A wildcard copy
//! takes the next unread result from any client; a specific copy
//! takes that client's result. Every result names its client and
//! the interface the current IPv4 route uses. Route replacements
//! are observed as they publish and wake blocked readers; the
//! IPv4 route is also rechecked on a timer (`tick`), so an idle
//! monitor wakes even when the publisher has stopped publishing.
//! Results are shared across descriptor aliases (`dup`/`fork`):
//! copying through one alias clears readability on the others.
//! Close-on-exec is per descriptor and applies after spawn file
//! actions, so a `dup2` file action rescues the descriptor.
//!
//! This is the monitor core only. It owns no thread and reads no
//! host routing table: the caller publishes routes, or drives
//! `tick` with an injectable clock and route source, the way the
//! rest of the runtime drives caller-clocked services. Wiring the
//! descriptor into the guest fd table and the route source to the
//! host network state is the caller's job.

use std::net::Ipv4Addr;
use std::sync::{Arc, Condvar, Mutex};
use std::time::Duration;

/// Address family a client monitors. Only IPv4 route monitoring is
/// implemented; registering an IPv6 client is a typed refusal,
/// not a silently satisfied monitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NecpFamily {
    Ipv4,
    Ipv6,
}

/// The current IPv4 default route, as published or rechecked.
/// `None` as a route value means no default route: the path is
/// unsatisfied and results name no interface.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ipv4Route {
    pub interface: String,
    pub gateway: Option<Ipv4Addr>,
}

impl Ipv4Route {
    pub fn new(interface: impl Into<String>, gateway: Option<Ipv4Addr>) -> Self {
        Self {
            interface: interface.into(),
            gateway,
        }
    }
}

/// One client's unread path result, as copied out of the monitor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NecpPathResult {
    pub client_id: u64,
    pub client_name: String,
    /// Interface of the route this result reports, `None` when
    /// there is no IPv4 default route.
    pub interface: Option<String>,
    pub route: Option<Ipv4Route>,
    /// Publish generation that produced this result. Generations
    /// increase by one per observed route change, so a reader can
    /// tell a fresh result from one it already handled.
    pub generation: u64,
}

/// Which client's result a copy takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NecpCopySelector {
    /// Any client with an unread result, oldest registration
    /// first. This is the copy a path monitor normally makes.
    Wildcard,
    Client(u64),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NecpError {
    /// No client with this id is registered on the monitor.
    UnknownClient(u64),
    /// A client id is already registered.
    DuplicateClient(u64),
    /// Copy attempted with no unread result for the selector.
    /// The descriptor is not readable; a blocking reader waits.
    WouldBlock,
    /// The requested monitoring is not implemented.
    UnsupportedFamily(NecpFamily),
}

impl std::fmt::Display for NecpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NecpError::UnknownClient(id) => write!(f, "no NECP client {id}"),
            NecpError::DuplicateClient(id) => write!(f, "NECP client {id} already registered"),
            NecpError::WouldBlock => write!(f, "no unread NECP path result"),
            NecpError::UnsupportedFamily(family) => {
                write!(f, "NECP {family:?} monitoring not implemented")
            }
        }
    }
}

impl std::error::Error for NecpError {}

struct Client {
    id: u64,
    name: String,
    unread: Option<NecpPathResult>,
}

struct Inner {
    clients: Vec<Client>,
    route: Option<Ipv4Route>,
    generation: u64,
    /// Monotonic millisecond stamp of the last timer recheck,
    /// in the caller's clock. `None` until the first `tick`,
    /// which always rechecks.
    last_recheck_ms: Option<u64>,
    recheck_interval_ms: u64,
}

impl Inner {
    fn readable(&self) -> bool {
        self.clients.iter().any(|c| c.unread.is_some())
    }

    /// Record a route value. A changed route gives every client
    /// a fresh unread result naming that client and the route's
    /// interface, replacing any result it had not read yet (the
    /// newest path is the one a monitor must report). Returns
    /// true when the route changed.
    fn publish(&mut self, route: Option<Ipv4Route>) -> bool {
        if route == self.route {
            return false;
        }
        self.route = route;
        self.generation += 1;
        let generation = self.generation;
        let route = self.route.clone();
        for client in &mut self.clients {
            client.unread = Some(NecpPathResult {
                client_id: client.id,
                client_name: client.name.clone(),
                interface: route.as_ref().map(|r| r.interface.clone()),
                route: route.clone(),
                generation,
            });
        }
        true
    }
}

struct Shared {
    inner: Mutex<Inner>,
    /// Signalled whenever a publish makes the descriptor
    /// readable, so a blocked reader wakes on route change.
    readable_cv: Condvar,
}

/// A spawn file action applied to this descriptor, in order,
/// before close-on-exec is evaluated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NecpSpawnAction {
    /// `dup2` onto the spawn target: the surviving descriptor
    /// has close-on-exec cleared, as `dup2` clears it.
    Dup2,
    /// Explicit close in the child.
    Close,
}

/// One NECP monitor descriptor. Aliases from `dup_alias` and
/// `fork_alias` share the client registry and unread results;
/// close-on-exec is per descriptor, as `FD_CLOEXEC` is per fd.
#[derive(Clone)]
pub struct NecpDescriptor {
    shared: Arc<Shared>,
    close_on_exec: bool,
}

impl NecpDescriptor {
    /// Open a monitor with no route yet and a timer-recheck
    /// interval. Registering a client immediately gives it an
    /// unread result for the current route, so a fresh monitor
    /// is readable once, the way a path monitor reports its
    /// initial path.
    pub fn new(recheck_interval: Duration) -> Self {
        Self {
            shared: Arc::new(Shared {
                inner: Mutex::new(Inner {
                    clients: Vec::new(),
                    route: None,
                    generation: 0,
                    last_recheck_ms: None,
                    recheck_interval_ms: recheck_interval.as_millis() as u64,
                }),
                readable_cv: Condvar::new(),
            }),
            close_on_exec: false,
        }
    }

    /// `dup` alias: shares results, close-on-exec cleared.
    pub fn dup_alias(&self) -> Self {
        Self {
            shared: Arc::clone(&self.shared),
            close_on_exec: false,
        }
    }

    /// `fork` alias: shares results, close-on-exec preserved.
    pub fn fork_alias(&self) -> Self {
        self.clone()
    }

    pub fn close_on_exec(&self) -> bool {
        self.close_on_exec
    }

    pub fn set_close_on_exec(&mut self, value: bool) {
        self.close_on_exec = value;
    }

    /// Apply spawn file actions for this descriptor, then
    /// close-on-exec. Returns the descriptor as it exists in
    /// the spawned child, or `None` when it is closed there:
    /// an explicit close action closes it, a `dup2` action
    /// leaves a surviving descriptor with close-on-exec
    /// cleared, and otherwise close-on-exec decides.
    pub fn after_spawn(&self, actions: &[NecpSpawnAction]) -> Option<Self> {
        let mut surviving = self.clone();
        for action in actions {
            match action {
                NecpSpawnAction::Close => return None,
                NecpSpawnAction::Dup2 => surviving.close_on_exec = false,
            }
        }
        if surviving.close_on_exec {
            None
        } else {
            Some(surviving)
        }
    }

    pub fn register_client(
        &self,
        client_id: u64,
        name: impl Into<String>,
        family: NecpFamily,
    ) -> Result<(), NecpError> {
        if family != NecpFamily::Ipv4 {
            return Err(NecpError::UnsupportedFamily(family));
        }
        let mut inner = self.shared.inner.lock().unwrap();
        if inner.clients.iter().any(|c| c.id == client_id) {
            return Err(NecpError::DuplicateClient(client_id));
        }
        let name = name.into();
        let unread = Some(NecpPathResult {
            client_id,
            client_name: name.clone(),
            interface: inner.route.as_ref().map(|r| r.interface.clone()),
            route: inner.route.clone(),
            generation: inner.generation,
        });
        inner.clients.push(Client {
            id: client_id,
            name,
            unread,
        });
        self.shared.readable_cv.notify_all();
        Ok(())
    }

    pub fn remove_client(&self, client_id: u64) -> Result<(), NecpError> {
        let mut inner = self.shared.inner.lock().unwrap();
        let before = inner.clients.len();
        inner.clients.retain(|c| c.id != client_id);
        if inner.clients.len() == before {
            return Err(NecpError::UnknownClient(client_id));
        }
        Ok(())
    }

    pub fn client_count(&self) -> usize {
        self.shared.inner.lock().unwrap().clients.len()
    }

    /// Readable while any client holds an unread result. This
    /// is the predicate a poll/select/kqueue readiness check
    /// on the descriptor reports.
    pub fn readable(&self) -> bool {
        self.shared.inner.lock().unwrap().readable()
    }

    pub fn current_route(&self) -> Option<Ipv4Route> {
        self.shared.inner.lock().unwrap().route.clone()
    }

    pub fn generation(&self) -> u64 {
        self.shared.inner.lock().unwrap().generation
    }

    /// Observe a published route replacement. A changed route
    /// makes every client's result unread and wakes blocked
    /// readers; republishing the same route changes nothing
    /// and wakes nobody. Returns true on change.
    pub fn publish_route(&self, route: Option<Ipv4Route>) -> bool {
        let changed = {
            let mut inner = self.shared.inner.lock().unwrap();
            inner.publish(route)
        };
        if changed {
            self.shared.readable_cv.notify_all();
        }
        changed
    }

    /// Timer recheck hook. When `now_ms` (caller's monotonic
    /// clock) reaches the recheck interval since the last
    /// recheck, `source` is asked for the current IPv4 route
    /// and the answer is published as if the route publisher
    /// had sent it. This is what wakes an idle monitor after
    /// the publisher stops: the route is re-read, not assumed.
    /// Returns true when a recheck ran and found a change.
    pub fn tick(&self, now_ms: u64, source: &mut dyn FnMut() -> Option<Ipv4Route>) -> bool {
        let due = {
            let inner = self.shared.inner.lock().unwrap();
            match inner.last_recheck_ms {
                None => true,
                Some(last) => now_ms.saturating_sub(last) >= inner.recheck_interval_ms,
            }
        };
        if !due {
            return false;
        }
        let route = source();
        let changed = {
            let mut inner = self.shared.inner.lock().unwrap();
            inner.last_recheck_ms = Some(now_ms);
            inner.publish(route)
        };
        if changed {
            self.shared.readable_cv.notify_all();
        }
        changed
    }

    /// Copy one unread result out, marking that client read.
    /// Wildcard takes the oldest-registered client with an
    /// unread result; a specific selector takes only that
    /// client's. No unread result is `WouldBlock`, never a
    /// fabricated satisfied path.
    pub fn copy_result(&self, selector: NecpCopySelector) -> Result<NecpPathResult, NecpError> {
        let mut inner = self.shared.inner.lock().unwrap();
        match selector {
            NecpCopySelector::Wildcard => {
                for client in &mut inner.clients {
                    if let Some(result) = client.unread.take() {
                        return Ok(result);
                    }
                }
                Err(NecpError::WouldBlock)
            }
            NecpCopySelector::Client(id) => {
                let client = inner
                    .clients
                    .iter_mut()
                    .find(|c| c.id == id)
                    .ok_or(NecpError::UnknownClient(id))?;
                client.unread.take().ok_or(NecpError::WouldBlock)
            }
        }
    }

    /// Block until the descriptor is readable or `timeout`
    /// elapses. Returns readability. A route publish (or a
    /// timer recheck that finds a change) wakes the waiter.
    pub fn wait_readable(&self, timeout: Duration) -> bool {
        let deadline = std::time::Instant::now() + timeout;
        let mut inner = self.shared.inner.lock().unwrap();
        loop {
            if inner.readable() {
                return true;
            }
            let remaining = deadline.saturating_duration_since(std::time::Instant::now());
            if remaining.is_zero() {
                return false;
            }
            let (guard, _) = self
                .shared
                .readable_cv
                .wait_timeout(inner, remaining)
                .unwrap();
            inner = guard;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::Ipv4Addr;

    fn wifi() -> Option<Ipv4Route> {
        Some(Ipv4Route::new("en0", Some(Ipv4Addr::new(192, 168, 1, 1))))
    }

    fn cellular() -> Option<Ipv4Route> {
        Some(Ipv4Route::new("pdp_ip0", None))
    }

    fn monitor() -> NecpDescriptor {
        NecpDescriptor::new(Duration::from_millis(1000))
    }

    #[test]
    fn unread_result_makes_descriptor_readable_until_copied() {
        let fd = monitor();
        assert!(!fd.readable());
        fd.publish_route(wifi());
        // No clients: a publish alone is not readable.
        assert!(!fd.readable());
        fd.register_client(1, "path-monitor", NecpFamily::Ipv4)
            .unwrap();
        // Initial result for the current route.
        assert!(fd.readable());
        let result = fd.copy_result(NecpCopySelector::Client(1)).unwrap();
        assert_eq!(result.client_name, "path-monitor");
        assert_eq!(result.interface.as_deref(), Some("en0"));
        assert!(!fd.readable());
        assert_eq!(
            fd.copy_result(NecpCopySelector::Client(1)),
            Err(NecpError::WouldBlock)
        );
    }

    #[test]
    fn route_change_wakes_blocked_reader() {
        let fd = monitor();
        fd.register_client(1, "path-monitor", NecpFamily::Ipv4)
            .unwrap();
        fd.copy_result(NecpCopySelector::Wildcard).unwrap();
        assert!(!fd.readable());

        let waiter = fd.dup_alias();
        let handle = std::thread::spawn(move || waiter.wait_readable(Duration::from_secs(5)));
        std::thread::sleep(Duration::from_millis(50));
        assert!(fd.publish_route(wifi()));
        assert!(handle.join().unwrap());
        let result = fd.copy_result(NecpCopySelector::Wildcard).unwrap();
        assert_eq!(result.interface.as_deref(), Some("en0"));
        assert_eq!(result.generation, 1);
    }

    #[test]
    fn same_route_republish_wakes_nobody() {
        let fd = monitor();
        fd.register_client(1, "path-monitor", NecpFamily::Ipv4)
            .unwrap();
        assert!(fd.publish_route(wifi()));
        fd.copy_result(NecpCopySelector::Wildcard).unwrap();
        assert!(!fd.publish_route(wifi()));
        assert!(!fd.readable());
        assert_eq!(fd.generation(), 1);
    }

    #[test]
    fn timer_recheck_wakes_idle_monitor_with_silent_publisher() {
        let fd = monitor();
        fd.publish_route(wifi());
        fd.register_client(1, "path-monitor", NecpFamily::Ipv4)
            .unwrap();
        fd.copy_result(NecpCopySelector::Wildcard).unwrap();

        // The publisher never publishes again; the host route
        // has silently moved to cellular. Before the interval
        // the source is not even consulted.
        let calls = std::cell::Cell::new(0);
        let mut source = || {
            calls.set(calls.get() + 1);
            cellular()
        };
        assert!(fd.tick(0, &mut source)); // first tick always rechecks
        assert_eq!(calls.get(), 1);
        assert!(fd.readable());
        let result = fd.copy_result(NecpCopySelector::Wildcard).unwrap();
        assert_eq!(result.interface.as_deref(), Some("pdp_ip0"));

        // Inside the interval: no recheck, no wake.
        assert!(!fd.tick(500, &mut source));
        assert_eq!(calls.get(), 1);
        assert!(!fd.readable());

        // Interval reached but route unchanged: recheck runs,
        // nothing wakes.
        assert!(!fd.tick(1000, &mut source));
        assert_eq!(calls.get(), 2);
        assert!(!fd.readable());

        // Route disappears entirely: unsatisfied result, no
        // interface named.
        let mut gone = || None;
        assert!(fd.tick(2000, &mut gone));
        let result = fd.copy_result(NecpCopySelector::Wildcard).unwrap();
        assert_eq!(result.interface, None);
        assert_eq!(result.route, None);
    }

    #[test]
    fn wildcard_copy_takes_any_unread_client_and_names_it() {
        let fd = monitor();
        fd.register_client(7, "first", NecpFamily::Ipv4).unwrap();
        fd.register_client(9, "second", NecpFamily::Ipv4).unwrap();
        fd.publish_route(wifi());
        // Both unread; descriptor stays readable until both copy.
        let one = fd.copy_result(NecpCopySelector::Wildcard).unwrap();
        assert_eq!(one.client_id, 7);
        assert_eq!(one.client_name, "first");
        assert!(fd.readable());
        let two = fd.copy_result(NecpCopySelector::Wildcard).unwrap();
        assert_eq!(two.client_id, 9);
        assert_eq!(two.interface.as_deref(), Some("en0"));
        assert!(!fd.readable());
        assert_eq!(
            fd.copy_result(NecpCopySelector::Wildcard),
            Err(NecpError::WouldBlock)
        );
        assert_eq!(
            fd.copy_result(NecpCopySelector::Client(42)),
            Err(NecpError::UnknownClient(42))
        );
    }

    #[test]
    fn aliases_and_fork_share_unread_results() {
        let fd = monitor();
        fd.register_client(1, "path-monitor", NecpFamily::Ipv4)
            .unwrap();
        let dup = fd.dup_alias();
        let forked = fd.fork_alias();
        fd.publish_route(wifi());
        assert!(dup.readable());
        assert!(forked.readable());
        // Copying through the fork alias clears readability on
        // every alias: one shared result, not one per descriptor.
        forked.copy_result(NecpCopySelector::Wildcard).unwrap();
        assert!(!fd.readable());
        assert!(!dup.readable());
        // A publish through one alias is seen through the others.
        dup.publish_route(cellular());
        assert!(fd.readable());
        let result = fd.copy_result(NecpCopySelector::Wildcard).unwrap();
        assert_eq!(result.interface.as_deref(), Some("pdp_ip0"));
    }

    #[test]
    fn close_on_exec_applies_after_spawn_file_actions() {
        let mut fd = monitor();
        fd.register_client(1, "path-monitor", NecpFamily::Ipv4)
            .unwrap();
        fd.set_close_on_exec(true);
        // No file actions: cloexec closes it in the child.
        assert!(fd.after_spawn(&[]).is_none());
        // dup2 file action first: surviving descriptor has
        // cloexec cleared and keeps the shared results.
        let child = fd.after_spawn(&[NecpSpawnAction::Dup2]).unwrap();
        assert!(!child.close_on_exec());
        assert!(child.readable());
        // Explicit close wins over dup2 orderings that close last.
        assert!(fd
            .after_spawn(&[NecpSpawnAction::Dup2, NecpSpawnAction::Close])
            .is_none());
        // Without cloexec the descriptor survives untouched.
        fd.set_close_on_exec(false);
        assert!(fd.after_spawn(&[]).is_some());
        // dup clears cloexec, fork preserves it.
        fd.set_close_on_exec(true);
        assert!(!fd.dup_alias().close_on_exec());
        assert!(fd.fork_alias().close_on_exec());
    }

    #[test]
    fn unsupported_family_and_duplicates_are_typed_refusals() {
        let fd = monitor();
        assert_eq!(
            fd.register_client(1, "v6", NecpFamily::Ipv6),
            Err(NecpError::UnsupportedFamily(NecpFamily::Ipv6))
        );
        assert_eq!(fd.client_count(), 0);
        fd.register_client(1, "path-monitor", NecpFamily::Ipv4)
            .unwrap();
        assert_eq!(
            fd.register_client(1, "again", NecpFamily::Ipv4),
            Err(NecpError::DuplicateClient(1))
        );
        assert_eq!(fd.remove_client(42), Err(NecpError::UnknownClient(42)));
        fd.remove_client(1).unwrap();
        assert!(!fd.readable());
    }
}
