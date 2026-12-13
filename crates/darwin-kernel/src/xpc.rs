//! XPC connections, in-process only.
//!
//! Real XPC is Mach IPC between processes; there is no second
//! process here, so a connection routes its messages to a handler
//! registered for the service name in the same process. The wire
//! shape is the same as the real one — a named message with an
//! opaque payload — and a handler answers with a reply message.
//! A connection that was never opened, or was closed, cannot send.
//!
//! Services come in two shapes. Eager: `register` installs a
//! handler immediately. Advertised on-demand:
//! `register_advertised` publishes the name with a starter and
//! no handler; the name is visible (`has_service`,
//! `service_names`) without anything running, and the first
//! `connect` runs the starter once and succeeds instead of
//! failing forever. A name that was never advertised or
//! registered is `UnknownService` — an absent Mach service
//! makes real clients reconnect-spin, so advertised-but-
//! unstarted must be a state, not an absence. Connect is the
//! start trigger; lookup/names never start anything. The
//! launchd registry mirrors the same advertisement state for
//! service records (see `launchd.rs`); the two registries are
//! independent, so a service that wants both advertises in
//! both.
//!
//! First-message activation is the other trigger:
//! `lookup` reserves the name and its idle port without
//! starting anything, and `queue_message` queues to that
//! port — the first queued message starts an advertised
//! service once and is then delivered, in queue order with
//! anything queued before it. A failed start leaves the
//! message queued for the next attempt instead of losing it.

use crate::DarwinError;
use std::collections::{HashMap, VecDeque};

/// One XPC message: a name plus an opaque payload.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XpcMessage {
    pub name: String,
    pub payload: Vec<u8>,
}

impl XpcMessage {
    pub fn new(name: impl Into<String>, payload: Vec<u8>) -> Self {
        Self {
            name: name.into(),
            payload,
        }
    }

    /// A message carrying one u64, little-endian, like a reply
    /// code or a count.
    pub fn from_u64(name: impl Into<String>, value: u64) -> Self {
        Self {
            name: name.into(),
            payload: value.to_le_bytes().to_vec(),
        }
    }

    pub fn u64_payload(&self) -> Option<u64> {
        if self.payload.len() == 8 {
            Some(u64::from_le_bytes(self.payload.clone().try_into().unwrap()))
        } else {
            None
        }
    }
}

/// A handler for one service: takes a request, returns a reply.
pub type XpcHandler = Box<dyn Fn(&XpcMessage) -> Result<XpcMessage, DarwinError> + Send>;

/// Starter for an advertised on-demand service: called on the
/// first connect (and again on the first connect after a
/// stop), produces the handler that then serves until stopped.
/// Retained across starts, so it must be callable more than
/// once. Runs under the registry borrow: it must not re-enter
/// this registry.
pub type XpcStarter = Box<dyn FnMut() -> Result<XpcHandler, DarwinError> + Send>;

/// What an XPC lookup reserves: the service name and its
/// idle port, preserved across lookups and incarnations.
/// Lookup starts nothing; the first queued message does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XpcReservation {
    pub service: String,
    pub port: u32,
    pub running: bool,
    pub queued: usize,
}

/// One directory entry. Eager: handler only. Advertised:
/// starter retained, handler present only while running.
/// Either way the entry owns an idle port and the queue of
/// messages waiting for a handler.
struct ServiceEntry {
    starter: Option<XpcStarter>,
    handler: Option<XpcHandler>,
    port: u32,
    queue: VecDeque<XpcMessage>,
}

/// The service directory: service name to entry (eager handler
/// or advertised on-demand starter).
pub struct XpcRegistry {
    services: HashMap<String, ServiceEntry>,
    next_port: u32,
}

impl Default for XpcRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl XpcRegistry {
    pub fn new() -> Self {
        Self {
            services: HashMap::new(),
            // Idle ports start clear of MACH_PORT_NULL (0).
            next_port: 0x2000,
        }
    }

    fn alloc_port(&mut self) -> u32 {
        let port = self.next_port;
        self.next_port += 1;
        port
    }

    /// Register an eager handler, running immediately.
    /// Conflicts with any existing entry, eager or advertised.
    pub fn register(
        &mut self,
        service: impl Into<String>,
        handler: XpcHandler,
    ) -> Result<(), DarwinError> {
        let service = service.into();
        if self.services.contains_key(&service) {
            return Err(DarwinError::ServiceAlreadyRegistered(service));
        }
        let port = self.alloc_port();
        self.services.insert(
            service,
            ServiceEntry {
                starter: None,
                handler: Some(handler),
                port,
                queue: VecDeque::new(),
            },
        );
        Ok(())
    }

