//! Guest file descriptor table: `open`/`read`/`write`/`close` and
//! friends over an in-memory file store the host populates.
//!
//! Milestone 46. There is no host filesystem access here: a guest
//! file is bytes the host registered with `add_file`, plus the
//! built-in `/dev/null`. That keeps the guest from reaching host
//! files it was not handed. `dup` shares one file description
//! (offset included), the way the real call does; `pipe` hands
//! out a read end and a write end over one shared in-memory
//! buffer. Reads from an empty pipe return 0 rather than
//! blocking: there is no blocking in this model.
//!
//! Flag and seek constants are the Darwin values from
//! `sys/fcntl.h` and `sys/unistd.h`.

use super::DarwinError;
use std::cell::RefCell;
use std::collections::{HashMap, VecDeque};
use std::rc::{Rc, Weak};

/// Darwin `open` flags (`sys/fcntl.h`).
pub const O_RDONLY: i32 = 0x0000;
pub const O_WRONLY: i32 = 0x0001;
pub const O_RDWR: i32 = 0x0002;
pub const O_NONBLOCK: i32 = 0x0004;
pub const O_APPEND: i32 = 0x0008;
pub const O_CREAT: i32 = 0x0200;
pub const O_TRUNC: i32 = 0x0400;
pub const O_EXCL: i32 = 0x0800;

/// `lseek` whence values.
pub const SEEK_SET: i32 = 0;
pub const SEEK_CUR: i32 = 1;
pub const SEEK_END: i32 = 2;

/// `openat`/`fstatat` dirfd for "relative to the current
/// directory" (`fcntl.h`). The store has no working directory,
/// so a relative path is looked up as given.
pub const AT_FDCWD: i32 = -100;

/// `fstatat` flag: do not follow a final symlink (`fcntl.h`).
/// The store has no symlinks, so the flag changes nothing, but
/// it is accepted.
pub const AT_SYMLINK_NOFOLLOW: i32 = 0x2000;

/// `getdirentries64` entry types (`sys/dirent.h`).
pub const DT_DIR: u8 = 4;
pub const DT_REG: u8 = 8;

/// One entry in a registered directory.
#[derive(Debug, Clone)]
pub struct DirEntry {
    pub name: String,
    pub is_dir: bool,
}

/// A registered directory's entries and the read position
/// `getdirentries64` has reached.
#[derive(Debug)]
pub struct DirState {
    pub path: String,
    pub entries: Vec<DirEntry>,
    pub offset: usize,
}

/// A regular guest file's contents and read/write offset.
#[derive(Debug)]
pub struct FileState {
    pub data: Vec<u8>,
    pub offset: u64,
}

/// Connection phase of a guest stream socket. A socket that
/// has neither connected nor listened is `Unconnected`: its
/// `EVFILT_READ`/`EVFILT_WRITE` kevent filters stay quiet (no
/// readiness, no `EV_EOF`) until `connect` or `listen` arms
/// them, the way XNU's filt_soread_common/filt_sowrite_common
/// behave. Network.framework arms its filters before
/// connecting, and an immediate EOF there reads as offline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SocketPhase {
    Unconnected,
    Connected,
    Listening,
}

/// One guest socket. The state lives behind a shared
/// reference, so every `dup` of the descriptor shares the
/// phase: a `connect`/`listen` through any dup arms filters
/// registered on all of them. In-memory only: `connect`
/// pairs with a listening socket bound to the same address
/// bytes, and bytes written land in the peer's receive queue.
#[derive(Debug)]
pub struct SocketState {
    pub stream: bool,
    pub phase: SocketPhase,
    bound: Option<Vec<u8>>,
    peer: Option<Weak<RefCell<SocketState>>>,
    pending: VecDeque<Rc<RefCell<SocketState>>>,
    recv: VecDeque<u8>,
    /// The peer's last descriptor closed (or it shut down
    /// writing): reads report EOF, kevent reports `EV_EOF`.
    peer_closed: bool,
    write_shutdown: bool,
}

impl SocketState {
    fn new(stream: bool) -> Self {
        Self {
            stream,
            phase: SocketPhase::Unconnected,
            bound: None,
            peer: None,
            pending: VecDeque::new(),
            recv: VecDeque::new(),
            peer_closed: false,
            write_shutdown: false,
        }
    }
}

/// What a guest file descriptor points at. A regular file is
/// shared by reference, so `dup` aliases share one offset.
#[derive(Debug, Clone)]
pub enum FdTarget {
    File(Rc<RefCell<FileState>>),
    PipeRead(Rc<RefCell<VecDeque<u8>>>),
    PipeWrite(Rc<RefCell<VecDeque<u8>>>),
    /// `/dev/null`: reads give EOF, writes are discarded.
    Null,
    /// A registered directory: readable only through
    /// `getdirentries64`.
    Dir(Rc<RefCell<DirState>>),
    /// A guest socket; dups share the one `SocketState`.
    Socket(Rc<RefCell<SocketState>>),
    /// A kqueue descriptor, by generation. The queue itself
    /// lives in the layer; the generation keeps a close of an
    /// old queue from disturbing a replacement that reused
    /// the descriptor number.
    Kqueue(u64),
}

#[derive(Debug)]
struct FdEntry {
    target: FdTarget,
    append: bool,
}

/// A guest file's `stat` result: size and mode only. The mode
/// for a regular file is `0o100644`; for `/dev/null` it is the
/// character-device mode `0o020666`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GuestStat {
    pub size: u64,
    pub mode: u32,
}

pub const REGULAR_FILE_MODE: u32 = 0o100644;
pub const NULL_DEVICE_MODE: u32 = 0o020666;

/// The guest file descriptor table. Descriptors 0, 1, and 2 are
/// stdin, stdout, and stderr and are not held here: 0 reads as
/// EOF and 1/2 are the captured output in `DarwinLayer`.
/// The first descriptor `open` hands out is 3.
#[derive(Debug)]
pub struct GuestFdTable {
    next_fd: i32,
    fds: HashMap<i32, FdEntry>,
    files: HashMap<String, Rc<RefCell<FileState>>>,
    dirs: HashMap<String, Vec<DirEntry>>,
}

