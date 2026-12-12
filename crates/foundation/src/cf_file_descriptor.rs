//! CFFileDescriptor: a CoreFoundation object wrapping a native
//! file descriptor for run-loop readiness callbacks.
//!
//! `create` duplicates the descriptor it is given with
//! `dup(2)`, whatever kind of descriptor it is: regular file,
//! pipe, or socket. The object owns the duplicate, so closing
//! the caller's original leaves the descriptor readable through
//! `native_descriptor`. A descriptor that cannot be duplicated
//! (negative, or not open) is refused with a typed error
//! instead of producing an object that faults on first use.
//!
//! Readiness callbacks are one-shot, matching CFFileDescriptor:
//! `enable_callbacks` arms the read and/or write callback, and
//! when the run-loop source fires a callback type it disarms
//! that type until the caller enables it again.
//! `invalidate` disarms everything and marks the object invalid;
//! with `close_on_invalidate` it also closes the duplicate at
//! once, otherwise the duplicate stays open until the last
//! reference is dropped.

use std::cell::RefCell;
use std::fmt;
use std::os::unix::io::{FromRawFd, OwnedFd, RawFd};
use std::rc::Rc;

/// Callback-type flags, the `CFOptionFlags` values of
/// `kCFFileDescriptorReadCallBack` and
/// `kCFFileDescriptorWriteCallBack`.
pub const CF_FILE_DESCRIPTOR_READ_CALLBACK: u64 = 1;
pub const CF_FILE_DESCRIPTOR_WRITE_CALLBACK: u64 = 2;

const KNOWN_CALLBACKS: u64 = CF_FILE_DESCRIPTOR_READ_CALLBACK | CF_FILE_DESCRIPTOR_WRITE_CALLBACK;

/// The `CFFileDescriptorContext` shape: a version and an opaque
/// info value handed back to the callout. Retain/release/
/// copy-description hooks have no host analog here; the info
/// value is carried verbatim.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CFFileDescriptorContext {
    pub version: i64,
    pub info: usize,
}

/// The callout: invoked with the callback types that fired and
/// the context info value.
pub type CFFileDescriptorCallBack = Box<dyn FnMut(u64, usize)>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CFFileDescriptorError {
    /// The descriptor given to `create` could not be
    /// duplicated; `errno` is the `dup(2)` failure (EBADF for
    /// a descriptor that is not open).
    InvalidDescriptor { fd: RawFd, errno: i32 },
    /// Callback flags outside the read/write pair.
    UnknownCallbackFlags(u64),
    /// The descriptor was invalidated; its run-loop source can
    /// no longer fire.
    Invalidated,
}

impl fmt::Display for CFFileDescriptorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidDescriptor { fd, errno } => {
                write!(f, "cannot duplicate descriptor {fd}: errno {errno}")
            }
            Self::UnknownCallbackFlags(flags) => {
                write!(f, "unknown callback flags {flags:#x}")
            }
            Self::Invalidated => write!(f, "file descriptor is invalidated"),
        }
    }
}

impl std::error::Error for CFFileDescriptorError {}

struct Inner {
    /// The duplicated descriptor this object owns. `None` once
    /// closed by an invalidate with `close_on_invalidate`.
    fd: Option<OwnedFd>,
    close_on_invalidate: bool,
    valid: bool,
    enabled_callbacks: u64,
    callout: Option<CFFileDescriptorCallBack>,
    context: CFFileDescriptorContext,
}

/// A CFFileDescriptor. Cloning retains the same object, as
/// `CFRetain` does; the duplicate closes when the last
/// reference drops (or at invalidate, when created with
/// `close_on_invalidate`).
#[derive(Clone)]
pub struct CFFileDescriptor {
    inner: Rc<RefCell<Inner>>,
}

impl fmt::Debug for CFFileDescriptor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let inner = self.inner.borrow();
        f.debug_struct("CFFileDescriptor")
            .field("native_descriptor", &native_fd(&inner))
            .field("valid", &inner.valid)
            .field("enabled_callbacks", &inner.enabled_callbacks)
            .finish()
    }
}