    /// Advertise an on-demand service: publish the name without
    /// starting anything. The first connect runs `starter`
    /// once; while running, further connects reuse the handler.
    /// Conflicts with any existing entry, eager or advertised.
    pub fn register_advertised(
        &mut self,
        service: impl Into<String>,
        starter: XpcStarter,
    ) -> Result<(), DarwinError> {
        let service = service.into();
        if self.services.contains_key(&service) {
            return Err(DarwinError::ServiceAlreadyRegistered(service));
        }
        let port = self.alloc_port();
        self.services.insert(
            service,
            ServiceEntry {
                starter: Some(starter),
                handler: None,
                port,
                queue: VecDeque::new(),
            },
        );
        Ok(())
    }

    /// Look a service up: reserves the name and returns its
    /// idle port, the same port across lookups and
    /// incarnations. Lookup never starts anything — the
    /// first queued message (or a connect) does. Unknown
    /// names are `UnknownService`.
    pub fn lookup(&self, service: &str) -> Result<XpcReservation, DarwinError> {
        let entry = self
            .services
            .get(service)
            .ok_or_else(|| DarwinError::UnknownService(service.to_string()))?;
        Ok(XpcReservation {
            service: service.to_string(),
            port: entry.port,
            running: entry.handler.is_some(),
            queued: entry.queue.len(),
        })
    }

    /// Messages queued on a service's idle port, waiting for
    /// a handler (after a failed start or handler error).
    pub fn queued_len(&self, service: &str) -> usize {
        self.services.get(service).map_or(0, |e| e.queue.len())
    }

    /// Queue a message to a service's idle port and deliver
    /// the queue in order, returning every reply. The
    /// message is queued first, so it is never lost: for an
    /// advertised-unstarted service this first queued
    /// message starts it once, then delivery proceeds. A
    /// starter failure is `ServiceStartFailed` with the
    /// message still queued; the next queued message (or
    /// connect) retries and delivers the backlog in order. A
    /// handler error re-queues the failed message at the
    /// front and returns the error.
    pub fn queue_message(
        &mut self,
        service: &str,
        msg: XpcMessage,
    ) -> Result<Vec<XpcMessage>, DarwinError> {
        let entry = self
            .services
            .get_mut(service)
            .ok_or_else(|| DarwinError::UnknownService(service.to_string()))?;
        entry.queue.push_back(msg);
        self.ensure_started(service)?;
        let mut replies = Vec::new();
        loop {
            let next = self
                .services
                .get_mut(service)
                .expect("entry exists")
                .queue
                .pop_front();
            let Some(next) = next else {
                return Ok(replies);
            };
            match self.dispatch(service, &next) {
                Ok(reply) => replies.push(reply),
                Err(e) => {
                    self.services
                        .get_mut(service)
                        .expect("entry exists")
                        .queue
                        .push_front(next);
                    return Err(e);
                }
            }
        }
    }

    /// Whether the name is known: eager, advertised-unstarted,
    /// or advertised-running. Advertisement is visibility, not
    /// liveness; use `is_running` for that.
    pub fn has_service(&self, service: &str) -> bool {
        self.services.contains_key(service)
    }

    /// Whether the service was advertised on-demand (has a
    /// starter), running or not.
    pub fn is_advertised(&self, service: &str) -> bool {
        self.services
            .get(service)
            .is_some_and(|e| e.starter.is_some())
    }

    /// Whether a handler is currently installed: always true
    /// for eager services, true for advertised ones only
    /// between a successful start and a stop.
    pub fn is_running(&self, service: &str) -> bool {
        self.services
            .get(service)
            .is_some_and(|e| e.handler.is_some())
    }

    /// All known names, advertised included, sorted. Listing
    /// never starts anything.
    pub fn service_names(&self) -> Vec<&str> {
        let mut names: Vec<&str> = self.services.keys().map(|s| s.as_str()).collect();
        names.sort_unstable();
        names
    }

    /// Known services, advertised-unstarted included.
    pub fn service_count(&self) -> usize {
        self.services.len()
    }

