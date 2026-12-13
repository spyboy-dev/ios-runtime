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

use crate::DarwinError;
use std::collections::HashMap;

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

/// One directory entry. Eager: handler only. Advertised:
/// starter retained, handler present only while running.
struct ServiceEntry {
    starter: Option<XpcStarter>,
    handler: Option<XpcHandler>,
}

/// The service directory: service name to entry (eager handler
/// or advertised on-demand starter).
pub struct XpcRegistry {
    services: HashMap<String, ServiceEntry>,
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
        }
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
        self.services.insert(
            service,
            ServiceEntry {
                starter: None,
                handler: Some(handler),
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
        self.services.insert(
            service,
            ServiceEntry {
                starter: Some(starter),
                handler: None,
            },
        );
        Ok(())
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
    /// `ConnectionClosed` until they reconnect.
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
}
