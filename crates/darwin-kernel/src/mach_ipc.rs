//! Guest-visible Mach IPC: ports, rights, and `mach_msg`
//! send/receive over one in-process namespace.
//!
//! Semantics adapted from tiann/iDroid's ikernel
//! (GPL-3.0, https://github.com/tiann/iDroid), which answers
//! Mach traps from a shared-memory arena of ports, rights,
//! and queued messages. Our runtime is one process, so the
//! arena is this struct: the existing rights registry
//! (`mach_ports`) plus a FIFO queue per port. Rights checks,
//! send-once consumption, and port-set receive follow the
//! same rules `DarwinLayer` already implements host-side;
//! this module is the byte-level surface guest code reaches
//! through `mach_msg` / `mach_port_*` and the direct svc
//! Mach traps (-16..-32).
//!
//! Single-namespace consequences, stated plainly: a complex
//! message's port descriptors and out-of-line pointers stay
//! valid verbatim because sender and receiver share one
//! namespace and address space, so messages queue as raw
//! bytes. Descriptor right refcounts are not transferred.
//! The header's remote disposition is honored for the
//! destination right itself: `COPY_SEND`/`MOVE_SEND` need a
//! send right (`MOVE_SEND` consumes one reference),
//! `MOVE_SEND_ONCE` needs and consumes a send-once right
//! even when a send right is also held, and
//! `MAKE_SEND`/`MAKE_SEND_ONCE` need the receive right.
//! A zero remote disposition is not a real disposition;
//! it stays lenient (any send right, send-once consumed
//! only when it is the sole right) for hand-rolled guest
//! headers that never set `msgh_bits`. There is no queue
//! limit and no blocking receive: an empty queue answers
//! `MACH_RCV_TIMED_OUT` instead of parking the one guest
//! thread, which could never be woken by a sender on that
//! same thread.

use std::collections::{HashMap, VecDeque};

use crate::mach_ports::{
    MachPortError, MachPortRegistry, MachRight, MACH_PORT_DEAD, MACH_PORT_NULL,
};

/// `mach_msg_return_t` values (`mach/message.h`).
pub const MACH_MSG_SUCCESS: u32 = 0;
pub const MACH_SEND_TIMED_OUT: u32 = 0x1000_0001;
pub const MACH_SEND_INVALID_DEST: u32 = 0x1000_0009;
pub const MACH_SEND_INVALID_RIGHT: u32 = 0x1000_000a;
pub const MACH_SEND_INVALID_HEADER: u32 = 0x1000_000b;
pub const MACH_RCV_INVALID_NAME: u32 = 0x1000_4002;
pub const MACH_RCV_TIMED_OUT: u32 = 0x1000_4003;
pub const MACH_RCV_TOO_LARGE: u32 = 0x1000_4004;

/// `mach_msg_option_t` bits the guest surface honors.
pub const MACH_SEND_MSG: u32 = 0x0000_0001;
pub const MACH_RCV_MSG: u32 = 0x0000_0002;
pub const MACH_RCV_LARGE: u32 = 0x0000_0004;

/// `sizeof(mach_msg_header_t)`.
pub const MACH_MSG_HEADER_SIZE: usize = 24;

/// Task / thread / host self port names. `mach_task_self`
/// has always answered 1 and `mach_thread_self` 2 in the
/// guest bridge; host takes 3 so the three never alias.
pub const TASK_SELF_PORT: u32 = 1;
pub const THREAD_SELF_PORT: u32 = 2;
pub const HOST_SELF_PORT: u32 = 3;

fn header_u32(bytes: &[u8], offset: usize) -> u32 {
    u32::from_le_bytes(bytes[offset..offset + 4].try_into().unwrap())
}

/// One task's Mach namespace: rights registry plus queues.
pub struct MachIpc {
    rights: MachPortRegistry,
    queues: HashMap<u32, VecDeque<Vec<u8>>>,
}

impl Default for MachIpc {
    fn default() -> Self {
        Self::new()
    }
}

