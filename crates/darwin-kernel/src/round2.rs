//! Darwin round 9: syscall round 4, Mach ports round 2,
//! notifyd round 2, configd round 2, sandbox round 2.
//!
//! Milestone 60. The syscall numbers here come from the round 4
//! table in `syscalls.rs`, checked against xnu-8796
//! `bsd/kern/syscalls.master`. Everything in this module is a
//! mock in the same sense as the rest of the layer: identity
//! values are the fixed test values of a single guest process,
//! sockets move bytes between in-memory peers, Mach ports and
//! notifyd/configd live in process, and sandbox rules are
//! checked against path prefixes. No host kernel call is made.

use super::sandbox::SandboxOperation;
use super::syscalls::syscall_name;
use super::{SYS_ACCEPT, SYS_BIND, SYS_CONNECT, SYS_GETEGID, SYS_GETGID, SYS_GETGROUPS, SYS_GETPPID, SYS_GETUID, SYS_GETEUID, SYS_LISTEN, SYS_SENDTO, SYS_SHUTDOWN, SYS_SOCKET, SYS_SOCKETPAIR};
use std::collections::{HashMap, VecDeque};
use std::fmt;

// ---------------------------------------------------------------
// Identity syscalls (round 4)
// ---------------------------------------------------------------

/// The guest process identity: one process, uid 501, gid 20,
/// pid 1, parent 0. These are the values `getuid`, `geteuid`,
/// `getgid`, `getegid`, `getppid`, `getpgrp`, and `getpgid`
/// return for the guest.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Identity {
    pub uid: u32,
    pub euid: u32,
    pub gid: u32,
    pub egid: u32,
    pub pid: i32,
    pub ppid: i32,
    pub pgrp: i32,
    pub groups: [u32; 3],
}

impl Default for Identity {
    fn default() -> Self {
        Self {
            uid: 501,
            euid: 501,
            gid: 20,
            egid: 20,
            pid: 1,
            ppid: 0,
            pgrp: 1,
            groups: [20, 12, 61],
        }
    }
}

impl Identity {
    pub fn new() -> Self {
        Self::default()
    }

    /// The value a syscall number returns for this identity, or
    /// None when the number is not an identity call. `getgroups`
    /// returns the group count; the groups themselves come from
    /// `groups`.
    pub fn value_for(&self, number: u32) -> Option<u64> {
        match number {
            SYS_GETUID => Some(self.uid as u64),
            SYS_GETEUID => Some(self.euid as u64),
            SYS_GETGID => Some(self.gid as u64),
            SYS_GETEGID => Some(self.egid as u64),
            SYS_GETPPID => Some(self.ppid as u64),
            81 => Some(self.pgrp as u64), // getpgrp
            151 => Some(self.pgrp as u64), // getpgid
            SYS_GETGROUPS => Some(self.groups.len() as u64),
            _ => None,
        }
    }
}

/// A log of syscall numbers dispatched through the round 4
/// table, resolved to names with `syscall_name`.
#[derive(Debug, Default)]
pub struct SyscallCallLog {
    calls: Vec<(u32, &'static str)>,
}

impl SyscallCallLog {
    pub fn new() -> Self {
        Self::default()
    }

    /// Record a call. Returns false when the number is not in
    /// the table at all; the call is still logged as unknown.
    pub fn record(&mut self, number: u32) -> bool {
        match syscall_name(number) {
            Some(name) => {
                self.calls.push((number, name));
                true
            }
            None => {
                self.calls.push((number, "<unknown>"));
                false
            }
        }
    }

    pub fn count_for(&self, number: u32) -> usize {
        self.calls.iter().filter(|(n, _)| *n == number).count()
    }

    pub fn total(&self) -> usize {
        self.calls.len()
    }

    pub fn calls(&self) -> &[(u32, &'static str)] {
        &self.calls
    }
}

// ---------------------------------------------------------------
// Sockets (round 4)
// ---------------------------------------------------------------

/// Errors from the mock socket table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SocketError {
    UnknownFd(u32),
    InvalidDomain(i32),
    InvalidType(i32),
    AlreadyBound(u32),
    AddressInUse(SocketAddress),
    AddressFamilyMismatch {
        socket_domain: i32,
        address_family: i32,
    },
    NotBound(u32),
    NotListening(u32),
    NoPeer(String),
    Closed(u32),
    ShutdownWrite(u32),
    WouldBlock,
}

impl fmt::Display for SocketError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownFd(fd) => write!(f, "unknown socket fd {fd}"),
            Self::InvalidDomain(d) => write!(f, "invalid socket domain {d}"),
            Self::InvalidType(t) => write!(f, "invalid socket type {t}"),
            Self::AlreadyBound(fd) => write!(f, "socket {fd} is already bound"),
            Self::AddressInUse(addr) => write!(f, "address {addr} is already in use"),
            Self::AddressFamilyMismatch {
                socket_domain,
                address_family,
            } => write!(
                f,
                "address family {address_family} does not match socket domain {socket_domain}"
            ),
            Self::NotBound(fd) => write!(f, "socket {fd} is not bound"),
            Self::NotListening(fd) => write!(f, "socket {fd} is not listening"),
            Self::NoPeer(addr) => write!(f, "no listener at {addr}"),
            Self::Closed(fd) => write!(f, "socket {fd} is closed"),
            Self::ShutdownWrite(fd) => write!(f, "socket {fd} shut down for writing"),
            Self::WouldBlock => write!(f, "no data available"),
        }
    }
}

impl std::error::Error for SocketError {}

/// Socket kinds the table understands: stream (1) and datagram
/// (2), the same values as SOCK_STREAM and SOCK_DGRAM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketKind {
    Stream,
    Datagram,
}

impl SocketKind {
    pub fn from_type(type_: i32) -> Result<Self, SocketError> {
        match type_ {
            1 => Ok(Self::Stream),
            2 => Ok(Self::Datagram),
            other => Err(SocketError::InvalidType(other)),
        }
    }
}

/// Darwin socket domains the table accepts: AF_UNIX, AF_INET,
/// and AF_INET6 (30 on Darwin, not the Linux value).
pub const AF_UNIX: i32 = 1;
pub const AF_INET: i32 = 2;
pub const AF_INET6: i32 = 30;