fn native_fd(inner: &Inner) -> RawFd {
    use std::os::unix::io::AsRawFd;
    inner.fd.as_ref().map_or(-1, |fd| fd.as_raw_fd())
}

impl CFFileDescriptor {
    /// `CFFileDescriptorCreate`: duplicate `fd` and wrap the
    /// duplicate. The caller keeps ownership of the original
    /// and may close it immediately; reads through
    /// `native_descriptor` keep working, including on regular
    /// files.
    pub fn create(
        fd: RawFd,
        close_on_invalidate: bool,
        callout: Option<CFFileDescriptorCallBack>,
        context: CFFileDescriptorContext,
    ) -> Result<Self, CFFileDescriptorError> {
        // SAFETY: dup either returns a new descriptor this
        // object owns outright or fails with -1/errno; the
        // caller's descriptor is never adopted.
        let dup = unsafe { libc::dup(fd) };
        if dup < 0 {
            let errno = std::io::Error::last_os_error()
                .raw_os_error()
                .unwrap_or(libc::EBADF);
            return Err(CFFileDescriptorError::InvalidDescriptor { fd, errno });
        }
        // SAFETY: dup just returned this descriptor and nothing
        // else owns it.
        let owned = unsafe { OwnedFd::from_raw_fd(dup) };
        Ok(Self {
            inner: Rc::new(RefCell::new(Inner {
                fd: Some(owned),
                close_on_invalidate,
                valid: true,
                enabled_callbacks: 0,
                callout,
                context,
            })),
        })
    }

    /// `CFFileDescriptorGetNativeDescriptor`: the duplicate's
    /// descriptor number, stable while it is open, -1 once an
    /// invalidate with `close_on_invalidate` has closed it.
    /// It is never the caller's original number by contract,
    /// though the kernel may reuse a just-closed number.
    pub fn native_descriptor(&self) -> RawFd {
        native_fd(&self.inner.borrow())
    }

    /// `CFFileDescriptorGetContext`.
    pub fn context(&self) -> CFFileDescriptorContext {
        self.inner.borrow().context
    }

    /// `CFFileDescriptorIsValid`.
    pub fn is_valid(&self) -> bool {
        self.inner.borrow().valid
    }

    /// `CFFileDescriptorInvalidate`: disarm all callbacks and
    /// mark invalid; close the duplicate now when created with
    /// `close_on_invalidate`. Idempotent; returns whether this
    /// call was the one that invalidated.
    pub fn invalidate(&self) -> bool {
        let mut inner = self.inner.borrow_mut();
        if !inner.valid {
            return false;
        }
        inner.valid = false;
        inner.enabled_callbacks = 0;
        if inner.close_on_invalidate {
            inner.fd = None;
        }
        true
    }

    /// `CFFileDescriptorEnableCallBacks`: arm the read and/or
    /// write callback. Arming an invalidated descriptor is
    /// recorded nowhere; it stays disarmed.
    pub fn enable_callbacks(&self, flags: u64) -> Result<(), CFFileDescriptorError> {
        if flags & !KNOWN_CALLBACKS != 0 {
            return Err(CFFileDescriptorError::UnknownCallbackFlags(flags));
        }
        let mut inner = self.inner.borrow_mut();
        if inner.valid {
            inner.enabled_callbacks |= flags;
        }
        Ok(())
    }

    /// `CFFileDescriptorDisableCallBacks`.
    pub fn disable_callbacks(&self, flags: u64) -> Result<(), CFFileDescriptorError> {
        if flags & !KNOWN_CALLBACKS != 0 {
            return Err(CFFileDescriptorError::UnknownCallbackFlags(flags));
        }
        self.inner.borrow_mut().enabled_callbacks &= !flags;
        Ok(())
    }

    /// The callback types currently armed.
    pub fn enabled_callbacks(&self) -> u64 {
        self.inner.borrow().enabled_callbacks
    }