impl MachIpc {
    pub fn new() -> Self {
        let mut rights = MachPortRegistry::new();
        // Self ports exist from boot with receive+send rights,
        // so MIG traffic addressed to them queues instead of
        // failing the rights check.
        for port in [TASK_SELF_PORT, THREAD_SELF_PORT, HOST_SELF_PORT] {
            let _ = rights.register(port);
            let _ = rights.insert_right(port, MachRight::Send);
        }
        Self {
            rights,
            queues: HashMap::new(),
        }
    }

    pub fn rights(&self) -> &MachPortRegistry {
        &self.rights
    }

    pub fn queued(&self, port: u32) -> usize {
        self.queues.get(&port).map_or(0, VecDeque::len)
    }

    /// `mach_port_allocate`: only a receive right or a port
    /// set can be allocated fresh; send rights are made from
    /// a receive right with `insert_right`.
    pub fn allocate(&mut self, right: u32) -> Result<u32, u32> {
        match MachRight::from_u32(right) {
            Some(MachRight::Receive) => Ok(self.rights.allocate()),
            Some(MachRight::PortSet) => Ok(self.rights.make_set()),
            _ => Err(crate::mach_ports::KERN_INVALID_RIGHT),
        }
    }

    /// `mach_reply_port`: a fresh receive right.
    pub fn reply_port(&mut self) -> u32 {
        self.rights.allocate()
    }

    pub fn deallocate(&mut self, port: u32) -> Result<(), u32> {
        self.rights
            .deallocate(port)
            .map_err(|e: MachPortError| e.kern_return())?;
        self.queues.remove(&port);
        Ok(())
    }

    pub fn destroy(&mut self, port: u32) -> Result<(), u32> {
        self.deallocate(port)
    }

    pub fn insert_right(&mut self, port: u32, right: u32) -> Result<(), u32> {
        let right = MachRight::from_u32(right).ok_or(crate::mach_ports::KERN_INVALID_RIGHT)?;
        self.rights
            .insert_right(port, right)
            .map_err(|e| e.kern_return())
    }

    pub fn mod_refs(&mut self, port: u32, right: u32, delta: i32) -> Result<(), u32> {
        let right = MachRight::from_u32(right).ok_or(crate::mach_ports::KERN_INVALID_RIGHT)?;
        self.rights
            .mod_refs(port, right, delta)
            .map_err(|e| e.kern_return())?;
        if !self.rights.is_allocated(port) {
            self.queues.remove(&port);
        }
        Ok(())
    }

    pub fn move_member(&mut self, port: u32, set: u32) -> Result<(), u32> {
        self.rights
            .move_member(port, set)
            .map_err(|e| e.kern_return())
    }

    pub fn insert_member(&mut self, port: u32, set: u32) -> Result<(), u32> {
        self.rights
            .insert_member(port, set)
            .map_err(|e| e.kern_return())
    }

    pub fn extract_member(&mut self, port: u32, set: u32) -> Result<(), u32> {
        self.rights
            .extract_member(port, set)
            .map_err(|e| e.kern_return())
    }

    pub fn port_type(&self, port: u32) -> Result<u32, u32> {
        self.rights.port_type(port).map_err(|e| e.kern_return())
    }

    pub fn get_refs(&self, port: u32, right: u32) -> Result<u32, u32> {
        let right = MachRight::from_u32(right).ok_or(crate::mach_ports::KERN_INVALID_RIGHT)?;
        self.rights
            .get_refs(port, right)
            .map_err(|e| e.kern_return())
    }