/// Two targets are the same open description when they share
/// the underlying state. Separate `/dev/null` opens are not.
pub fn same_target(a: &FdTarget, b: &FdTarget) -> bool {
    match (a, b) {
        (FdTarget::File(x), FdTarget::File(y)) => Rc::ptr_eq(x, y),
        (FdTarget::PipeRead(x), FdTarget::PipeRead(y)) => Rc::ptr_eq(x, y),
        (FdTarget::PipeWrite(x), FdTarget::PipeWrite(y)) => Rc::ptr_eq(x, y),
        (FdTarget::Dir(x), FdTarget::Dir(y)) => Rc::ptr_eq(x, y),
        (FdTarget::Socket(x), FdTarget::Socket(y)) => Rc::ptr_eq(x, y),
        (FdTarget::Kqueue(x), FdTarget::Kqueue(y)) => x == y,
        _ => false,
    }
}

impl GuestFdTable {
    pub fn new() -> Self {
        Self {
            next_fd: 3,
            fds: HashMap::new(),
            files: HashMap::new(),
            dirs: HashMap::new(),
        }
    }

    /// Register a directory the guest can open by path. The
    /// entries are the names listed by `getdirentries64`; a
    /// name ending in `/` is a subdirectory entry.
    pub fn add_dir(&mut self, path: &str, entries: &[&str]) {
        self.dirs.insert(
            path.to_string(),
            entries
                .iter()
                .map(|e| DirEntry {
                    is_dir: e.ends_with('/'),
                    name: e.trim_end_matches('/').to_string(),
                })
                .collect(),
        );
    }