    /// `CFFileDescriptorCreateRunLoopSource`: a source at the
    /// given run-loop order that polls the duplicate for the
    /// armed callback types. The source shares this object's
    /// state, so invalidating the descriptor invalidates the
    /// source.
    pub fn create_run_loop_source(&self, order: i64) -> CFFileDescriptorRunLoopSource {
        CFFileDescriptorRunLoopSource {
            descriptor: self.clone(),
            order,
        }
    }
}

/// The run-loop source shape for a CFFileDescriptor: an order
/// plus the descriptor it watches. `poll_and_fire` is the
/// run loop's turn: wait up to `timeout_ms` for an armed
/// callback type to become ready, fire the callout once with
/// the types that fired, and disarm those types (one-shot).
#[derive(Debug, Clone)]
pub struct CFFileDescriptorRunLoopSource {
    descriptor: CFFileDescriptor,
    order: i64,
}

impl CFFileDescriptorRunLoopSource {
    pub fn order(&self) -> i64 {
        self.order
    }

    pub fn descriptor(&self) -> &CFFileDescriptor {
        &self.descriptor
    }

    pub fn is_valid(&self) -> bool {
        self.descriptor.is_valid()
    }

    /// Poll once and fire. Returns the callback types that
    /// fired (0 when nothing was ready within the timeout or
    /// no callback type is armed). An invalidated descriptor
    /// is a typed refusal, never a silent fire.
    pub fn poll_and_fire(&self, timeout_ms: i32) -> Result<u64, CFFileDescriptorError> {
        let (fd, enabled) = {
            let inner = self.descriptor.inner.borrow();
            if !inner.valid {
                return Err(CFFileDescriptorError::Invalidated);
            }
            (native_fd(&inner), inner.enabled_callbacks)
        };
        if enabled == 0 || fd < 0 {
            return Ok(0);
        }
        let mut events: libc::c_short = 0;
        if enabled & CF_FILE_DESCRIPTOR_READ_CALLBACK != 0 {
            events |= libc::POLLIN;
        }
        if enabled & CF_FILE_DESCRIPTOR_WRITE_CALLBACK != 0 {
            events |= libc::POLLOUT;
        }
        let mut poll_fd = libc::pollfd {
            fd,
            events,
            revents: 0,
        };
        // SAFETY: poll_fd is a valid single pollfd for the
        // duration of the call.
        let ready = unsafe { libc::poll(&mut poll_fd, 1, timeout_ms) };
        if ready <= 0 {
            return Ok(0);
        }
        let mut fired = 0u64;
        if poll_fd.revents & (libc::POLLIN | libc::POLLHUP | libc::POLLERR) != 0
            && enabled & CF_FILE_DESCRIPTOR_READ_CALLBACK != 0
        {
            fired |= CF_FILE_DESCRIPTOR_READ_CALLBACK;
        }
        if poll_fd.revents & (libc::POLLOUT | libc::POLLERR) != 0
            && enabled & CF_FILE_DESCRIPTOR_WRITE_CALLBACK != 0
        {
            fired |= CF_FILE_DESCRIPTOR_WRITE_CALLBACK;
        }
        if fired == 0 {
            return Ok(0);
        }
        // One-shot: disarm what fired before the callout runs,
        // so a callout that re-enables is the final state.
        let (mut callout, info) = {
            let mut inner = self.descriptor.inner.borrow_mut();
            if !inner.valid {
                return Err(CFFileDescriptorError::Invalidated);
            }
            inner.enabled_callbacks &= !fired;
            (inner.callout.take(), inner.context.info)
        };
        if let Some(callout) = callout.as_mut() {
            callout(fired, info);
        }
        if let Some(callout) = callout {
            self.descriptor.inner.borrow_mut().callout = Some(callout);
        }
        Ok(fired)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Seek, SeekFrom, Write};
    use std::os::unix::io::AsRawFd;