    /// `mach_msg` send half. `bytes` is the whole message;
    /// the header's `msgh_size` bounds what queues.
    pub fn send(&mut self, bytes: &[u8]) -> Result<(), u32> {
        if bytes.len() < MACH_MSG_HEADER_SIZE {
            return Err(MACH_SEND_INVALID_HEADER);
        }
        let size = header_u32(bytes, 4) as usize;
        if size < MACH_MSG_HEADER_SIZE || size > bytes.len() {
            return Err(MACH_SEND_INVALID_HEADER);
        }
        let dest = header_u32(bytes, 8);
        if dest == MACH_PORT_NULL || dest == MACH_PORT_DEAD || self.rights.is_dead_name(dest) {
            return Err(MACH_SEND_INVALID_DEST);
        }
        let held = self.rights.rights(dest);
        let (has_send, has_send_once, has_receive) = match &held {
            Some(r) => (
                r.contains_key(&MachRight::Send),
                r.contains_key(&MachRight::SendOnce),
                r.contains_key(&MachRight::Receive),
            ),
            None => return Err(MACH_SEND_INVALID_DEST),
        };
        // Remote disposition is the low byte of msgh_bits
        // (MACH_MSGH_BITS(remote, local)). It names which
        // right the send exercises; checking only that some
        // send right exists let a COPY_SEND spend a
        // send-once right and let MOVE_SEND_ONCE keep its
        // right when a send right was also held.
        use crate::round4::{
            MACH_MSG_TYPE_COPY_SEND, MACH_MSG_TYPE_MAKE_SEND, MACH_MSG_TYPE_MAKE_SEND_ONCE,
            MACH_MSG_TYPE_MOVE_SEND, MACH_MSG_TYPE_MOVE_SEND_ONCE,
        };
        let disposition = header_u32(bytes, 0) & 0xff;
        // Right reference the send consumes, if any.
        let consume = match disposition {
            // Unspecified: legacy lenient path, see module doc.
            0 => {
                if !has_send && !has_send_once {
                    return Err(MACH_SEND_INVALID_RIGHT);
                }
                (!has_send).then_some(MachRight::SendOnce)
            }
            MACH_MSG_TYPE_COPY_SEND => {
                if !has_send {
                    return Err(MACH_SEND_INVALID_RIGHT);
                }
                None
            }
            MACH_MSG_TYPE_MOVE_SEND => {
                if !has_send {
                    return Err(MACH_SEND_INVALID_RIGHT);
                }
                Some(MachRight::Send)
            }
            MACH_MSG_TYPE_MOVE_SEND_ONCE => {
                if !has_send_once {
                    return Err(MACH_SEND_INVALID_RIGHT);
                }
                Some(MachRight::SendOnce)
            }
            MACH_MSG_TYPE_MAKE_SEND | MACH_MSG_TYPE_MAKE_SEND_ONCE => {
                if !has_receive {
                    return Err(MACH_SEND_INVALID_RIGHT);
                }
                None
            }
            _ => return Err(MACH_SEND_INVALID_HEADER),
        };
        self.queues
            .entry(dest)
            .or_default()
            .push_back(bytes[..size].to_vec());
        if let Some(right) = consume {
            let _ = self.rights.mod_refs(dest, right, -1);
        }
        Ok(())
    }