    /// Paths of the registered directories, sorted.
    pub fn dir_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.dirs.keys().cloned().collect();
        names.sort();
        names
    }

    /// Register a file the guest can open by path. Overwrites
    /// any file already registered under the same path.
    pub fn add_file(&mut self, path: &str, bytes: &[u8]) {
        self.files.insert(
            path.to_string(),
            Rc::new(RefCell::new(FileState {
                data: bytes.to_vec(),
                offset: 0,
            })),
        );
    }

    /// A copy of a registered file's bytes, or None.
    pub fn file_bytes(&self, path: &str) -> Option<Vec<u8>> {
        self.files.get(path).map(|f| f.borrow().data.clone())
    }

    /// Paths of the registered files, sorted.
    pub fn file_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.files.keys().cloned().collect();
        names.sort();
        names
    }

    /// How many descriptors are open.
    pub fn open_count(&self) -> usize {
        self.fds.len()
    }

    /// `poll`/`select`/`kevent` readiness: a regular file is
    /// always readable, a pipe read end only while it holds
    /// bytes, `/dev/null` reads as EOF (readable), a directory
    /// never is. An unknown fd is not readable.
    pub fn is_readable(&self, fd: i32) -> bool {
        match self.fds.get(&fd).map(|e| &e.target) {
            Some(FdTarget::File(_)) => true,
            Some(FdTarget::PipeRead(buffer)) => !buffer.borrow().is_empty(),
            Some(FdTarget::PipeWrite(_)) => false,
            Some(FdTarget::Null) => true,
            Some(FdTarget::Dir(_)) => false,
            Some(FdTarget::Socket(sock)) => {
                let sock = sock.borrow();
                match sock.phase {
                    // Unconnected stream socket: quiet. No
                    // readiness and no EOF until connect or
                    // listen arms the filters.
                    SocketPhase::Unconnected => {
                        !sock.stream && !sock.recv.is_empty()
                    }
                    SocketPhase::Connected => {
                        !sock.recv.is_empty() || sock.peer_closed
                    }
                    SocketPhase::Listening => !sock.pending.is_empty(),
                }
            }
            Some(FdTarget::Kqueue(_)) => false,
            None => false,
        }
    }

    /// `EV_EOF` for kevent: a connected socket whose peer is
    /// gone. Never true for an unconnected socket.
    pub fn is_eof(&self, fd: i32) -> bool {
        match self.fds.get(&fd).map(|e| &e.target) {
            Some(FdTarget::Socket(sock)) => {
                let sock = sock.borrow();
                sock.phase == SocketPhase::Connected && sock.peer_closed
            }
            _ => false,
        }
    }

    /// Bytes (or pending connections) behind a readable
    /// descriptor, for the kevent `data` field.
    pub fn available(&self, fd: i32) -> i64 {
        match self.fds.get(&fd).map(|e| &e.target) {
            Some(FdTarget::PipeRead(buffer)) => buffer.borrow().len() as i64,
            Some(FdTarget::Socket(sock)) => {
                let sock = sock.borrow();
                match sock.phase {
                    SocketPhase::Listening => sock.pending.len() as i64,
                    _ => sock.recv.len() as i64,
                }
            }
            _ => 0,
        }
    }

    /// Writability for the same calls: regular files and pipe
    /// write ends accept writes, `/dev/null` discards them, a
    /// pipe read end and a directory do not.
    pub fn is_writable(&self, fd: i32) -> bool {
        match self.fds.get(&fd).map(|e| &e.target) {
            Some(FdTarget::File(_)) => true,
            Some(FdTarget::PipeRead(_)) => false,
            Some(FdTarget::PipeWrite(_)) => true,
            Some(FdTarget::Null) => true,
            Some(FdTarget::Dir(_)) => false,
            Some(FdTarget::Socket(sock)) => {
                let sock = sock.borrow();
                match sock.phase {
                    // Unconnected stream socket: quiet, as on
                    // the read side. A datagram socket can
                    // send without connecting.
                    SocketPhase::Unconnected => !sock.stream,
                    SocketPhase::Connected => {
                        !sock.write_shutdown && !sock.peer_closed
                    }
                    SocketPhase::Listening => false,
                }
            }
            Some(FdTarget::Kqueue(_)) => false,
            None => false,
        }
    }

    pub fn is_open(&self, fd: i32) -> bool {
        self.fds.contains_key(&fd)
    }

    fn alloc_fd(&mut self, entry: FdEntry) -> i32 {
        // Lowest free descriptor, as POSIX requires: a closed
        // number is reused by the next allocation.
        let mut fd = 3;
        while self.fds.contains_key(&fd) {
            fd += 1;
        }
        self.next_fd = fd + 1;
        self.fds.insert(fd, entry);
        fd
    }

    /// Allocate a descriptor for a kqueue generation.
    pub fn alloc_kqueue(&mut self, generation: u64) -> i32 {
        self.alloc_fd(FdEntry {
            target: FdTarget::Kqueue(generation),
            append: false,
        })
    }

    /// The target behind a descriptor, cloned.
    pub fn target_of(&self, fd: i32) -> Option<FdTarget> {
        self.fds.get(&fd).map(|e| e.target.clone())
    }

    /// A surviving descriptor aliasing the same target as
    /// `target` (a dup), if one is still open.
    pub fn alias_of(&self, target: &FdTarget) -> Option<i32> {
        self.fds
            .iter()
            .find(|(_, e)| same_target(&e.target, target))
            .map(|(fd, _)| *fd)
    }

    fn entry(&self, fd: i32) -> Result<&FdEntry, DarwinError> {
        self.fds.get(&fd).ok_or(DarwinError::InvalidArgument {
            call: "unknown guest fd",
            value: fd as u64,
        })
    }

    /// `open(path, flags)`: look the path up in the registered
    /// files. `/dev/null` is built in. `O_CREAT` creates an empty
    /// file; `O_TRUNC` empties an existing one. Anything else
    /// missing is an error (ENOENT is 2).
    pub fn open(&mut self, path: &str, flags: i32) -> Result<i32, DarwinError> {
        if path == "/dev/null" {
            return Ok(self.alloc_fd(FdEntry {
                target: FdTarget::Null,
                append: false,
            }));
        }
        if let Some(entries) = self.dirs.get(path) {
            return Ok(self.alloc_fd(FdEntry {
                target: FdTarget::Dir(Rc::new(RefCell::new(DirState {
                    path: path.to_string(),
                    entries: entries.clone(),
                    offset: 0,
                }))),
                append: false,
            }));
        }
        if let Some(file) = self.files.get(path) {
            if flags & O_EXCL != 0 && flags & O_CREAT != 0 {
                return Err(DarwinError::InvalidArgument {
                    call: "open O_EXCL on an existing file",
                    value: 17, // EEXIST
                });
            }
            if flags & O_TRUNC != 0 {
                let mut state = file.borrow_mut();
                state.data.clear();
                state.offset = 0;
            }
            return Ok(self.alloc_fd(FdEntry {
                target: FdTarget::File(Rc::clone(file)),
                append: flags & O_APPEND != 0,
            }));
        }
        if flags & O_CREAT != 0 {
            let file = Rc::new(RefCell::new(FileState {
                data: Vec::new(),
                offset: 0,
            }));
            self.files.insert(path.to_string(), Rc::clone(&file));
            return Ok(self.alloc_fd(FdEntry {
                target: FdTarget::File(file),
                append: flags & O_APPEND != 0,
            }));
        }
        Err(DarwinError::InvalidArgument {
            call: "open unknown path",
            value: 2, // ENOENT
        })
    }

    /// Resolve `path` against `dirfd` for `openat`/`fstatat`:
    /// an absolute path is used as given, `AT_FDCWD` looks the
    /// relative path up as given, and any other dirfd must be an
    /// open directory whose path the relative path joins.
    fn resolve_at(&self, dirfd: i32, path: &str) -> Result<String, DarwinError> {
        if path.starts_with('/') || dirfd == AT_FDCWD {
            return Ok(path.to_string());
        }
        let entry = self.entry(dirfd)?;
        match &entry.target {
            FdTarget::Dir(dir) => {
                let base = dir.borrow().path.clone();
                Ok(format!("{base}/{path}"))
            }
            _ => Err(DarwinError::InvalidArgument {
                call: "openat/fstatat on a non-directory dirfd",
                value: dirfd as u64,
            }),
        }
    }

    /// `openat(dirfd, path, flags)`: like `open`, with the path
    /// resolved against `dirfd`.
    pub fn open_at(
        &mut self,
        dirfd: i32,
        path: &str,
        flags: i32,
    ) -> Result<i32, DarwinError> {
        let resolved = self.resolve_at(dirfd, path)?;
        self.open(&resolved, flags)
    }

    /// `fstatat(dirfd, path)`: like `stat`, with the path
    /// resolved against `dirfd`.
    pub fn stat_at(
        &self,
        dirfd: i32,
        path: &str,
    ) -> Result<GuestStat, DarwinError> {
        let resolved = self.resolve_at(dirfd, path)?;
        self.stat(&resolved)
    }

    /// `read(fd, len)`: up to `len` bytes from the descriptor's
    /// current offset. A regular file returns 0 at EOF; a pipe
    /// read end drains what is buffered and returns 0 when empty.
    pub fn read(&mut self, fd: i32, len: usize) -> Result<Vec<u8>, DarwinError> {
        if fd == 0 {
            return Ok(Vec::new());
        }
        let entry = self.entry(fd)?;
        match &entry.target {
            FdTarget::File(file) => {
                let mut state = file.borrow_mut();
                let available =
                    state.data.len().saturating_sub(state.offset as usize);
                let n = len.min(available);
                let out = state.data[state.offset as usize..state.offset as usize + n]
                    .to_vec();
                state.offset += n as u64;
                Ok(out)
            }
            FdTarget::PipeRead(buffer) => {
                let mut buffer = buffer.borrow_mut();
                let n = len.min(buffer.len());
                Ok(buffer.drain(..n).collect())
            }
            FdTarget::PipeWrite(_) => Err(DarwinError::InvalidArgument {
                call: "read from a pipe write end",
                value: fd as u64,
            }),
            FdTarget::Null => Ok(Vec::new()),
            FdTarget::Dir(_) => Err(DarwinError::InvalidArgument {
                call: "read from a directory fd",
                value: fd as u64,
            }),
            FdTarget::Socket(sock) => {
                let mut sock = sock.borrow_mut();
                if sock.phase == SocketPhase::Listening {
                    return Err(DarwinError::InvalidArgument {
                        call: "read from a listening socket",
                        value: fd as u64,
                    });
                }
                let n = len.min(sock.recv.len());
                Ok(sock.recv.drain(..n).collect())
            }
            FdTarget::Kqueue(_) => Err(DarwinError::InvalidArgument {
                call: "read from a kqueue fd",
                value: fd as u64,
            }),
        }
    }

    /// `readv(fd, lens)`: one `read` per iovec, in order. The
    /// total is the sum of the bytes read; a short read on one
    /// iovec stops the vector, as the real call does.
    pub fn readv(
        &mut self,
        fd: i32,
        lens: &[usize],
    ) -> Result<Vec<Vec<u8>>, DarwinError> {
        let mut out = Vec::with_capacity(lens.len());
        for &len in lens {
            let chunk = self.read(fd, len)?;
            let short = chunk.len() < len;
            out.push(chunk);
            if short {
                break;
            }
        }
        Ok(out)
    }

    /// `writev(fd, chunks)`: one `write` per iovec, in order.
    pub fn writev(
        &mut self,
        fd: i32,
        chunks: &[&[u8]],
    ) -> Result<usize, DarwinError> {
        let mut total = 0;
        for chunk in chunks {
            total += self.write(fd, chunk)?;
        }
        Ok(total)
    }

    /// `getdirentries64(fd, bufsize)`: pack Darwin `dirent`
    /// records for a directory fd into `bufsize` bytes and return
    /// them with the new read position. A record is `d_ino`
    /// (u64), `d_seekoff` (u64), `d_reclen` (u16), `d_namlen`
    /// (u16), `d_type` (u8), then the NUL-terminated name,
    /// padded to an 8-byte boundary. `d_seekoff` is the index of
    /// the next entry. A record that does not fit whole is left
    /// for the next call; the position counts entries read.
    pub fn getdirentries64(
        &mut self,
        fd: i32,
        bufsize: usize,
    ) -> Result<(Vec<u8>, u64), DarwinError> {
        let entry = self.entry(fd)?;
        let dir = match &entry.target {
            FdTarget::Dir(dir) => Rc::clone(dir),
            _ => {
                return Err(DarwinError::InvalidArgument {
                    call: "getdirentries64 on a non-directory fd",
                    value: fd as u64,
                })
            }
        };
        let mut state = dir.borrow_mut();
        let mut out = Vec::new();
        while state.offset < state.entries.len() {
            let name = state.entries[state.offset].name.clone();
            let is_dir = state.entries[state.offset].is_dir;
            let namlen = name.len();
            let reclen = (21 + namlen + 1 + 7) & !7;
            if out.len() + reclen > bufsize {
                break;
            }
            let mut ino: u64 = 0xcbf2_9ce4_8422_2325;
            for b in format!("{}/{}", state.path, name).as_bytes() {
                ino ^= *b as u64;
                ino = ino.wrapping_mul(0x0000_0100_0000_01b3);
            }
            let mut record = Vec::with_capacity(reclen);
            record.extend_from_slice(&ino.to_le_bytes());
            record.extend_from_slice(&((state.offset + 1) as u64).to_le_bytes());
            record.extend_from_slice(&(reclen as u16).to_le_bytes());
            record.extend_from_slice(&(namlen as u16).to_le_bytes());
            record.push(if is_dir { DT_DIR } else { DT_REG });
            record.extend_from_slice(name.as_bytes());
            record.push(0);
            record.resize(reclen, 0);
            out.extend_from_slice(&record);
            state.offset += 1;
        }
        Ok((out, state.offset as u64))
    }

    /// `write(fd, bytes)`: writes at the descriptor's offset (at
    /// the end when opened with `O_APPEND`) and extends the file
    /// as needed. Returns the number of bytes written.
    pub fn write(&mut self, fd: i32, bytes: &[u8]) -> Result<usize, DarwinError> {
        let entry = self.entry(fd)?;
        match &entry.target {
            FdTarget::File(file) => {
                let mut state = file.borrow_mut();
                if entry.append {
                    state.offset = state.data.len() as u64;
                }
                let off = state.offset as usize;
                if off + bytes.len() > state.data.len() {
                    state.data.resize(off + bytes.len(), 0);
                }
                state.data[off..off + bytes.len()].copy_from_slice(bytes);
                state.offset += bytes.len() as u64;
                Ok(bytes.len())
            }
            FdTarget::PipeWrite(buffer) => {
                buffer.borrow_mut().extend(bytes.iter().copied());
                Ok(bytes.len())
            }
            FdTarget::PipeRead(_) => Err(DarwinError::InvalidArgument {
                call: "write to a pipe read end",
                value: fd as u64,
            }),
            FdTarget::Null => Ok(bytes.len()),
            FdTarget::Dir(_) => Err(DarwinError::InvalidArgument {
                call: "write to a directory fd",
                value: fd as u64,
            }),
            FdTarget::Socket(sock) => {
                let peer = {
                    let sock = sock.borrow();
                    if sock.phase != SocketPhase::Connected
                        || sock.write_shutdown
                    {
                        return Err(DarwinError::InvalidArgument {
                            call: "write to an unconnected socket",
                            value: 57, // ENOTCONN
                        });
                    }
                    sock.peer.as_ref().and_then(Weak::upgrade)
                };
                match peer {
                    Some(peer) => {
                        peer.borrow_mut()
                            .recv
                            .extend(bytes.iter().copied());
                        Ok(bytes.len())
                    }
                    None => Err(DarwinError::InvalidArgument {
                        call: "write to a socket whose peer is gone",
                        value: 32, // EPIPE
                    }),
                }
            }
            FdTarget::Kqueue(_) => Err(DarwinError::InvalidArgument {
                call: "write to a kqueue fd",
                value: fd as u64,
            }),
        }
    }

    /// `close(fd)`: drops the descriptor. Closing an unknown
    /// descriptor is an error.
    pub fn close(&mut self, fd: i32) -> Result<(), DarwinError> {
        self.close_target(fd).map(|_| ())
    }

    /// `close(fd)`, returning the target that was dropped so
    /// the layer can retire state keyed by it (a kqueue
    /// generation, kevent registrations). When the last
    /// descriptor of a socket closes, its peer sees EOF.
    pub fn close_target(&mut self, fd: i32) -> Result<FdTarget, DarwinError> {
        let entry = self.fds.remove(&fd).ok_or(DarwinError::InvalidArgument {
            call: "close unknown guest fd",
            value: fd as u64,
        })?;
        self.teardown(&entry.target);
        Ok(entry.target)
    }

    /// Last-descriptor teardown for a dropped target: a
    /// socket with no surviving dup tells its peer EOF.
    fn teardown(&self, target: &FdTarget) {
        if self.alias_of(target).is_some() {
            return;
        }
        if let FdTarget::Socket(sock) = target {
            let peer = sock
                .borrow()
                .peer
                .as_ref()
                .and_then(Weak::upgrade);
            if let Some(peer) = peer {
                peer.borrow_mut().peer_closed = true;
            }
        }
    }

    /// `lseek(fd, offset, whence)`: moves a regular file's
    /// offset and returns the new one. Pipes and `/dev/null`
    /// cannot seek.
    pub fn lseek(
        &mut self,
        fd: i32,
        offset: i64,
        whence: i32,
    ) -> Result<u64, DarwinError> {
        let entry = self.entry(fd)?;
        let file = match &entry.target {
            FdTarget::File(file) => file,
            _ => {
                return Err(DarwinError::InvalidArgument {
                    call: "lseek on a non-seekable fd",
                    value: fd as u64,
                })
            }
        };
        let mut state = file.borrow_mut();
        let base: i64 = match whence {
            SEEK_SET => 0,
            SEEK_CUR => state.offset as i64,
            SEEK_END => state.data.len() as i64,
            _ => {
                return Err(DarwinError::InvalidArgument {
                    call: "lseek unknown whence",
                    value: whence as u64,
                })
            }
        };
        let new = base
            .checked_add(offset)
            .filter(|v| *v >= 0)
            .ok_or(DarwinError::InvalidArgument {
                call: "lseek before the start of the file",
                value: offset as u64,
            })?;
        state.offset = new as u64;
        Ok(new as u64)
    }

    /// `ftruncate(fd, len)`: resize a regular file, zero-filling
    /// the extension. The offset is clamped into the new size.
    pub fn ftruncate(&mut self, fd: i32, len: u64) -> Result<(), DarwinError> {
        let entry = self.entry(fd)?;
        let file = match &entry.target {
            FdTarget::File(file) => file,
            _ => {
                return Err(DarwinError::InvalidArgument {
                    call: "ftruncate on a non-regular fd",
                    value: fd as u64,
                })
            }
        };
        let mut state = file.borrow_mut();
        state.data.resize(len as usize, 0);
        if state.offset > len {
            state.offset = len;
        }
        Ok(())
    }

    /// `truncate(path, len)`: resize a registered file by path.
    pub fn truncate(&mut self, path: &str, len: u64) -> Result<(), DarwinError> {
        let file = self.files.get(path).ok_or(DarwinError::InvalidArgument {
            call: "truncate unknown path",
            value: 2, // ENOENT
        })?;
        let mut state = file.borrow_mut();
        state.data.resize(len as usize, 0);
        if state.offset > len {
            state.offset = len;
        }
        Ok(())
    }

    /// `fsync(fd)`: the store is in memory, so there is nothing
    /// to flush; the call only checks the descriptor exists.
    pub fn fsync(&self, fd: i32) -> Result<(), DarwinError> {
        self.entry(fd)?;
        Ok(())
    }

    /// `dup(fd)`: a new descriptor sharing the same file
    /// description, offset included.
    pub fn dup(&mut self, fd: i32) -> Result<i32, DarwinError> {
        let entry = self.entry(fd)?;
        let cloned = FdEntry {
            target: entry.target.clone(),
            append: entry.append,
        };
        Ok(self.alloc_fd(cloned))
    }

    /// `dup2(from, to)`: `to` becomes an alias of `from`,
    /// closing whatever `to` held first; the replaced target
    /// is returned for the layer's teardown. `from == to` is
    /// a no-op that still checks `from` exists.
    pub fn dup2(
        &mut self,
        from: i32,
        to: i32,
    ) -> Result<(i32, Option<FdTarget>), DarwinError> {
        if from == to {
            self.entry(from)?;
            return Ok((to, None));
        }
        let entry = self.entry(from)?;
        let cloned = FdEntry {
            target: entry.target.clone(),
            append: entry.append,
        };
        let replaced = self.fds.remove(&to).map(|e| e.target);
        self.fds.insert(to, cloned);
        if let Some(old) = &replaced {
            self.teardown(old);
        }
        Ok((to, replaced))
    }

    /// `pipe()`: a read end and a write end over one shared
    /// buffer, in that order.
    pub fn pipe(&mut self) -> (i32, i32) {
        let buffer: Rc<RefCell<VecDeque<u8>>> =
            Rc::new(RefCell::new(VecDeque::new()));
        let read = self.alloc_fd(FdEntry {
            target: FdTarget::PipeRead(Rc::clone(&buffer)),
            append: false,
        });
        let write = self.alloc_fd(FdEntry {
            target: FdTarget::PipeWrite(buffer),
            append: false,
        });
        (read, write)
    }

    fn socket_of(
        &self,
        fd: i32,
    ) -> Result<Rc<RefCell<SocketState>>, DarwinError> {
        match self.fds.get(&fd).map(|e| &e.target) {
            Some(FdTarget::Socket(sock)) => Ok(Rc::clone(sock)),
            _ => Err(DarwinError::InvalidArgument {
                call: "socket operation on a non-socket fd",
                value: fd as u64,
            }),
        }
    }

    /// `socket(domain, type)`: a new unconnected socket.
    /// Domains are AF_UNIX (1), AF_INET (2), AF_INET6 (30);
    /// types SOCK_STREAM (1) and SOCK_DGRAM (2).
    pub fn socket(&mut self, domain: i32, type_: i32) -> Result<i32, DarwinError> {
        if !matches!(domain, 1 | 2 | 30) {
            return Err(DarwinError::InvalidArgument {
                call: "socket unknown domain",
                value: 47, // EAFNOSUPPORT
            });
        }
        let stream = match type_ {
            1 => true,
            2 => false,
            _ => {
                return Err(DarwinError::InvalidArgument {
                    call: "socket unknown type",
                    value: type_ as u64,
                })
            }
        };
        Ok(self.alloc_fd(FdEntry {
            target: FdTarget::Socket(Rc::new(RefCell::new(
                SocketState::new(stream),
            ))),
            append: false,
        }))
    }

    /// `socketpair()`: two connected stream sockets.
    pub fn socketpair(&mut self) -> (i32, i32) {
        let a = Rc::new(RefCell::new(SocketState::new(true)));
        let b = Rc::new(RefCell::new(SocketState::new(true)));
        a.borrow_mut().phase = SocketPhase::Connected;
        b.borrow_mut().phase = SocketPhase::Connected;
        a.borrow_mut().peer = Some(Rc::downgrade(&b));
        b.borrow_mut().peer = Some(Rc::downgrade(&a));
        let fa = self.alloc_fd(FdEntry {
            target: FdTarget::Socket(a),
            append: false,
        });
        let fb = self.alloc_fd(FdEntry {
            target: FdTarget::Socket(b),
            append: false,
        });
        (fa, fb)
    }

    /// `bind(fd, addr)`: record the address bytes a later
    /// `connect` matches against. Binding does not arm the
    /// kevent filters; only connect/listen do.
    pub fn bind(&mut self, fd: i32, addr: &[u8]) -> Result<(), DarwinError> {
        let sock = self.socket_of(fd)?;
        let mut sock = sock.borrow_mut();
        if sock.bound.is_some() {
            return Err(DarwinError::InvalidArgument {
                call: "bind on a bound socket",
                value: 22, // EINVAL
            });
        }
        sock.bound = Some(addr.to_vec());
        Ok(())
    }

    /// `listen(fd, backlog)`: arm the socket as a listener.
    /// From here its read filter reports pending connections.
    pub fn listen(&mut self, fd: i32) -> Result<(), DarwinError> {
        let sock = self.socket_of(fd)?;
        let mut sock = sock.borrow_mut();
        if sock.phase == SocketPhase::Connected {
            return Err(DarwinError::InvalidArgument {
                call: "listen on a connected socket",
                value: 22, // EINVAL
            });
        }
        sock.phase = SocketPhase::Listening;
        Ok(())
    }

    /// `connect(fd, addr)`: pair with the listening socket
    /// bound to the same address bytes. The listener queues
    /// a fresh accepted socket; both sides are connected, so
    /// filters armed before the connect now report writable.
    /// No listener is ECONNREFUSED and the socket stays
    /// unconnected (and quiet).
    pub fn connect(&mut self, fd: i32, addr: &[u8]) -> Result<(), DarwinError> {
        let sock = self.socket_of(fd)?;
        {
            let state = sock.borrow();
            if state.phase == SocketPhase::Connected {
                return Err(DarwinError::InvalidArgument {
                    call: "connect on a connected socket",
                    value: 56, // EISCONN
                });
            }
            if state.phase == SocketPhase::Listening {
                return Err(DarwinError::InvalidArgument {
                    call: "connect on a listening socket",
                    value: 22, // EINVAL
                });
            }
        }
        let listener = self
            .fds
            .values()
            .filter_map(|e| match &e.target {
                FdTarget::Socket(s) => Some(Rc::clone(s)),
                _ => None,
            })
            .find(|s| {
                let s = s.borrow();
                s.phase == SocketPhase::Listening
                    && s.bound.as_deref() == Some(addr)
            })
            .ok_or(DarwinError::InvalidArgument {
                call: "connect with no listener at the address",
                value: 61, // ECONNREFUSED
            })?;
        let accepted = Rc::new(RefCell::new(SocketState::new(
            sock.borrow().stream,
        )));
        accepted.borrow_mut().phase = SocketPhase::Connected;
        accepted.borrow_mut().peer = Some(Rc::downgrade(&sock));
        {
            let mut state = sock.borrow_mut();
            state.phase = SocketPhase::Connected;
            state.peer = Some(Rc::downgrade(&accepted));
        }
        listener.borrow_mut().pending.push_back(accepted);
        Ok(())
    }

    /// `accept(fd)`: take the next pending connection as a
    /// new descriptor. None pending is EAGAIN (35).
    pub fn accept(&mut self, fd: i32) -> Result<i32, DarwinError> {
        let sock = self.socket_of(fd)?;
        let accepted = {
            let mut state = sock.borrow_mut();
            if state.phase != SocketPhase::Listening {
                return Err(DarwinError::InvalidArgument {
                    call: "accept on a non-listening socket",
                    value: 22, // EINVAL
                });
            }
            state.pending.pop_front().ok_or(DarwinError::InvalidArgument {
                call: "accept with no pending connection",
                value: 35, // EAGAIN
            })?
        };
        Ok(self.alloc_fd(FdEntry {
            target: FdTarget::Socket(accepted),
            append: false,
        }))
    }

    /// `shutdown(fd, how)`: 0 read, 1 write, 2 both. A write
    /// shutdown gives the peer EOF; a read shutdown drains
    /// what is queued.
    pub fn shutdown(&mut self, fd: i32, how: i32) -> Result<(), DarwinError> {
        let sock = self.socket_of(fd)?;
        let peer = {
            let mut state = sock.borrow_mut();
            match how {
                0 => state.recv.clear(),
                1 => state.write_shutdown = true,
                2 => {
                    state.recv.clear();
                    state.write_shutdown = true;
                }
                _ => {
                    return Err(DarwinError::InvalidArgument {
                        call: "shutdown unknown how",
                        value: how as u64,
                    })
                }
            }
            if how == 0 {
                None
            } else {
                state.peer.as_ref().and_then(Weak::upgrade)
            }
        };
        if let Some(peer) = peer {
            peer.borrow_mut().peer_closed = true;
        }
        Ok(())
    }

    /// The connection phase behind a descriptor, for probes.
    pub fn socket_phase(&self, fd: i32) -> Option<SocketPhase> {
        match self.fds.get(&fd).map(|e| &e.target) {
            Some(FdTarget::Socket(sock)) => Some(sock.borrow().phase),
            _ => None,
        }
    }

    /// `fstat(fd)`: size and mode of the descriptor's file.
    pub fn fstat(&self, fd: i32) -> Result<GuestStat, DarwinError> {
        let entry = self.entry(fd)?;
        match &entry.target {
            FdTarget::File(file) => Ok(GuestStat {
                size: file.borrow().data.len() as u64,
                mode: REGULAR_FILE_MODE,
            }),
            FdTarget::PipeRead(buffer) | FdTarget::PipeWrite(buffer) => {
                Ok(GuestStat {
                    size: buffer.borrow().len() as u64,
                    mode: 0o010644, // S_IFIFO | 0644
                })
            }
            FdTarget::Null => Ok(GuestStat {
                size: 0,
                mode: NULL_DEVICE_MODE,
            }),
            FdTarget::Dir(_) => Ok(GuestStat {
                size: 0,
                mode: 0o040755, // S_IFDIR | 0755
            }),
            FdTarget::Socket(sock) => Ok(GuestStat {
                size: sock.borrow().recv.len() as u64,
                mode: 0o140666, // S_IFSOCK | 0666
            }),
            FdTarget::Kqueue(_) => Ok(GuestStat {
                size: 0,
                mode: 0o020666, // character device shape
            }),
        }
    }

    /// `stat(path)`: size and mode of a registered file or
    /// directory.
    pub fn stat(&self, path: &str) -> Result<GuestStat, DarwinError> {
        if path == "/dev/null" {
            return Ok(GuestStat {
                size: 0,
                mode: NULL_DEVICE_MODE,
            });
        }
        if self.dirs.contains_key(path) {
            return Ok(GuestStat {
                size: 0,
                mode: 0o040755, // S_IFDIR | 0755
            });
        }
        let file = self.files.get(path).ok_or(DarwinError::InvalidArgument {
            call: "stat unknown path",
            value: 2, // ENOENT
        })?;
        Ok(GuestStat {
            size: file.borrow().data.len() as u64,
            mode: REGULAR_FILE_MODE,
        })
    }
}