/// A typed socket address identity: family, address bytes,
/// port, and (for IPv6) scope id, preserved exactly through
/// bind, connect, and accept. Native 127.0.0.1, ::1,
/// ::ffff:127.0.0.1, and a scoped ::1 are four distinct
/// identities; none is normalized into another, so each can
/// hold its own listener on the same port at the same time.
/// The `Unix` variant carries a path, and is also where the
/// legacy string API parks addresses it cannot parse as IP, so
/// opaque names keep matching by exact string as before.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum SocketAddress {
    Unix(String),
    Inet {
        addr: [u8; 4],
        port: u16,
    },
    Inet6 {
        addr: [u8; 16],
        port: u16,
        scope_id: u32,
    },
}

impl SocketAddress {
    pub fn ipv4(addr: [u8; 4], port: u16) -> Self {
        Self::Inet { addr, port }
    }

    pub fn ipv6(addr: [u8; 16], port: u16, scope_id: u32) -> Self {
        Self::Inet6 {
            addr,
            port,
            scope_id,
        }
    }

    /// Native IPv4 loopback, 127.0.0.1.
    pub fn loopback_v4(port: u16) -> Self {
        Self::ipv4([127, 0, 0, 1], port)
    }

    /// Native IPv6 loopback, ::1, unscoped.
    pub fn loopback_v6(port: u16) -> Self {
        let mut addr = [0u8; 16];
        addr[15] = 1;
        Self::ipv6(addr, port, 0)
    }

    /// IPv6 loopback with a scope id, ::1%scope_id. Distinct
    /// from the unscoped ::1 and from any other scope.
    pub fn scoped_loopback_v6(port: u16, scope_id: u32) -> Self {
        let mut addr = [0u8; 16];
        addr[15] = 1;
        Self::ipv6(addr, port, scope_id)
    }

    /// IPv4-mapped IPv6 loopback, ::ffff:127.0.0.1. Distinct
    /// from native 127.0.0.1 and from ::1.
    pub fn mapped_loopback_v4(port: u16) -> Self {
        let mut addr = [0u8; 16];
        addr[10] = 0xff;
        addr[11] = 0xff;
        addr[12..].copy_from_slice(&[127, 0, 0, 1]);
        Self::ipv6(addr, port, 0)
    }

    pub fn family(&self) -> i32 {
        match self {
            Self::Unix(_) => AF_UNIX,
            Self::Inet { .. } => AF_INET,
            Self::Inet6 { .. } => AF_INET6,
        }
    }

    pub fn port(&self) -> u16 {
        match self {
            Self::Unix(_) => 0,
            Self::Inet { port, .. } | Self::Inet6 { port, .. } => *port,
        }
    }

    /// The sin6_scope_id; 0 for non-IPv6 and unscoped IPv6.
    pub fn scope_id(&self) -> u32 {
        match self {
            Self::Inet6 { scope_id, .. } => *scope_id,
            _ => 0,
        }
    }

    /// Raw address bytes: 4 for IPv4, 16 for IPv6, the path
    /// bytes for Unix.
    pub fn addr_bytes(&self) -> &[u8] {
        match self {
            Self::Unix(path) => path.as_bytes(),
            Self::Inet { addr, .. } => addr,
            Self::Inet6 { addr, .. } => addr,
        }
    }

    /// Parse the legacy string form: "127.0.0.1:8080",
    /// "[::1]:8080", "[::ffff:127.0.0.1]:8080",
    /// "[::1%7]:8080" (scoped), a bare IP with port 0, or
    /// anything else as an opaque Unix-style name. Parsing
    /// never folds one identity into another: the mapped and
    /// scoped forms keep their bytes and scope.
    pub fn parse(text: &str) -> Self {
        use std::net::{Ipv4Addr, Ipv6Addr};
        use std::str::FromStr;
        if let Some(rest) = text.strip_prefix('[') {
            if let Some((host, tail)) = rest.split_once(']') {
                if let Some(port) = tail.strip_prefix(':').and_then(|p| p.parse::<u16>().ok()) {
                    let (host, scope_id) = split_scope(host);
                    if let Ok(addr) = Ipv6Addr::from_str(host) {
                        return Self::ipv6(addr.octets(), port, scope_id);
                    }
                }
            }
            return Self::Unix(text.to_string());
        }
        if let Some((host, port)) = text.rsplit_once(':') {
            if let (Ok(addr), Ok(port)) = (Ipv4Addr::from_str(host), port.parse::<u16>()) {
                return Self::ipv4(addr.octets(), port);
            }
        }
        if let Ok(addr) = Ipv4Addr::from_str(text) {
            return Self::ipv4(addr.octets(), 0);
        }
        let (host, scope_id) = split_scope(text);
        if let Ok(addr) = Ipv6Addr::from_str(host) {
            return Self::ipv6(addr.octets(), 0, scope_id);
        }
        Self::Unix(text.to_string())
    }

    /// Flat encoding for snapshot persistence: family, port,
    /// and scope as little-endian integers, then the address
    /// bytes (path bytes for Unix). `decode` is its inverse
    /// and rejects truncated or family-inconsistent input.
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(10 + self.addr_bytes().len());
        out.extend_from_slice(&self.family().to_le_bytes());
        out.extend_from_slice(&self.port().to_le_bytes());
        out.extend_from_slice(&self.scope_id().to_le_bytes());
        out.extend_from_slice(self.addr_bytes());
        out
    }

    pub fn decode(bytes: &[u8]) -> Option<Self> {
        if bytes.len() < 10 {
            return None;
        }
        let family = i32::from_le_bytes(bytes[0..4].try_into().ok()?);
        let port = u16::from_le_bytes(bytes[4..6].try_into().ok()?);
        let scope_id = u32::from_le_bytes(bytes[6..10].try_into().ok()?);
        let addr = &bytes[10..];
        match family {
            AF_UNIX => {
                if port != 0 || scope_id != 0 {
                    return None;
                }
                Some(Self::Unix(String::from_utf8(addr.to_vec()).ok()?))
            }
            AF_INET => {
                if scope_id != 0 {
                    return None;
                }
                Some(Self::ipv4(addr.try_into().ok()?, port))
            }
            AF_INET6 => Some(Self::ipv6(addr.try_into().ok()?, port, scope_id)),
            _ => None,
        }
    }
}