    fn temp_file(contents: &[u8]) -> std::fs::File {
        let path = std::env::temp_dir().join(format!(
            "cf-file-descriptor-probe-{}-{:p}",
            std::process::id(),
            contents
        ));
        let mut file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&path)
            .unwrap();
        file.write_all(contents).unwrap();
        file.seek(SeekFrom::Start(0)).unwrap();
        let _ = std::fs::remove_file(&path);
        file
    }

    fn read_all(fd: RawFd) -> Vec<u8> {
        // SAFETY: the descriptor is open and owned by the
        // CFFileDescriptor for the whole read; ManuallyDrop
        // keeps this borrow from closing it.
        let mut file = std::mem::ManuallyDrop::new(unsafe { std::fs::File::from_raw_fd(fd) });
        let mut buf = Vec::new();
        file.read_to_end(&mut buf).unwrap();
        buf
    }

    #[test]
    fn create_duplicates_regular_file_and_survives_original_close() {
        let original = temp_file(b"bundled asset bytes");
        let descriptor = CFFileDescriptor::create(
            original.as_raw_fd(),
            true,
            None,
            CFFileDescriptorContext::default(),
        )
        .unwrap();
        assert!(descriptor.is_valid());
        let native = descriptor.native_descriptor();
        assert!(native >= 0);
        assert_ne!(native, original.as_raw_fd());
        // Identity is stable across calls.
        assert_eq!(descriptor.native_descriptor(), native);

        drop(original);
        // The duplicate shares the open file description, so
        // the contents are still readable after the original
        // is closed. This is the round 52 fault: a dup that
        // only knew sockets returned NULL here.
        assert_eq!(read_all(native), b"bundled asset bytes");
    }

    #[test]
    fn invalid_descriptor_is_refused_typed() {
        for fd in [-1, -42] {
            let err = CFFileDescriptor::create(fd, false, None, CFFileDescriptorContext::default())
                .unwrap_err();
            assert_eq!(
                err,
                CFFileDescriptorError::InvalidDescriptor {
                    fd,
                    errno: libc::EBADF
                }
            );
        }
        // A descriptor number that was open and is now closed.
        let file = temp_file(b"x");
        let closed = file.as_raw_fd();
        drop(file);
        // The number may have been reused by the harness; only
        // assert the refusal when dup would actually fail.
        // SAFETY: F_GETFD on a possibly-closed descriptor is
        // the check itself.
        if unsafe { libc::fcntl(closed, libc::F_GETFD) } < 0 {
            assert!(matches!(
                CFFileDescriptor::create(
                    closed,
                    false,
                    None,
                    CFFileDescriptorContext::default()
                ),
                Err(CFFileDescriptorError::InvalidDescriptor { fd, .. }) if fd == closed
            ));
        }
    }

    #[test]
    fn invalidate_closes_only_when_asked_and_is_idempotent() {
        let original = temp_file(b"data");
        let closing = CFFileDescriptor::create(
            original.as_raw_fd(),
            true,
            None,
            CFFileDescriptorContext::default(),
        )
        .unwrap();
        let keeping = CFFileDescriptor::create(
            original.as_raw_fd(),
            false,
            None,
            CFFileDescriptorContext::default(),
        )
        .unwrap();
        drop(original);

        assert!(closing.invalidate());
        assert!(!closing.is_valid());
        assert_eq!(closing.native_descriptor(), -1);
        assert!(!closing.invalidate());

        assert!(keeping.invalidate());
        assert!(!keeping.is_valid());
        // Not close-on-invalidate: the duplicate stays open
        // until the last reference drops.
        assert!(keeping.native_descriptor() >= 0);
        assert_eq!(read_all(keeping.native_descriptor()), b"data");
    }

    #[test]
    fn callbacks_arm_disarm_and_fire_one_shot() {
        let mut pipe_fds = [0 as RawFd; 2];
        // SAFETY: pipe_fds is a valid two-element array.
        assert_eq!(unsafe { libc::pipe(pipe_fds.as_mut_ptr()) }, 0);
        let (read_end, write_end) = (pipe_fds[0], pipe_fds[1]);

        let fired = Rc::new(RefCell::new(Vec::new()));
        let fired_in_callout = Rc::clone(&fired);
        let descriptor = CFFileDescriptor::create(
            read_end,
            true,
            Some(Box::new(move |types, info| {
                fired_in_callout.borrow_mut().push((types, info));
            })),
            CFFileDescriptorContext {
                version: 0,
                info: 7,
            },
        )
        .unwrap();
        // SAFETY: read_end is ours and the descriptor holds
        // its own duplicate.
        unsafe { libc::close(read_end) };
        assert_eq!(descriptor.context().info, 7);

        let source = descriptor.create_run_loop_source(0);
        assert_eq!(source.order(), 0);
        assert!(source.is_valid());

        // Nothing armed: poll does not fire even with data.
        // SAFETY: write_end is open; one byte fits the pipe.
        assert_eq!(
            unsafe { libc::write(write_end, b"x".as_ptr().cast(), 1) },
            1
        );
        assert_eq!(source.poll_and_fire(0).unwrap(), 0);
        assert!(fired.borrow().is_empty());

        descriptor
            .enable_callbacks(CF_FILE_DESCRIPTOR_READ_CALLBACK | CF_FILE_DESCRIPTOR_WRITE_CALLBACK)
            .unwrap();
        assert_eq!(
            descriptor.enabled_callbacks(),
            CF_FILE_DESCRIPTOR_READ_CALLBACK | CF_FILE_DESCRIPTOR_WRITE_CALLBACK
        );
        descriptor
            .disable_callbacks(CF_FILE_DESCRIPTOR_WRITE_CALLBACK)
            .unwrap();
        assert_eq!(
            descriptor.enabled_callbacks(),
            CF_FILE_DESCRIPTOR_READ_CALLBACK
        );
        assert_eq!(
            descriptor.enable_callbacks(4),
            Err(CFFileDescriptorError::UnknownCallbackFlags(4))
        );

        // Armed read callback fires once with the context info,
        // then disarms itself.
        assert_eq!(
            source.poll_and_fire(1000).unwrap(),
            CF_FILE_DESCRIPTOR_READ_CALLBACK
        );
        assert_eq!(*fired.borrow(), vec![(CF_FILE_DESCRIPTOR_READ_CALLBACK, 7)]);
        assert_eq!(descriptor.enabled_callbacks(), 0);
        assert_eq!(source.poll_and_fire(0).unwrap(), 0);

        // Re-arming fires again; invalidate disarms and the
        // source refuses typed afterwards.
        descriptor
            .enable_callbacks(CF_FILE_DESCRIPTOR_READ_CALLBACK)
            .unwrap();
        assert!(descriptor.invalidate());
        assert_eq!(descriptor.enabled_callbacks(), 0);
        assert!(!source.is_valid());
        assert_eq!(
            source.poll_and_fire(0),
            Err(CFFileDescriptorError::Invalidated)
        );
        // Arming after invalidate does not resurrect it.
        descriptor
            .enable_callbacks(CF_FILE_DESCRIPTOR_READ_CALLBACK)
            .unwrap();
        assert_eq!(descriptor.enabled_callbacks(), 0);

        // SAFETY: write_end is still ours to close.
        unsafe { libc::close(write_end) };
    }

    #[test]
    fn regular_file_source_reports_readable() {
        let original = temp_file(b"asset");
        let descriptor = CFFileDescriptor::create(
            original.as_raw_fd(),
            true,
            None,
            CFFileDescriptorContext::default(),
        )
        .unwrap();
        drop(original);
        descriptor
            .enable_callbacks(CF_FILE_DESCRIPTOR_READ_CALLBACK)
            .unwrap();
        let source = descriptor.create_run_loop_source(3);
        assert_eq!(source.order(), 3);
        assert_eq!(
            source.poll_and_fire(1000).unwrap(),
            CF_FILE_DESCRIPTOR_READ_CALLBACK
        );
    }
}