impl Default for GuestFdTable {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn table_with_file() -> GuestFdTable {
        let mut table = GuestFdTable::new();
        table.add_file("/test.txt", b"0123456789");
        table
    }

    #[test]
    fn open_read_seek_close_round_trip() {
        let mut table = table_with_file();
        let fd = table.open("/test.txt", O_RDONLY).unwrap();
        assert_eq!(fd, 3);
        assert_eq!(table.read(fd, 4).unwrap(), b"0123");
        assert_eq!(table.lseek(fd, 0, SEEK_SET).unwrap(), 0);
        assert_eq!(table.read(fd, 10).unwrap(), b"0123456789");
        assert_eq!(table.read(fd, 10).unwrap(), b"");
        assert_eq!(table.lseek(fd, -2, SEEK_END).unwrap(), 8);
        assert_eq!(table.read(fd, 10).unwrap(), b"89");
        table.close(fd).unwrap();
        assert!(table.close(fd).is_err());
        assert_eq!(table.open_count(), 0);
    }

    #[test]
    fn open_missing_path_errors_and_creat_makes_one() {
        let mut table = table_with_file();
        assert!(table.open("/nope.txt", O_RDONLY).is_err());
        let fd = table.open("/new.txt", O_CREAT | O_RDWR).unwrap();
        assert_eq!(table.write(fd, b"hello").unwrap(), 5);
        assert_eq!(table.lseek(fd, 0, SEEK_SET).unwrap(), 0);
        assert_eq!(table.read(fd, 5).unwrap(), b"hello");
        assert_eq!(table.file_bytes("/new.txt").unwrap(), b"hello");
        assert!(table.open("/new.txt", O_CREAT | O_EXCL).is_err());
    }