fn split_scope(host: &str) -> (&str, u32) {
    match host.rsplit_once('%') {
        Some((addr, scope)) => match scope.parse::<u32>() {
            Ok(scope_id) => (addr, scope_id),
            Err(_) => (host, 0),
        },
        None => (host, 0),
    }
}

impl fmt::Display for SocketAddress {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use std::net::{Ipv4Addr, Ipv6Addr};
        match self {
            Self::Unix(path) => write!(f, "{path}"),
            Self::Inet { addr, port } => {
                write!(f, "{}:{port}", Ipv4Addr::from(*addr))
            }
            Self::Inet6 {
                addr,
                port,
                scope_id,
            } => {
                if *scope_id == 0 {
                    write!(f, "[{}]:{port}", Ipv6Addr::from(*addr))
                } else {
                    write!(f, "[{}%{scope_id}]:{port}", Ipv6Addr::from(*addr))
                }
            }
        }
    }
}

fn check_family(socket_domain: i32, addr: &SocketAddress) -> Result<(), SocketError> {
    if addr.family() == socket_domain {
        Ok(())
    } else {
        Err(SocketError::AddressFamilyMismatch {
            socket_domain,
            address_family: addr.family(),
        })
    }
}

#[derive(Debug)]
struct MockSocket {
    domain: i32,
    kind: SocketKind,
    bound: Option<SocketAddress>,
    listening: bool,
    peer: Option<u32>,
    /// The identity this socket connected to, for clients.
    remote: Option<SocketAddress>,
    /// The identity the accepted connection arrived on, set
    /// on the peer when a listener accepts it.
    arrived_on: Option<SocketAddress>,
    pending: VecDeque<(u32, SocketAddress)>,
    recv_queue: VecDeque<Vec<u8>>,
    closed: bool,
    write_shutdown: bool,
}

/// An in-memory socket table. `socket` hands out fds starting
/// at 100 so they never collide with the guest fd table.
/// `socketpair` returns two connected stream sockets.
/// `connect` pairs a socket with the listener bound to the
/// exact same `SocketAddress` identity (family, bytes, port,
/// scope); distinct identities never cross, so native,
/// mapped, and scoped loopback listeners coexist on one port.
/// `send` on one side lands in the peer's receive queue, so a
/// round trip is exact bytes, in order. The string `bind` and
/// `connect` are wrappers that parse into an identity first.
#[derive(Debug, Default)]
pub struct SocketTable {
    sockets: HashMap<u32, MockSocket>,
    next_fd: u32,
}

impl SocketTable {
    pub fn new() -> Self {
        Self {
            sockets: HashMap::new(),
            next_fd: 100,
        }
    }

    pub fn socket(&mut self, domain: i32, type_: i32) -> Result<u32, SocketError> {
        if domain != AF_UNIX && domain != AF_INET && domain != AF_INET6 {
            return Err(SocketError::InvalidDomain(domain));
        }
        let kind = SocketKind::from_type(type_)?;
        let fd = self.next_fd;
        self.next_fd += 1;
        self.sockets.insert(
            fd,
            MockSocket {
                domain,
                kind,
                bound: None,
                listening: false,
                peer: None,
                remote: None,
                arrived_on: None,
                pending: VecDeque::new(),
                recv_queue: VecDeque::new(),
                closed: false,
                write_shutdown: false,
            },
        );
        Ok(fd)
    }

    pub fn socketpair(&mut self) -> Result<(u32, u32), SocketError> {
        let a = self.socket(1, 1)?;
        let b = self.socket(1, 1)?;
        self.sockets.get_mut(&a).unwrap().peer = Some(b);
        self.sockets.get_mut(&b).unwrap().peer = Some(a);
        Ok((a, b))
    }

    fn get(&self, fd: u32) -> Result<&MockSocket, SocketError> {
        self.sockets.get(&fd).ok_or(SocketError::UnknownFd(fd))
    }

    /// Bind to a typed identity. The same identity and port
    /// already bound by another live socket is refused with
    /// `AddressInUse`; a distinct identity on the same port
    /// (native vs mapped vs scoped loopback) binds fine.
    pub fn bind_addr(&mut self, fd: u32, addr: SocketAddress) -> Result<(), SocketError> {
        self.bind_identity(fd, addr, true)
    }

    fn bind_identity(
        &mut self,
        fd: u32,
        addr: SocketAddress,
        enforce_family: bool,
    ) -> Result<(), SocketError> {
        let sock = self.get(fd)?;
        if sock.closed {
            return Err(SocketError::Closed(fd));
        }
        if sock.bound.is_some() {
            return Err(SocketError::AlreadyBound(fd));
        }
        if enforce_family {
            check_family(sock.domain, &addr)?;
        }
        if self
            .sockets
            .iter()
            .any(|(other, s)| *other != fd && !s.closed && s.bound.as_ref() == Some(&addr))
        {
            return Err(SocketError::AddressInUse(addr));
        }
        self.sockets.get_mut(&fd).unwrap().bound = Some(addr);
        Ok(())
    }

    /// Legacy string bind: parses into an identity (see
    /// `SocketAddress::parse`) and binds that. An opaque name
    /// on a non-Unix socket keeps its old exact-string
    /// behavior instead of failing the family check.
    pub fn bind(&mut self, fd: u32, addr: &str) -> Result<(), SocketError> {
        let parsed = SocketAddress::parse(addr);
        let enforce_family = !matches!(parsed, SocketAddress::Unix(_));
        self.bind_identity(fd, parsed, enforce_family)
    }

    pub fn listen(&mut self, fd: u32, _backlog: i32) -> Result<(), SocketError> {
        let sock = self.sockets.get_mut(&fd).ok_or(SocketError::UnknownFd(fd))?;
        if sock.closed {
            return Err(SocketError::Closed(fd));
        }
        if sock.bound.is_none() {
            return Err(SocketError::NotBound(fd));
        }
        sock.listening = true;
        Ok(())
    }

    /// Connect to the listener bound to exactly this identity.
    /// A listener on a distinct identity (mapped vs native,
    /// scoped vs unscoped) is not reached. The listener gets
    /// the new socket in its pending queue with the identity
    /// it arrived on; `accept` returns it.
    pub fn connect_addr(&mut self, fd: u32, addr: SocketAddress) -> Result<(), SocketError> {
        self.connect_identity(fd, addr.clone(), true)
            .map_err(|e| match e {
                SocketError::NoPeer(_) => SocketError::NoPeer(addr.to_string()),
                other => other,
            })
    }