    /// Start an advertised service if it is not running; a
    /// no-op for eager and already-running services. Exactly
    /// one starter attempt per call, no internal retry: on
    /// failure the service stays advertised and unstarted, the
    /// error is `ServiceStartFailed`, and the next call (or
    /// connect) may retry. Never-advertised names are
    /// `UnknownService`.
    pub fn ensure_started(&mut self, service: &str) -> Result<(), DarwinError> {
        let entry = self
            .services
            .get_mut(service)
            .ok_or_else(|| DarwinError::UnknownService(service.to_string()))?;
        if entry.handler.is_some() {
            return Ok(());
        }
        let starter = entry
            .starter
            .as_mut()
            .expect("entry without handler is advertised");
        match starter() {
            Ok(handler) => {
                entry.handler = Some(handler);
                Ok(())
            }
            Err(e) => Err(DarwinError::ServiceStartFailed {
                service: service.to_string(),
                reason: e.to_string(),
            }),
        }
    }

    /// Stop (invalidate) an advertised service: drop its
    /// handler and re-arm the starter, so the next connect
    /// starts it again, once. Stopping an already-stopped
    /// advertised service is a no-op. Eager services have no
    /// starter to re-arm and cannot be stopped this way;
    /// unknown names are `UnknownService`. Connections opened
    /// before the stop are invalidated: their sends fail with
    /// `ConnectionClosed` until they reconnect. The idle port
    /// and any queued messages are preserved.
    pub fn stop(&mut self, service: &str) -> Result<(), DarwinError> {
        let entry = self
            .services
            .get_mut(service)
            .ok_or_else(|| DarwinError::UnknownService(service.to_string()))?;
        if entry.starter.is_none() {
            return Err(DarwinError::InvalidArgument {
                call: "xpc stop eager service",
                value: 0,
            });
        }
        entry.handler = None;
        Ok(())
    }