    #[test]
    fn write_truncate_and_ftruncate_resize() {
        let mut table = table_with_file();
        let fd = table.open("/test.txt", O_RDWR).unwrap();
        table.ftruncate(fd, 4).unwrap();
        assert_eq!(table.fstat(fd).unwrap().size, 4);
        assert_eq!(table.read(fd, 10).unwrap(), b"0123");
        table.ftruncate(fd, 8).unwrap();
        assert_eq!(table.file_bytes("/test.txt").unwrap(), b"0123\0\0\0\0");
        table.truncate("/test.txt", 2).unwrap();
        assert_eq!(table.file_bytes("/test.txt").unwrap(), b"01");
        table.close(fd).unwrap();
    }

    #[test]
    fn dup_shares_the_offset_and_dup2_aliases() {
        let mut table = table_with_file();
        let fd = table.open("/test.txt", O_RDONLY).unwrap();
        let dup = table.dup(fd).unwrap();
        assert_eq!(table.read(fd, 3).unwrap(), b"012");
        // The alias sees the shared offset: the next read
        // continues at 3, not at 0.
        assert_eq!(table.read(dup, 3).unwrap(), b"345");
        let target = table.open("/other.txt", O_CREAT | O_RDWR).unwrap();
        assert_eq!(table.dup2(fd, target).unwrap().0, target);
        assert_eq!(table.read(target, 2).unwrap(), b"67");
        table.close(fd).unwrap();
        table.close(dup).unwrap();
        table.close(target).unwrap();
    }