    /// Legacy string connect: parses into an identity and
    /// connects to that, keeping the caller's exact string in
    /// the `NoPeer` error.
    pub fn connect(&mut self, fd: u32, addr: &str) -> Result<(), SocketError> {
        let parsed = SocketAddress::parse(addr);
        let enforce_family = !matches!(parsed, SocketAddress::Unix(_));
        self.connect_identity(fd, parsed, enforce_family)
            .map_err(|e| match e {
                SocketError::NoPeer(_) => SocketError::NoPeer(addr.to_string()),
                other => other,
            })
    }

    fn connect_identity(
        &mut self,
        fd: u32,
        addr: SocketAddress,
        enforce_family: bool,
    ) -> Result<(), SocketError> {
        let sock = self.get(fd)?;
        if sock.closed {
            return Err(SocketError::Closed(fd));
        }
        if sock.peer.is_some() {
            return Ok(());
        }
        if enforce_family {
            check_family(sock.domain, &addr)?;
        }
        let listener = self
            .sockets
            .iter()
            .find(|(_, s)| s.listening && !s.closed && s.bound.as_ref() == Some(&addr))
            .map(|(fd, _)| *fd)
            .ok_or_else(|| SocketError::NoPeer(addr.to_string()))?;
        let client = self.sockets.get_mut(&fd).unwrap();
        client.peer = Some(listener);
        client.remote = Some(addr.clone());
        self.sockets
            .get_mut(&listener)
            .unwrap()
            .pending
            .push_back((fd, addr));
        Ok(())
    }

    /// Take the next pending connection from a listening socket.
    /// The returned fd is the peer's fd; both sides are paired.
    pub fn accept(&mut self, fd: u32) -> Result<u32, SocketError> {
        Ok(self.accept_with_address(fd)?.0)
    }

    /// Like `accept`, and also reports the identity the
    /// connection arrived on: the exact bound identity of the
    /// listener it connected to, scope and mapped form intact.
    /// The same identity is kept on the peer for `arrived_on`.
    pub fn accept_with_address(&mut self, fd: u32) -> Result<(u32, SocketAddress), SocketError> {
        let sock = self.get(fd)?;
        if sock.closed {
            return Err(SocketError::Closed(fd));
        }
        if !sock.listening {
            return Err(SocketError::NotListening(fd));
        }
        match self.sockets.get_mut(&fd).unwrap().pending.pop_front() {
            Some((peer, arrived)) => {
                if let Some(peer_sock) = self.sockets.get_mut(&peer) {
                    peer_sock.arrived_on = Some(arrived.clone());
                }
                Ok((peer, arrived))
            }
            None => Err(SocketError::WouldBlock),
        }
    }

    pub fn send(&mut self, fd: u32, data: &[u8]) -> Result<usize, SocketError> {
        let sock = self.get(fd)?;
        if sock.closed {
            return Err(SocketError::Closed(fd));
        }
        if sock.write_shutdown {
            return Err(SocketError::ShutdownWrite(fd));
        }
        let peer = sock.peer.ok_or(SocketError::NoPeer(String::new()))?;
        let peer_sock = self.sockets.get_mut(&peer).ok_or(SocketError::UnknownFd(peer))?;
        if peer_sock.closed {
            return Err(SocketError::Closed(peer));
        }
        peer_sock.recv_queue.push_back(data.to_vec());
        Ok(data.len())
    }

    /// Receive up to `max` bytes. Returns None when the queue
    /// is empty instead of blocking.
    pub fn recv(&mut self, fd: u32, max: usize) -> Result<Option<Vec<u8>>, SocketError> {
        let sock = self.sockets.get_mut(&fd).ok_or(SocketError::UnknownFd(fd))?;
        if sock.closed {
            return Err(SocketError::Closed(fd));
        }
        match sock.recv_queue.pop_front() {
            Some(mut bytes) => {
                if bytes.len() > max {
                    let rest = bytes.split_off(max);
                    sock.recv_queue.push_front(rest);
                }
                Ok(Some(bytes))
            }
            None => Ok(None),
        }
    }

    /// `how`: 0 read, 1 write, 2 both. Only write shutdown is
    /// tracked; a read shutdown is recorded as closed.
    pub fn shutdown(&mut self, fd: u32, how: i32) -> Result<(), SocketError> {
        let sock = self.sockets.get_mut(&fd).ok_or(SocketError::UnknownFd(fd))?;
        if sock.closed {
            return Err(SocketError::Closed(fd));
        }
        match how {
            1 => sock.write_shutdown = true,
            0 | 2 => sock.closed = true,
            _ => return Err(SocketError::InvalidType(how)),
        }
        Ok(())
    }

    pub fn close(&mut self, fd: u32) -> Result<(), SocketError> {
        let sock = self.sockets.get_mut(&fd).ok_or(SocketError::UnknownFd(fd))?;
        sock.closed = true;
        Ok(())
    }

    pub fn is_listening(&self, fd: u32) -> bool {
        self.sockets.get(&fd).map(|s| s.listening).unwrap_or(false)
    }

    pub fn kind_of(&self, fd: u32) -> Option<SocketKind> {
        self.sockets.get(&fd).map(|s| s.kind)
    }

    pub fn domain_of(&self, fd: u32) -> Option<i32> {
        self.sockets.get(&fd).map(|s| s.domain)
    }

    /// The identity this socket is bound to, if any.
    pub fn bound_address(&self, fd: u32) -> Option<&SocketAddress> {
        self.sockets.get(&fd).and_then(|s| s.bound.as_ref())
    }

    /// The identity this socket connected to, if any.
    pub fn remote_address(&self, fd: u32) -> Option<&SocketAddress> {
        self.sockets.get(&fd).and_then(|s| s.remote.as_ref())
    }

    /// The identity an accepted connection arrived on, once a
    /// listener has accepted this socket.
    pub fn arrived_on(&self, fd: u32) -> Option<&SocketAddress> {
        self.sockets.get(&fd).and_then(|s| s.arrived_on.as_ref())
    }

    pub fn peer_of(&self, fd: u32) -> Option<u32> {
        self.sockets.get(&fd).and_then(|s| s.peer)
    }

    pub fn socket_count(&self) -> usize {
        self.sockets.len()
    }