    fn dispatch(&self, service: &str, msg: &XpcMessage) -> Result<XpcMessage, DarwinError> {
        let entry = self
            .services
            .get(service)
            .ok_or_else(|| DarwinError::UnknownService(service.to_string()))?;
        // Advertised but not running can only be reached by a
        // connection opened before a stop: it is invalidated,
        // and send does not restart the service — reconnect
        // does.
        let handler = entry
            .handler
            .as_ref()
            .ok_or(DarwinError::ConnectionClosed)?;
        handler(msg)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum XpcConnectionState {
    Created,
    Connected,
    Closed,
}

/// One client-side XPC connection. The registry is shared by
/// reference count so the layer and the connection see the same
/// services.
pub struct XpcConnection {
    service: String,
    registry: std::rc::Rc<std::cell::RefCell<XpcRegistry>>,
    state: XpcConnectionState,
    /// Messages sent, in order, for tests to inspect.
    pub sent: Vec<XpcMessage>,
    /// Replies received, in order.
    pub replies: Vec<XpcMessage>,
}

impl XpcConnection {
    pub fn new(
        service: impl Into<String>,
        registry: std::rc::Rc<std::cell::RefCell<XpcRegistry>>,
    ) -> Self {
        Self {
            service: service.into(),
            registry,
            state: XpcConnectionState::Created,
            sent: Vec::new(),
            replies: Vec::new(),
        }
    }

    pub fn service(&self) -> &str {
        &self.service
    }

    pub fn state(&self) -> XpcConnectionState {
        self.state
    }

    /// Open the connection. Eager and already-running services
    /// connect directly; an advertised-unstarted service is
    /// started by this connect (once, however many connects
    /// follow while it runs). A starter failure is
    /// `ServiceStartFailed` and leaves this connection
    /// unconnected, free to retry; a never-advertised name is
    /// `UnknownService`.
    pub fn connect(&mut self) -> Result<(), DarwinError> {
        if self.state == XpcConnectionState::Closed {
            return Err(DarwinError::ConnectionClosed);
        }
        self.registry.borrow_mut().ensure_started(&self.service)?;
        self.state = XpcConnectionState::Connected;
        Ok(())
    }

    /// Send a message and wait for the reply. The connection must
    /// be open; a closed connection is a typed error, never a hang.
    pub fn send(&mut self, msg: &XpcMessage) -> Result<XpcMessage, DarwinError> {
        if self.state != XpcConnectionState::Connected {
            return Err(DarwinError::ConnectionClosed);
        }
        let reply = self.registry.borrow().dispatch(&self.service, msg)?;
        self.sent.push(msg.clone());
        self.replies.push(reply.clone());
        Ok(reply)
    }

    pub fn close(&mut self) {
        self.state = XpcConnectionState::Closed;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry_with_echo() -> std::rc::Rc<std::cell::RefCell<XpcRegistry>> {
        let mut registry = XpcRegistry::new();
        registry
            .register(
                "com.spyboy.echo",
                Box::new(|msg: &XpcMessage| {
                    Ok(XpcMessage::new(
                        format!("{}-reply", msg.name),
                        msg.payload.clone(),
                    ))
                }),
            )
            .unwrap();
        registry
            .register(
                "com.spyboy.adder",
                Box::new(|msg: &XpcMessage| {
                    let v = msg.u64_payload().unwrap_or(0);
                    Ok(XpcMessage::from_u64("sum", v + 21))
                }),
            )
            .unwrap();
        std::rc::Rc::new(std::cell::RefCell::new(registry))
    }

    #[test]
    fn xpc_message_round_trips_and_replies() {
        let registry = registry_with_echo();
        let mut conn = XpcConnection::new("com.spyboy.echo", registry);
        assert_eq!(conn.state(), XpcConnectionState::Created);
        conn.connect().unwrap();
        assert_eq!(conn.state(), XpcConnectionState::Connected);
        let reply = conn
            .send(&XpcMessage::new("ping", b"hello".to_vec()))
            .unwrap();
        assert_eq!(reply.name, "ping-reply");
        assert_eq!(reply.payload, b"hello");
        assert_eq!(conn.sent.len(), 1);
        assert_eq!(conn.replies.len(), 1);
    }

    #[test]
    fn xpc_handler_computes_a_reply() {
        let registry = registry_with_echo();
        let mut conn = XpcConnection::new("com.spyboy.adder", registry);
        conn.connect().unwrap();
        let reply = conn.send(&XpcMessage::from_u64("add", 21)).unwrap();
        assert_eq!(reply.u64_payload(), Some(42));
    }

    #[test]
    fn xpc_unknown_service_fails_to_connect() {
        let registry = registry_with_echo();
        let mut conn = XpcConnection::new("com.spyboy.missing", registry);
        assert!(matches!(
            conn.connect(),
            Err(DarwinError::UnknownService(_))
        ));
    }

    #[test]
    fn xpc_send_before_connect_and_after_close_fails() {
        let registry = registry_with_echo();
        let mut conn = XpcConnection::new("com.spyboy.echo", registry);
        assert!(matches!(
            conn.send(&XpcMessage::new("ping", vec![])),
            Err(DarwinError::ConnectionClosed)
        ));
        conn.connect().unwrap();
        conn.close();
        assert_eq!(conn.state(), XpcConnectionState::Closed);
        assert!(matches!(
            conn.send(&XpcMessage::new("ping", vec![])),
            Err(DarwinError::ConnectionClosed)
        ));
        assert!(matches!(conn.connect(), Err(DarwinError::ConnectionClosed)));
    }

    fn echo_starter(starts: std::sync::Arc<std::sync::atomic::AtomicU32>) -> XpcStarter {
        Box::new(move || {
            starts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            Ok(Box::new(|msg: &XpcMessage| {
                Ok(XpcMessage::new(
                    format!("{}-reply", msg.name),
                    msg.payload.clone(),
                ))
            }) as XpcHandler)
        })
    }

    #[test]
    fn probe_advertised_connect_starts_once_and_reuses() {
        // Probe gate (verify/on-demand-xpc): advertised but
        // unstarted is visible without running; first connect
        // starts it and succeeds, second connect reuses.
        let starts = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let mut registry = XpcRegistry::new();
        registry
            .register_advertised("com.spyboy.lazy", echo_starter(starts.clone()))
            .unwrap();
        assert!(registry.has_service("com.spyboy.lazy"));
        assert!(registry.is_advertised("com.spyboy.lazy"));
        assert!(!registry.is_running("com.spyboy.lazy"));
        assert_eq!(registry.service_names(), vec!["com.spyboy.lazy"]);
        assert_eq!(registry.service_count(), 1);
        assert_eq!(
            starts.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "advertisement must not start"
        );

        let registry = std::rc::Rc::new(std::cell::RefCell::new(registry));
        let mut first = XpcConnection::new("com.spyboy.lazy", registry.clone());
        first.connect().unwrap();
        assert_eq!(starts.load(std::sync::atomic::Ordering::SeqCst), 1);
        assert!(registry.borrow().is_running("com.spyboy.lazy"));
        let reply = first
            .send(&XpcMessage::new("ping", b"hi".to_vec()))
            .unwrap();
        assert_eq!(reply.name, "ping-reply");

        let mut second = XpcConnection::new("com.spyboy.lazy", registry.clone());
        second.connect().unwrap();
        assert_eq!(
            starts.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "running service must not restart"
        );
        second
            .send(&XpcMessage::new("ping", b"hi".to_vec()))
            .unwrap();
    }

    #[test]
    fn probe_advertised_starter_failure_typed_and_retried() {
        // Starter failure: typed, not marked running, exactly
        // one attempt per connect (no internal retry loop);
        // the next connect retries and can succeed.
        let attempts = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let counter = attempts.clone();
        let mut registry = XpcRegistry::new();
        registry
            .register_advertised(
                "com.spyboy.flaky",
                Box::new(move || {
                    counter.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                    if counter.load(std::sync::atomic::Ordering::SeqCst) == 1 {
                        Err(DarwinError::Persistence("not ready".to_string()))
                    } else {
                        Ok(Box::new(|msg: &XpcMessage| Ok(msg.clone())) as XpcHandler)
                    }
                }),
            )
            .unwrap();
        let registry = std::rc::Rc::new(std::cell::RefCell::new(registry));
        let mut conn = XpcConnection::new("com.spyboy.flaky", registry.clone());
        assert!(matches!(
            conn.connect(),
            Err(DarwinError::ServiceStartFailed { ref service, .. })
                if service == "com.spyboy.flaky"
        ));
        assert_eq!(
            attempts.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "one attempt per connect"
        );
        assert!(!registry.borrow().is_running("com.spyboy.flaky"));
        assert!(registry.borrow().has_service("com.spyboy.flaky"));
        assert_eq!(conn.state(), XpcConnectionState::Created);

        conn.connect().unwrap();
        assert_eq!(attempts.load(std::sync::atomic::Ordering::SeqCst), 2);
        assert!(registry.borrow().is_running("com.spyboy.flaky"));
    }

    #[test]
    fn probe_advertised_stop_rearms_lazy_start() {
        // After stop/invalidate the next connect restarts the
        // service exactly once; connections from before the
        // stop are invalidated and send does not restart it.
        let starts = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let mut registry = XpcRegistry::new();
        registry
            .register_advertised("com.spyboy.lazy", echo_starter(starts.clone()))
            .unwrap();
        let registry = std::rc::Rc::new(std::cell::RefCell::new(registry));
        let mut conn = XpcConnection::new("com.spyboy.lazy", registry.clone());
        conn.connect().unwrap();
        assert_eq!(starts.load(std::sync::atomic::Ordering::SeqCst), 1);

        registry.borrow_mut().stop("com.spyboy.lazy").unwrap();
        assert!(!registry.borrow().is_running("com.spyboy.lazy"));
        assert!(registry.borrow().has_service("com.spyboy.lazy"));
        assert!(matches!(
            conn.send(&XpcMessage::new("ping", vec![])),
            Err(DarwinError::ConnectionClosed)
        ));
        assert_eq!(
            starts.load(std::sync::atomic::Ordering::SeqCst),
            1,
            "send must not restart"
        );

        let mut next = XpcConnection::new("com.spyboy.lazy", registry.clone());
        next.connect().unwrap();
        assert_eq!(
            starts.load(std::sync::atomic::Ordering::SeqCst),
            2,
            "connect after stop restarts once"
        );
        next.send(&XpcMessage::new("ping", vec![])).unwrap();
        // Double stop is a no-op; still re-armed, not removed.
        registry.borrow_mut().stop("com.spyboy.lazy").unwrap();
        registry.borrow_mut().stop("com.spyboy.lazy").unwrap();
        let mut again = XpcConnection::new("com.spyboy.lazy", registry);
        again.connect().unwrap();
        assert_eq!(starts.load(std::sync::atomic::Ordering::SeqCst), 3);
    }

    #[test]
    fn probe_advertised_conflicts_and_unknown_still_unknown() {
        let starts = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let mut registry = XpcRegistry::new();
        registry
            .register_advertised("com.spyboy.lazy", echo_starter(starts.clone()))
            .unwrap();
        // Double advertisement and eager-over-advertised conflict.
        assert!(matches!(
            registry.register_advertised("com.spyboy.lazy", echo_starter(starts.clone())),
            Err(DarwinError::ServiceAlreadyRegistered(_))
        ));
        assert!(matches!(
            registry.register("com.spyboy.lazy", Box::new(|m| Ok(m.clone()))),
            Err(DarwinError::ServiceAlreadyRegistered(_))
        ));
        // Advertised-over-eager conflicts too.
        registry
            .register("com.spyboy.eager", Box::new(|m| Ok(m.clone())))
            .unwrap();
        assert!(matches!(
            registry.register_advertised("com.spyboy.eager", echo_starter(starts)),
            Err(DarwinError::ServiceAlreadyRegistered(_))
        ));
        // Eager services cannot be stopped; unknown stop/start
        // stay UnknownService, never a start attempt.
        assert!(matches!(
            registry.stop("com.spyboy.eager"),
            Err(DarwinError::InvalidArgument { .. })
        ));
        assert!(matches!(
            registry.stop("com.spyboy.missing"),
            Err(DarwinError::UnknownService(_))
        ));
        assert!(matches!(
            registry.ensure_started("com.spyboy.missing"),
            Err(DarwinError::UnknownService(_))
        ));
        assert!(registry.is_running("com.spyboy.eager"));
        assert!(!registry.is_advertised("com.spyboy.eager"));
    }

    #[test]
    fn xpc_double_registration_is_an_error() {
        let mut registry = XpcRegistry::new();
        registry
            .register("com.spyboy.once", Box::new(|m| Ok(m.clone())))
            .unwrap();
        assert!(matches!(
            registry.register("com.spyboy.once", Box::new(|m| Ok(m.clone()))),
            Err(DarwinError::ServiceAlreadyRegistered(_))
        ));
        assert_eq!(registry.service_count(), 1);
    }

    #[test]
    fn probe_first_queued_message_starts_once_and_delivers() {
        // Probe gate (verify/first-message-activation):
        // lookup reserves the idle port without starting; the
        // first queued message starts the service once and is
        // delivered; later messages reuse the handler. A
        // failed start keeps the message queued for retry.
        use std::sync::atomic::Ordering;
        let starts = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let mut registry = XpcRegistry::new();
        registry
            .register_advertised("com.spyboy.lazy", echo_starter(starts.clone()))
            .unwrap();
        let first = registry.lookup("com.spyboy.lazy").unwrap();
        let second = registry.lookup("com.spyboy.lazy").unwrap();
        assert_eq!(first.port, second.port, "idle port is preserved");
        assert_ne!(first.port, 0);
        assert!(!first.running);
        assert_eq!(starts.load(Ordering::SeqCst), 0, "lookup must not start");
        assert!(matches!(
            registry.lookup("com.spyboy.missing"),
            Err(DarwinError::UnknownService(_))
        ));

        let replies = registry
            .queue_message("com.spyboy.lazy", XpcMessage::new("ping", b"hi".to_vec()))
            .unwrap();
        assert_eq!(
            starts.load(Ordering::SeqCst),
            1,
            "first message starts once"
        );
        assert_eq!(replies.len(), 1);
        assert_eq!(replies[0].name, "ping-reply");
        assert_eq!(replies[0].payload, b"hi");
        assert_eq!(registry.queued_len("com.spyboy.lazy"), 0);
        assert!(registry.lookup("com.spyboy.lazy").unwrap().running);

        registry
            .queue_message("com.spyboy.lazy", XpcMessage::new("ping", vec![]))
            .unwrap();
        assert_eq!(starts.load(Ordering::SeqCst), 1, "no restart while running");

        // Failed start: message stays queued, next message
        // retries and the backlog delivers in order.
        let attempts = std::sync::Arc::new(std::sync::atomic::AtomicU32::new(0));
        let counter = attempts.clone();
        registry
            .register_advertised(
                "com.spyboy.flaky",
                Box::new(move || {
                    if counter.fetch_add(1, Ordering::SeqCst) == 0 {
                        Err(DarwinError::Persistence("not ready".to_string()))
                    } else {
                        Ok(Box::new(|msg: &XpcMessage| {
                            Ok(XpcMessage::new(
                                format!("{}-reply", msg.name),
                                msg.payload.clone(),
                            ))
                        }) as XpcHandler)
                    }
                }),
            )
            .unwrap();
        assert!(matches!(
            registry.queue_message("com.spyboy.flaky", XpcMessage::new("one", vec![]),),
            Err(DarwinError::ServiceStartFailed { .. })
        ));
        assert_eq!(registry.queued_len("com.spyboy.flaky"), 1);
        let replies = registry
            .queue_message("com.spyboy.flaky", XpcMessage::new("two", vec![]))
            .unwrap();
        assert_eq!(
            replies.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(),
            vec!["one-reply", "two-reply"],
            "queued backlog delivers in order"
        );
        assert!(matches!(
            registry.queue_message("com.spyboy.missing", XpcMessage::new("x", vec![])),
            Err(DarwinError::UnknownService(_))
        ));
    }
}