    #[test]
    fn pipe_carries_bytes_and_reads_empty_as_zero() {
        let mut table = GuestFdTable::new();
        let (read, write) = table.pipe();
        assert_eq!(table.read(read, 4).unwrap(), b"");
        assert_eq!(table.write(write, b"abcd").unwrap(), 4);
        assert_eq!(table.fstat(read).unwrap().size, 4);
        assert_eq!(table.read(read, 2).unwrap(), b"ab");
        assert_eq!(table.read(read, 10).unwrap(), b"cd");
        assert_eq!(table.read(read, 1).unwrap(), b"");
        assert!(table.lseek(read, 0, SEEK_SET).is_err());
        assert!(table.read(write, 1).is_err());
        assert!(table.write(read, b"x").is_err());
    }

    #[test]
    fn openat_resolves_against_cwd_and_dirfd() {
        let mut table = table_with_file();
        // AT_FDCWD: the relative path is looked up as given.
        let fd = table.open_at(AT_FDCWD, "/test.txt", O_RDONLY).unwrap();
        assert_eq!(table.read(fd, 4).unwrap(), b"0123");
        table.close(fd).unwrap();
        // A directory fd anchors a relative path.
        table.add_dir("/data", &["a.txt", "sub/"]);
        table.add_file("/data/a.txt", b"abc");
        let dirfd = table.open("/data", O_RDONLY).unwrap();
        let fd2 = table.open_at(dirfd, "a.txt", O_RDONLY).unwrap();
        assert_eq!(table.read(fd2, 3).unwrap(), b"abc");
        // A non-directory dirfd is rejected.
        let filefd = table.open("/test.txt", O_RDONLY).unwrap();
        assert!(table.open_at(filefd, "a.txt", O_RDONLY).is_err());
        // fstatat follows the same resolution.
        assert_eq!(
            table.stat_at(dirfd, "a.txt").unwrap().size,
            3
        );
        assert_eq!(
            table.stat_at(AT_FDCWD, "/data").unwrap().mode,
            0o040755
        );
        table.close(dirfd).unwrap();
        table.close(fd2).unwrap();
        table.close(filefd).unwrap();
    }