    /// The syscall numbers this table implements, for the
    /// integration test.
    pub fn syscall_numbers() -> &'static [u32] {
        &[
            SYS_SOCKET,
            SYS_CONNECT,
            SYS_BIND,
            SYS_LISTEN,
            SYS_ACCEPT,
            SYS_SENDTO,
            SYS_SHUTDOWN,
            SYS_SOCKETPAIR,
        ]
    }
}

// ---------------------------------------------------------------
// Mach ports round 2
// ---------------------------------------------------------------

/// One message carried by a send-once right.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MachMessage2 {
    pub id: u64,
    pub seq: u64,
    pub payload: Vec<u8>,
}

/// Mach port bookkeeping round 2: send-once rights that deliver
/// exactly one message and then die, dead-name notifications
/// for destroyed ports, and a sequence counter shared by all
/// messages. The queue holds at most 64 messages.
#[derive(Debug, Default)]
pub struct MachPortRound2 {
    send_once: HashMap<u32, bool>,
    dead_names: Vec<u32>,
    queue: VecDeque<MachMessage2>,
    sequence: u64,
    next_id: u64,
}

impl MachPortRound2 {
    pub fn new() -> Self {
        Self::default()
    }

    /// Register a send-once right on a port. Sending through it
    /// once consumes it.
    pub fn register_send_once(&mut self, port: u32) {
        self.send_once.insert(port, false);
    }

    pub fn is_send_once(&self, port: u32) -> bool {
        self.send_once.contains_key(&port)
    }

    pub fn send_once_used(&self, port: u32) -> Option<bool> {
        self.send_once.get(&port).copied()
    }

    /// Send one message through a send-once right. The second
    /// send on the same right fails and the right is dead.
    pub fn send_once(&mut self, port: u32, payload: &[u8]) -> Result<u64, String> {
        let used = self
            .send_once
            .get(&port)
            .copied()
            .ok_or_else(|| format!("port {port} has no send-once right"))?;
        if used {
            return Err(format!("send-once right on port {port} is already used"));
        }
        if self.queue.len() >= 64 {
            return Err("message queue is full".to_string());
        }
        self.send_once.insert(port, true);
        self.sequence += 1;
        self.next_id += 1;
        let id = self.next_id;
        self.queue.push_back(MachMessage2 {
            id,
            seq: self.sequence,
            payload: payload.to_vec(),
        });
        Ok(id)
    }

    /// Destroy a port: watchers get a dead-name notification and
    /// any send-once right on it is gone.
    pub fn destroy_port(&mut self, port: u32) {
        self.send_once.remove(&port);
        if !self.dead_names.contains(&port) {
            self.dead_names.push(port);
        }
    }

    pub fn dead_names(&self) -> &[u32] {
        &self.dead_names
    }

    pub fn queued(&self) -> usize {
        self.queue.len()
    }

    pub fn drain(&mut self) -> Vec<MachMessage2> {
        self.queue.drain(..).collect()
    }

    pub fn sequence(&self) -> u64 {
        self.sequence
    }
}

// ---------------------------------------------------------------
// notifyd round 2
// ---------------------------------------------------------------

/// notifyd state round 2: named u64 state values with check-in
/// tokens. `notify_check` reports the current state and whether
/// it changed since the token last checked, which is how a
/// client learns a notification fired without polling the
/// value itself.
#[derive(Debug, Default)]
pub struct NotifyState {
    states: HashMap<String, u64>,
    generations: HashMap<String, u64>,
    tokens: HashMap<u64, (String, u64)>,
    next_token: u64,
}

impl NotifyState {
    pub fn new() -> Self {
        Self::default()
    }

    /// Check in for a name. Returns a token the caller uses to
    /// poll with `check`.
    pub fn check_in(&mut self, name: &str) -> u64 {
        self.next_token += 1;
        let token = self.next_token;
        let generation = *self.generations.get(name).unwrap_or(&0);
        self.tokens.insert(token, (name.to_string(), generation));
        token
    }

    pub fn set_state(&mut self, name: &str, state: u64) {
        self.states.insert(name.to_string(), state);
        *self.generations.entry(name.to_string()).or_insert(0) += 1;
    }

    pub fn get_state(&self, name: &str) -> u64 {
        *self.states.get(name).unwrap_or(&0)
    }

    /// Returns (state, changed) for a token, or None for an
    /// unknown token. A successful check records the current
    /// generation, so a second check reports unchanged.
    pub fn check(&mut self, token: u64) -> Option<(u64, bool)> {
        let (name, seen) = self.tokens.get(&token)?.clone();
        let generation = *self.generations.get(&name).unwrap_or(&0);
        let state = self.get_state(&name);
        let changed = generation != seen;
        self.tokens.insert(token, (name, generation));
        Some((state, changed))
    }

    pub fn token_count(&self) -> usize {
        self.tokens.len()
    }
}

// ---------------------------------------------------------------
// configd round 2
// ---------------------------------------------------------------

/// A dynamic store in the shape of SCDynamicStore: keys hold
/// string values, and watchers register a pattern (an exact key
/// or a prefix ending in `*`) and drain the keys that changed
/// since their last drain.
#[derive(Debug, Default)]
pub struct DynamicStore {
    values: HashMap<String, String>,
    watchers: HashMap<u64, String>,
    pending: HashMap<u64, Vec<String>>,
    next_watcher: u64,
}

impl DynamicStore {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.values.insert(key.to_string(), value.to_string());
        for (id, pattern) in &self.watchers {
            if pattern_matches(pattern, key) {
                self.pending.entry(*id).or_default().push(key.to_string());
            }
        }
    }

    pub fn get(&self, key: &str) -> Option<&str> {
        self.values.get(key).map(String::as_str)
    }

    pub fn remove(&mut self, key: &str) -> bool {
        let removed = self.values.remove(key).is_some();
        if removed {
            for (id, pattern) in &self.watchers {
                if pattern_matches(pattern, key) {
                    self.pending.entry(*id).or_default().push(key.to_string());
                }
            }
        }
        removed
    }

    pub fn watch(&mut self, pattern: &str) -> u64 {
        self.next_watcher += 1;
        let id = self.next_watcher;
        self.watchers.insert(id, pattern.to_string());
        id
    }

    pub fn drain_changes(&mut self, watcher: u64) -> Vec<String> {
        self.pending.remove(&watcher).unwrap_or_default()
    }

    pub fn key_count(&self) -> usize {
        self.values.len()
    }
}