    /// `mach_msg` receive half on `port` (a receive right or
    /// a port set). The returned message has the kernel's
    /// header rewrite applied: `msgh_remote_port` becomes
    /// the sender's local (reply) port and `msgh_local_port`
    /// the port the message arrived on. A message larger
    /// than `buffer_size` stays queued and answers
    /// `MACH_RCV_TOO_LARGE`, unless `large` is set, in which
    /// case it is returned whole for the caller to truncate
    /// reporting (the guest bridge writes what fits and
    /// reports the true size in the header).
    pub fn receive(&mut self, port: u32, buffer_size: usize, large: bool) -> Result<Vec<u8>, u32> {
        let members: Vec<u32> = if self.rights.is_set(port) {
            self.rights.set_members(port).unwrap_or_default()
        } else if self.rights.is_allocated(port) {
            vec![port]
        } else {
            return Err(MACH_RCV_INVALID_NAME);
        };
        for member in members {
            let Some(queue) = self.queues.get_mut(&member) else {
                continue;
            };
            let Some(front) = queue.front() else {
                continue;
            };
            if front.len() > buffer_size && !large {
                return Err(MACH_RCV_TOO_LARGE);
            }
            let mut msg = queue.pop_front().unwrap();
            if self.rights.is_set(port) {
                let _ = self.rights.rotate_to_back(port, member);
            }
            let reply = header_u32(&msg, 12);
            msg[8..12].copy_from_slice(&reply.to_le_bytes());
            msg[12..16].copy_from_slice(&member.to_le_bytes());
            return Ok(msg);
        }
        Err(MACH_RCV_TIMED_OUT)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn message(dest: u32, reply: u32, id: i32, body: &[u8]) -> Vec<u8> {
        let mut msg = vec![0u8; MACH_MSG_HEADER_SIZE + body.len()];
        let size = msg.len() as u32;
        msg[4..8].copy_from_slice(&size.to_le_bytes());
        msg[8..12].copy_from_slice(&dest.to_le_bytes());
        msg[12..16].copy_from_slice(&reply.to_le_bytes());
        msg[20..24].copy_from_slice(&id.to_le_bytes());
        msg[MACH_MSG_HEADER_SIZE..].copy_from_slice(body);
        msg
    }

    #[test]
    fn mach_msg_round_trip_with_rights_check() {
        let mut ipc = MachIpc::new();
        let port = ipc.allocate(MachRight::Receive as u32).unwrap();
        let reply = ipc.reply_port();

        // Receive right alone cannot send.
        assert_eq!(
            ipc.send(&message(port, reply, 42, b"ping")),
            Err(MACH_SEND_INVALID_RIGHT)
        );

        ipc.insert_right(port, MachRight::Send as u32).unwrap();
        assert_eq!(ipc.get_refs(port, MachRight::Send as u32), Ok(1));
        ipc.send(&message(port, reply, 42, b"ping")).unwrap();
        assert_eq!(ipc.queued(port), 1);

        let got = ipc.receive(port, 256, false).unwrap();
        assert_eq!(&got[MACH_MSG_HEADER_SIZE..], b"ping");
        assert_eq!(header_u32(&got, 20), 42);
        // Kernel header rewrite: remote = reply, local = port.
        assert_eq!(header_u32(&got, 8), reply);
        assert_eq!(header_u32(&got, 12), port);
        assert_eq!(ipc.receive(port, 256, false), Err(MACH_RCV_TIMED_OUT));
    }

    #[test]
    fn send_once_is_consumed_and_set_receive_rotates() {
        let mut ipc = MachIpc::new();
        let set = ipc.allocate(MachRight::PortSet as u32).unwrap();
        let a = ipc.allocate(MachRight::Receive as u32).unwrap();
        let b = ipc.allocate(MachRight::Receive as u32).unwrap();
        ipc.insert_right(a, MachRight::SendOnce as u32).unwrap();
        ipc.insert_right(b, MachRight::Send as u32).unwrap();
        ipc.insert_member(a, set).unwrap();
        ipc.insert_member(b, set).unwrap();

        ipc.send(&message(a, 0, 1, b"a1")).unwrap();
        // Send-once consumed: second send has no right.
        assert_eq!(
            ipc.send(&message(a, 0, 2, b"a2")),
            Err(MACH_SEND_INVALID_RIGHT)
        );
        ipc.send(&message(b, 0, 3, b"b1")).unwrap();

        let first = ipc.receive(set, 256, false).unwrap();
        assert_eq!(&first[MACH_MSG_HEADER_SIZE..], b"a1");
        assert_eq!(header_u32(&first, 12), a);
        let second = ipc.receive(set, 256, false).unwrap();
        assert_eq!(&second[MACH_MSG_HEADER_SIZE..], b"b1");
        assert_eq!(header_u32(&second, 12), b);
    }

    fn message_bits(dest: u32, disposition: u32, body: &[u8]) -> Vec<u8> {
        let mut msg = message(dest, 0, 1, body);
        msg[0..4].copy_from_slice(&disposition.to_le_bytes());
        msg
    }

    #[test]
    fn remote_disposition_names_the_right_exercised() {
        use crate::round4::{
            MACH_MSG_TYPE_COPY_SEND, MACH_MSG_TYPE_MAKE_SEND, MACH_MSG_TYPE_MOVE_RECEIVE,
            MACH_MSG_TYPE_MOVE_SEND, MACH_MSG_TYPE_MOVE_SEND_ONCE,
        };
        let mut ipc = MachIpc::new();
        let port = ipc.allocate(MachRight::Receive as u32).unwrap();

        // Receive right alone: MAKE_SEND is the disposition
        // that may send to one's own port; COPY_SEND may not.
        assert_eq!(
            ipc.send(&message_bits(port, MACH_MSG_TYPE_COPY_SEND, b"x")),
            Err(MACH_SEND_INVALID_RIGHT)
        );
        ipc.send(&message_bits(port, MACH_MSG_TYPE_MAKE_SEND, b"x"))
            .unwrap();

        // Send-once alone cannot COPY_SEND, and the refused
        // send must not consume it.
        ipc.insert_right(port, MachRight::SendOnce as u32).unwrap();
        assert_eq!(
            ipc.send(&message_bits(port, MACH_MSG_TYPE_COPY_SEND, b"x")),
            Err(MACH_SEND_INVALID_RIGHT)
        );
        assert_eq!(ipc.get_refs(port, MachRight::SendOnce as u32), Ok(1));

        // With both rights held, MOVE_SEND_ONCE still
        // consumes the send-once right; COPY_SEND keeps
        // working on the send right afterwards.
        ipc.insert_right(port, MachRight::Send as u32).unwrap();
        ipc.send(&message_bits(port, MACH_MSG_TYPE_MOVE_SEND_ONCE, b"x"))
            .unwrap();
        assert_eq!(ipc.get_refs(port, MachRight::SendOnce as u32), Ok(0));
        assert_eq!(
            ipc.send(&message_bits(port, MACH_MSG_TYPE_MOVE_SEND_ONCE, b"x")),
            Err(MACH_SEND_INVALID_RIGHT)
        );
        ipc.send(&message_bits(port, MACH_MSG_TYPE_COPY_SEND, b"x"))
            .unwrap();
        assert_eq!(ipc.get_refs(port, MachRight::Send as u32), Ok(1));

        // MOVE_SEND consumes one send reference.
        ipc.send(&message_bits(port, MACH_MSG_TYPE_MOVE_SEND, b"x"))
            .unwrap();
        assert_eq!(ipc.get_refs(port, MachRight::Send as u32), Ok(0));
        assert_eq!(
            ipc.send(&message_bits(port, MACH_MSG_TYPE_COPY_SEND, b"x")),
            Err(MACH_SEND_INVALID_RIGHT)
        );

        // A receive disposition on the remote port is a bad
        // header, and nothing queues for it.
        let queued = ipc.queued(port);
        assert_eq!(
            ipc.send(&message_bits(port, MACH_MSG_TYPE_MOVE_RECEIVE, b"x")),
            Err(MACH_SEND_INVALID_HEADER)
        );
        assert_eq!(ipc.queued(port), queued);
    }

    #[test]
    fn invalid_dest_and_too_large() {
        let mut ipc = MachIpc::new();
        assert_eq!(
            ipc.send(&message(MACH_PORT_NULL, 0, 1, b"x")),
            Err(MACH_SEND_INVALID_DEST)
        );
        assert_eq!(
            ipc.send(&message(9999, 0, 1, b"x")),
            Err(MACH_SEND_INVALID_DEST)
        );
        let port = ipc.allocate(MachRight::Receive as u32).unwrap();
        ipc.insert_right(port, MachRight::Send as u32).unwrap();
        ipc.send(&message(port, 0, 7, b"0123456789")).unwrap();
        assert_eq!(ipc.receive(port, 24, false), Err(MACH_RCV_TOO_LARGE));
        assert_eq!(ipc.queued(port), 1);
        assert!(ipc.receive(port, 24, true).is_ok());
        assert_eq!(ipc.receive(9999, 256, false), Err(MACH_RCV_INVALID_NAME));
    }
}