    #[test]
    fn readv_and_writev_move_iovecs_in_order() {
        let mut table = table_with_file();
        let fd = table.open("/test.txt", O_RDONLY).unwrap();
        let chunks = table.readv(fd, &[3, 3, 10]).unwrap();
        assert_eq!(chunks, vec![b"012".to_vec(), b"345".to_vec(), b"6789".to_vec()]);
        // A short read stops the vector: the next iovec is not read.
        // Opens of one path share the file offset, so seek back
        // to the start first.
        let fd2 = table.open("/test.txt", O_RDONLY).unwrap();
        table.lseek(fd2, 0, SEEK_SET).unwrap();
        let chunks = table.readv(fd2, &[8, 8]).unwrap();
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0], b"01234567".to_vec());
        assert_eq!(chunks[1], b"89".to_vec());
        let wfd = table.open("/out.txt", O_CREAT | O_RDWR).unwrap();
        assert_eq!(
            table.writev(wfd, &[b"foo", b"bar", b"baz"]).unwrap(),
            9
        );
        assert_eq!(table.file_bytes("/out.txt").unwrap(), b"foobarbaz");
        table.close(fd).unwrap();
        table.close(fd2).unwrap();
        table.close(wfd).unwrap();
    }

    #[test]
    fn getdirentries64_packs_dirents_and_tracks_position() {
        let mut table = table_with_file();
        table.add_dir("/data", &["a.txt", "b.txt", "sub/"]);
        let fd = table.open("/data", O_RDONLY).unwrap();
        // A record for "a.txt" is 32 bytes (21 + 6, rounded up).
        let (bytes, pos) = table.getdirentries64(fd, 32).unwrap();
        assert_eq!(bytes.len(), 32);
        assert_eq!(pos, 1);
        let ino = u64::from_le_bytes(bytes[0..8].try_into().unwrap());
        assert_ne!(ino, 0);
        assert_eq!(u64::from_le_bytes(bytes[8..16].try_into().unwrap()), 1);
        assert_eq!(u16::from_le_bytes(bytes[16..18].try_into().unwrap()), 32);
        assert_eq!(u16::from_le_bytes(bytes[18..20].try_into().unwrap()), 5);
        assert_eq!(bytes[20], DT_REG);
        assert_eq!(&bytes[21..26], b"a.txt");
        assert_eq!(bytes[26], 0);
        // The rest fits in one call; the subdirectory has DT_DIR.
        let (rest, pos) = table.getdirentries64(fd, 4096).unwrap();
        assert_eq!(pos, 3);
        assert_eq!(rest.len(), 64);
        assert_eq!(rest[20], DT_REG); // b.txt
        assert_eq!(rest[32 + 20], DT_DIR); // sub/
        // At the end, nothing more comes back.
        let (empty, pos) = table.getdirentries64(fd, 4096).unwrap();
        assert!(empty.is_empty());
        assert_eq!(pos, 3);
        // A buffer too small for one record returns nothing.
        let fd2 = table.open("/data", O_RDONLY).unwrap();
        let (tiny, pos) = table.getdirentries64(fd2, 16).unwrap();
        assert!(tiny.is_empty());
        assert_eq!(pos, 0);
        // Reading a directory fd as a file, and listing a file
        // fd as a directory, are both errors.
        assert!(table.read(fd, 4).is_err());
        let filefd = table.open("/test.txt", O_RDONLY).unwrap();
        assert!(table.getdirentries64(filefd, 4096).is_err());
        table.close(fd).unwrap();
        table.close(fd2).unwrap();
        table.close(filefd).unwrap();
    }

    #[test]
    fn dev_null_and_fsync() {
        let mut table = GuestFdTable::new();
        let fd = table.open("/dev/null", O_WRONLY).unwrap();
        assert_eq!(table.write(fd, b"junk").unwrap(), 4);
        assert_eq!(table.read(fd, 4).unwrap(), b"");
        assert_eq!(table.fstat(fd).unwrap().mode, NULL_DEVICE_MODE);
        table.fsync(fd).unwrap();
        assert!(table.fsync(99).is_err());
        assert_eq!(table.stat("/dev/null").unwrap().mode, NULL_DEVICE_MODE);
        assert!(table.stat("/nope.txt").is_err());
    }
}