fn pattern_matches(pattern: &str, key: &str) -> bool {
    match pattern.strip_suffix('*') {
        Some(prefix) => key.starts_with(prefix),
        None => pattern == key,
    }
}

// ---------------------------------------------------------------
// Sandbox round 2
// ---------------------------------------------------------------

/// One path rule: an operation on paths under `prefix` is
/// allowed or denied.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PathRule {
    pub prefix: String,
    pub operation: SandboxOperation,
    pub allow: bool,
}

impl PathRule {
    pub fn new(prefix: &str, operation: SandboxOperation, allow: bool) -> Self {
        Self {
            prefix: prefix.to_string(),
            operation,
            allow,
        }
    }
}

/// A sandbox profile made of path rules. The longest matching
/// prefix wins; with no matching rule the operation is denied.
/// This is the path-level check the M40 profile check does not
/// do: the profile says which operations exist, these rules say
/// where they may run.
#[derive(Debug, Default)]
pub struct SandboxProfile2 {
    rules: Vec<PathRule>,
}

impl SandboxProfile2 {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_rule(&mut self, rule: PathRule) {
        self.rules.push(rule);
    }

    pub fn check_path(&self, path: &str, operation: SandboxOperation) -> bool {
        let mut best: Option<&PathRule> = None;
        for rule in &self.rules {
            if rule.operation != operation {
                continue;
            }
            if !path.starts_with(&rule.prefix) {
                continue;
            }
            let longer = match best {
                None => true,
                Some(b) => rule.prefix.len() > b.prefix.len(),
            };
            if longer {
                best = Some(rule);
            }
        }
        best.map(|r| r.allow).unwrap_or(false)
    }

    pub fn rule_count(&self) -> usize {
        self.rules.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::syscalls::SYSCALL_TABLE;

    #[test]
    fn syscall_table_sorted_and_round4_names_present() {
        let mut prev = 0u32;
        for (n, _) in SYSCALL_TABLE {
            assert!(*n > prev, "table out of order at {n}");
            prev = *n;
        }
        for (n, name) in [
            (2, "fork"),
            (24, "getuid"),
            (47, "getgid"),
            (79, "getgroups"),
            (97, "socket"),
            (104, "bind"),
            (135, "socketpair"),
            (153, "pread"),
        ] {
            assert_eq!(syscall_name(n), Some(name));
        }
        assert_eq!(syscall_name(9999), None);
    }

    #[test]
    fn identity_values_for_round4_numbers() {
        let id = Identity::new();
        assert_eq!(id.value_for(SYS_GETUID), Some(501));
        assert_eq!(id.value_for(SYS_GETEUID), Some(501));
        assert_eq!(id.value_for(SYS_GETGID), Some(20));
        assert_eq!(id.value_for(SYS_GETEGID), Some(20));
        assert_eq!(id.value_for(SYS_GETPPID), Some(0));
        assert_eq!(id.value_for(SYS_GETGROUPS), Some(3));
        assert_eq!(id.groups, [20, 12, 61]);
        assert_eq!(id.value_for(9999), None);
    }

    #[test]
    fn syscall_call_log_counts_by_number() {
        let mut log = SyscallCallLog::new();
        assert!(log.record(SYS_GETUID));
        assert!(log.record(SYS_GETUID));
        assert!(log.record(SYS_SOCKET));
        assert!(!log.record(9999));
        assert_eq!(log.count_for(SYS_GETUID), 2);
        assert_eq!(log.count_for(SYS_SOCKET), 1);
        assert_eq!(log.total(), 4);
        assert_eq!(log.calls()[0], (SYS_GETUID, "getuid"));
    }

    #[test]
    fn socketpair_round_trips_bytes_in_order() {
        let mut table = SocketTable::new();
        let (a, b) = table.socketpair().unwrap();
        assert_eq!(table.send(a, b"hello").unwrap(), 5);
        assert_eq!(table.send(a, b"world").unwrap(), 5);
        assert_eq!(table.recv(b, 64).unwrap(), Some(b"hello".to_vec()));
        assert_eq!(table.recv(b, 64).unwrap(), Some(b"world".to_vec()));
        assert_eq!(table.recv(b, 64).unwrap(), None);
        // Partial reads keep the remainder queued.
        table.send(b, b"abcdefgh").unwrap();
        assert_eq!(table.recv(a, 3).unwrap(), Some(b"abc".to_vec()));
        assert_eq!(table.recv(a, 64).unwrap(), Some(b"defgh".to_vec()));
    }

    #[test]
    fn socket_connect_accept_pairs_listener_and_peer() {
        let mut table = SocketTable::new();
        let listener = table.socket(2, 1).unwrap();
        table.bind(listener, "127.0.0.1:8080").unwrap();
        table.listen(listener, 5).unwrap();
        assert!(table.is_listening(listener));
        let client = table.socket(2, 1).unwrap();
        table.connect(client, "127.0.0.1:8080").unwrap();
        let accepted = table.accept(listener).unwrap();
        assert_eq!(accepted, client);
        assert_eq!(table.peer_of(client), Some(listener));
        table.send(client, b"ping").unwrap();
        assert_eq!(table.recv(listener, 64).unwrap(), Some(b"ping".to_vec()));
        assert_eq!(table.accept(listener), Err(SocketError::WouldBlock));
    }

    #[test]
    fn socket_errors_are_typed() {
        let mut table = SocketTable::new();
        assert_eq!(table.socket(9, 1), Err(SocketError::InvalidDomain(9)));
        assert_eq!(table.socket(2, 3), Err(SocketError::InvalidType(3)));
        let fd = table.socket(2, 1).unwrap();
        assert_eq!(table.kind_of(fd), Some(SocketKind::Stream));
        let dgram = table.socket(2, 2).unwrap();
        assert_eq!(table.kind_of(dgram), Some(SocketKind::Datagram));
        assert_eq!(table.kind_of(9999), None);
        assert_eq!(table.listen(fd, 5), Err(SocketError::NotBound(fd)));
        assert_eq!(
            table.connect(fd, "127.0.0.1:1"),
            Err(SocketError::NoPeer("127.0.0.1:1".to_string()))
        );
        table.close(fd).unwrap();
        assert_eq!(table.send(fd, b"x"), Err(SocketError::Closed(fd)));
    }

    #[test]
    fn loopback_identities_hold_simultaneous_listeners() {
        // Native, ::1, mapped, and scoped loopback on one port:
        // four distinct identities, four live listeners.
        let identities = [
            (AF_INET, SocketAddress::loopback_v4(8080)),
            (AF_INET6, SocketAddress::loopback_v6(8080)),
            (AF_INET6, SocketAddress::mapped_loopback_v4(8080)),
            (AF_INET6, SocketAddress::scoped_loopback_v6(8080, 7)),
        ];
        for (i, (_, a)) in identities.iter().enumerate() {
            for (_, b) in &identities[i + 1..] {
                assert_ne!(a, b);
            }
        }
        let mut table = SocketTable::new();
        let mut listeners = Vec::new();
        for (domain, addr) in &identities {
            let listener = table.socket(*domain, 1).unwrap();
            assert_eq!(table.domain_of(listener), Some(*domain));
            table.bind_addr(listener, addr.clone()).unwrap();
            table.listen(listener, 5).unwrap();
            assert_eq!(table.bound_address(listener), Some(addr));
            listeners.push(listener);
        }
        // Connect to each identity: only its own listener gets
        // the connection, and accept reports that identity.
        for (i, (domain, addr)) in identities.iter().enumerate() {
            let client = table.socket(*domain, 1).unwrap();
            table.connect_addr(client, addr.clone()).unwrap();
            assert_eq!(table.remote_address(client), Some(addr));
            assert_eq!(table.peer_of(client), Some(listeners[i]));
            let (accepted, arrived) = table.accept_with_address(listeners[i]).unwrap();
            assert_eq!(accepted, client);
            assert_eq!(&arrived, addr);
            assert_eq!(table.arrived_on(client), Some(addr));
            table.send(client, &[i as u8]).unwrap();
            assert_eq!(table.recv(listeners[i], 8).unwrap(), Some(vec![i as u8]));
            for (j, other) in listeners.iter().enumerate() {
                if j != i {
                    assert_eq!(table.recv(*other, 8).unwrap(), None);
                    assert_eq!(table.accept(*other), Err(SocketError::WouldBlock));
                }
            }
        }
    }

    #[test]
    fn duplicate_identity_bind_refused_distinct_scope_allowed() {
        let mut table = SocketTable::new();
        let first = table.socket(AF_INET6, 1).unwrap();
        table
            .bind_addr(first, SocketAddress::scoped_loopback_v6(9000, 7))
            .unwrap();
        // Same identity and port: refused even before listen.
        let dup = table.socket(AF_INET6, 1).unwrap();
        assert_eq!(
            table.bind_addr(dup, SocketAddress::scoped_loopback_v6(9000, 7)),
            Err(SocketError::AddressInUse(
                SocketAddress::scoped_loopback_v6(9000, 7)
            ))
        );
        // A different scope, the unscoped form, and a different
        // port are all distinct binds.
        for addr in [
            SocketAddress::scoped_loopback_v6(9000, 8),
            SocketAddress::loopback_v6(9000),
            SocketAddress::scoped_loopback_v6(9001, 7),
        ] {
            let fd = table.socket(AF_INET6, 1).unwrap();
            table.bind_addr(fd, addr).unwrap();
        }
        // After the first socket closes, its identity frees up.
        table.close(first).unwrap();
        let reuse = table.socket(AF_INET6, 1).unwrap();
        table
            .bind_addr(reuse, SocketAddress::scoped_loopback_v6(9000, 7))
            .unwrap();
    }

    #[test]
    fn connect_reaches_only_the_matching_identity() {
        let mut table = SocketTable::new();
        // Only the scoped listener exists: unscoped and mapped
        // connects find no peer, the scoped one lands.
        let listener = table.socket(AF_INET6, 1).unwrap();
        table
            .bind_addr(listener, SocketAddress::scoped_loopback_v6(7000, 3))
            .unwrap();
        table.listen(listener, 5).unwrap();
        for addr in [
            SocketAddress::loopback_v6(7000),
            SocketAddress::mapped_loopback_v4(7000),
            SocketAddress::scoped_loopback_v6(7000, 4),
        ] {
            let client = table.socket(AF_INET6, 1).unwrap();
            assert_eq!(
                table.connect_addr(client, addr.clone()),
                Err(SocketError::NoPeer(addr.to_string()))
            );
        }
        let client = table.socket(AF_INET6, 1).unwrap();
        table
            .connect_addr(client, SocketAddress::scoped_loopback_v6(7000, 3))
            .unwrap();
        assert_eq!(table.accept(listener).unwrap(), client);
        // Only the native v4 listener exists: a mapped connect
        // does not reach it.
        let v4 = table.socket(AF_INET, 1).unwrap();
        table
            .bind_addr(v4, SocketAddress::loopback_v4(7001))
            .unwrap();
        table.listen(v4, 5).unwrap();
        let mapped_client = table.socket(AF_INET6, 1).unwrap();
        assert!(matches!(
            table.connect_addr(mapped_client, SocketAddress::mapped_loopback_v4(7001)),
            Err(SocketError::NoPeer(_))
        ));
    }

    #[test]
    fn inet6_domain_and_family_mismatch() {
        let mut table = SocketTable::new();
        let v6 = table.socket(AF_INET6, 1).unwrap();
        assert_eq!(table.domain_of(v6), Some(AF_INET6));
        // IPv4 identity on an AF_INET6 socket, and the reverse.
        assert_eq!(
            table.bind_addr(v6, SocketAddress::loopback_v4(80)),
            Err(SocketError::AddressFamilyMismatch {
                socket_domain: AF_INET6,
                address_family: AF_INET,
            })
        );
        let v4 = table.socket(AF_INET, 1).unwrap();
        assert_eq!(
            table.connect_addr(v4, SocketAddress::loopback_v6(80)),
            Err(SocketError::AddressFamilyMismatch {
                socket_domain: AF_INET,
                address_family: AF_INET6,
            })
        );
        assert_eq!(table.socket(31, 1), Err(SocketError::InvalidDomain(31)));
    }

    #[test]
    fn string_api_parses_to_the_same_identity() {
        assert_eq!(
            SocketAddress::parse("127.0.0.1:8080"),
            SocketAddress::loopback_v4(8080)
        );
        assert_eq!(
            SocketAddress::parse("[::1]:8080"),
            SocketAddress::loopback_v6(8080)
        );
        assert_eq!(
            SocketAddress::parse("[::ffff:127.0.0.1]:8080"),
            SocketAddress::mapped_loopback_v4(8080)
        );
        assert_eq!(
            SocketAddress::parse("[::1%7]:8080"),
            SocketAddress::scoped_loopback_v6(8080, 7)
        );
        assert_eq!(
            SocketAddress::mapped_loopback_v4(8080).to_string(),
            "[::ffff:127.0.0.1]:8080"
        );
        assert_eq!(
            SocketAddress::scoped_loopback_v6(8080, 7).to_string(),
            "[::1%7]:8080"
        );
        // A string-bound mapped listener is reached by a typed
        // mapped connect, and not by a native ::1 connect.
        let mut table = SocketTable::new();
        let listener = table.socket(AF_INET6, 1).unwrap();
        table.bind(listener, "[::ffff:127.0.0.1]:6000").unwrap();
        table.listen(listener, 5).unwrap();
        let wrong = table.socket(AF_INET6, 1).unwrap();
        assert!(matches!(
            table.connect_addr(wrong, SocketAddress::loopback_v6(6000)),
            Err(SocketError::NoPeer(_))
        ));
        let client = table.socket(AF_INET6, 1).unwrap();
        table
            .connect_addr(client, SocketAddress::mapped_loopback_v4(6000))
            .unwrap();
        assert_eq!(table.accept(listener).unwrap(), client);
        // Opaque legacy names still match by exact string.
        let unix_listener = table.socket(AF_UNIX, 1).unwrap();
        table.bind(unix_listener, "/tmp/guest.sock").unwrap();
        table.listen(unix_listener, 5).unwrap();
        let unix_client = table.socket(AF_UNIX, 1).unwrap();
        table.connect(unix_client, "/tmp/guest.sock").unwrap();
        assert_eq!(table.accept(unix_listener).unwrap(), unix_client);
    }

    #[test]
    fn socket_address_encode_decode_round_trips_identity() {
        for addr in [
            SocketAddress::loopback_v4(8080),
            SocketAddress::loopback_v6(8080),
            SocketAddress::mapped_loopback_v4(8080),
            SocketAddress::scoped_loopback_v6(8080, 7),
            SocketAddress::Unix("/tmp/guest.sock".to_string()),
        ] {
            assert_eq!(SocketAddress::decode(&addr.encode()), Some(addr));
        }
        assert_eq!(SocketAddress::decode(&[]), None);
        assert_eq!(SocketAddress::decode(&[30, 0, 0]), None);
        // Truncated IPv6 bytes and an unknown family reject.
        let mut truncated = SocketAddress::loopback_v6(1).encode();
        truncated.truncate(12);
        assert_eq!(SocketAddress::decode(&truncated), None);
        let mut bad_family = SocketAddress::loopback_v4(1).encode();
        bad_family[0] = 99;
        assert_eq!(SocketAddress::decode(&bad_family), None);
    }

    #[test]
    fn mach_send_once_delivers_once_then_dies() {
        let mut ports = MachPortRound2::new();
        ports.register_send_once(7);
        let id = ports.send_once(7, b"hello").unwrap();
        assert_eq!(ports.send_once_used(7), Some(true));
        assert_eq!(ports.queued(), 1);
        assert!(ports.send_once(7, b"again").is_err());
        let drained = ports.drain();
        assert_eq!(drained.len(), 1);
        assert_eq!(drained[0].id, id);
        assert_eq!(drained[0].payload, b"hello");
        assert_eq!(drained[0].seq, 1);
        ports.destroy_port(7);
        assert_eq!(ports.dead_names(), &[7]);
        assert!(!ports.is_send_once(7));
    }

    #[test]
    fn notify_state_check_reports_change_once() {
        let mut state = NotifyState::new();
        let token = state.check_in("com.apple.network.changed");
        assert_eq!(state.check(token), Some((0, false)));
        state.set_state("com.apple.network.changed", 42);
        assert_eq!(state.check(token), Some((42, true)));
        assert_eq!(state.check(token), Some((42, false)));
        assert_eq!(state.get_state("com.apple.network.changed"), 42);
        assert_eq!(state.check(9999), None);
    }

    #[test]
    fn dynamic_store_watchers_drain_changed_keys() {
        let mut store = DynamicStore::new();
        let exact = store.watch("State:/Network/Global/IPv4");
        let prefix = store.watch("State:/Network/*");
        store.set("State:/Network/Global/IPv4", "192.168.1.1");
        store.set("State:/Network/Global/IPv6", "::1");
        store.set("Setup:/Network/Global", "x");
        assert_eq!(
            store.drain_changes(exact),
            vec!["State:/Network/Global/IPv4".to_string()]
        );
        assert_eq!(
            store.drain_changes(prefix),
            vec![
                "State:/Network/Global/IPv4".to_string(),
                "State:/Network/Global/IPv6".to_string(),
            ]
        );
        assert!(store.drain_changes(prefix).is_empty());
        assert_eq!(store.get("State:/Network/Global/IPv4"), Some("192.168.1.1"));
        assert!(store.remove("State:/Network/Global/IPv4"));
        assert_eq!(store.key_count(), 2);
    }

    #[test]
    fn sandbox_path_rules_longest_prefix_wins() {
        use super::super::sandbox::SandboxOperation;
        let mut profile = SandboxProfile2::new();
        profile.add_rule(PathRule::new(
            "/var/mobile/Containers/Data/Application/",
            SandboxOperation::FileRead,
            true,
        ));
        profile.add_rule(PathRule::new(
            "/var/mobile/Containers/Data/Application/secret/",
            SandboxOperation::FileRead,
            false,
        ));
        assert!(profile.check_path(
            "/var/mobile/Containers/Data/Application/abc/Documents/x",
            SandboxOperation::FileRead
        ));
        assert!(!profile.check_path(
            "/var/mobile/Containers/Data/Application/secret/file",
            SandboxOperation::FileRead
        ));
        // No rule at all: denied.
        assert!(!profile.check_path("/etc/passwd", SandboxOperation::FileRead));
        // Rule for a different operation does not apply.
        assert!(!profile.check_path(
            "/var/mobile/Containers/Data/Application/abc/Documents/x",
            SandboxOperation::FileWrite
        ));
        assert_eq!(profile.rule_count(), 2);
    }
}
