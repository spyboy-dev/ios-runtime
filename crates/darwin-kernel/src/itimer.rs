//! Darwin `setitimer` / `getitimer` (syscalls 83 / 86).
//!
//! Semantics follow XNU's `kern_time.c` shape, cross-checked
//! against the iDroid oracle's behaviour notes (GPL-3.0,
//! oracle only: no code taken, this is our own implementation):
//!
//! - The selector is unsigned: anything above `ITIMER_PROF`
//!   (including a negative `int` seen as `u32`) is `EINVAL`.
//!   The selector is checked before any copy, so a bad
//!   selector touches neither user buffer.
//! - Copy order in `setitimer`: copy the new value in first
//!   (fault => `EFAULT`, the old-value buffer is not
//!   written), then copy the old value out (fault =>
//!   `EFAULT`, the timer is unchanged), then validate the
//!   new value (invalid => `EINVAL`, the timer is unchanged
//!   but the old value has already been returned), then arm.
//! - `setitimer(which, NULL, old)` is a pure query: it does
//!   not disarm. `getitimer(which, NULL)` is `EFAULT`.
//! - A zero `it_value` disarms, whatever `it_interval` says.
//! - Validation bounds, for both `it_value` and
//!   `it_interval`: `tv_sec` in `0..=100_000_000`,
//!   `tv_usec` in `0..<1_000_000`.
//! - arm64 `struct timeval` is `i64 tv_sec`, `i32 tv_usec`,
//!   `i32` padding. The padding is never read as time and is
//!   written back as zero. `struct itimerval` is
//!   `it_interval` then `it_value`, 32 bytes total.
//!
//! The core is clock-injected: every operation takes the
//! caller's `now_us`, so host tests are deterministic and no
//! wall clock is read here. `DarwinLayer` drives it from the
//! controlled clock and delivers due signals at poll points
//! (clock advance and itimer syscalls). Limits, stated
//! plainly: delivery is poll-driven, not asynchronous, so a
//! guest spinning without syscalls sees no signal until the
//! next poll point; `ITIMER_VIRTUAL` and `ITIMER_PROF` keep
//! distinct state but track the same controlled clock as
//! `ITIMER_REAL`, not guest CPU time; there is no host
//! `setitimer` backing, because a host `SIGALRM` would land
//! on the host process, not the guest.

/// `ITIMER_REAL`: wall clock, delivers `SIGALRM`.
pub const ITIMER_REAL: u32 = 0;
/// `ITIMER_VIRTUAL`: process CPU time, delivers `SIGVTALRM`.
pub const ITIMER_VIRTUAL: u32 = 1;
/// `ITIMER_PROF`: process + system CPU time, delivers
/// `SIGPROF`.
pub const ITIMER_PROF: u32 = 2;

/// Darwin signal numbers delivered by the three timers.
pub const SIGALRM: i32 = 14;
pub const SIGVTALRM: i32 = 26;
pub const SIGPROF: i32 = 27;

const SIGNALS: [i32; 3] = [SIGALRM, SIGVTALRM, SIGPROF];

/// Largest accepted `tv_sec` (XNU's `ITIMER_MAX_SEC` bound as
/// observed in the oracle semantics).
pub const ITIMER_MAX_SEC: i64 = 100_000_000;

/// Serialized size of arm64 `struct itimerval`.
pub const ITIMERVAL_SIZE: usize = 32;

/// One arm64 `struct timeval`, padding already stripped.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Timeval {
    pub sec: i64,
    pub usec: i32,
}

impl Timeval {
    pub fn is_valid(self) -> bool {
        (0..=ITIMER_MAX_SEC).contains(&self.sec) && (0..1_000_000).contains(&self.usec)
    }

    /// Microseconds; only meaningful for a valid timeval.
    pub fn to_us(self) -> u64 {
        (self.sec as u64) * 1_000_000 + (self.usec as u64)
    }

    pub fn from_us(us: u64) -> Self {
        Self {
            sec: (us / 1_000_000) as i64,
            usec: (us % 1_000_000) as i32,
        }
    }

    fn read(bytes: &[u8]) -> Self {
        // bytes[12..16] is padding: never read as time.
        Self {
            sec: i64::from_le_bytes(bytes[0..8].try_into().unwrap()),
            usec: i32::from_le_bytes(bytes[8..12].try_into().unwrap()),
        }
    }

    fn write(self, out: &mut [u8]) {
        out[0..8].copy_from_slice(&self.sec.to_le_bytes());
        out[8..12].copy_from_slice(&self.usec.to_le_bytes());
        out[12..16].copy_from_slice(&0i32.to_le_bytes());
    }
}

/// `struct itimerval`: interval first, then value.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Itimerval {
    pub interval: Timeval,
    pub value: Timeval,
}

impl Itimerval {
    pub fn is_valid(self) -> bool {
        self.interval.is_valid() && self.value.is_valid()
    }

    /// Parse the 32-byte arm64 layout; both padding words are
    /// ignored whatever they contain.
    pub fn from_bytes(bytes: &[u8; ITIMERVAL_SIZE]) -> Self {
        Self {
            interval: Timeval::read(&bytes[0..16]),
            value: Timeval::read(&bytes[16..32]),
        }
    }

    /// Serialize with both padding words zero.
    pub fn to_bytes(self) -> [u8; ITIMERVAL_SIZE] {
        let mut out = [0u8; ITIMERVAL_SIZE];
        self.interval.write(&mut out[0..16]);
        self.value.write(&mut out[16..32]);
        out
    }
}

/// Failure of an itimer operation, before errno mapping.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ItimerError {
    /// `EINVAL`: bad selector or out-of-bounds timeval.
    Invalid,
    /// `EFAULT`: a user buffer could not be copied.
    Fault,
}

/// A clock the caller injects into the core. The layer reads
/// its controlled clock; tests use [`ManualClock`].
pub trait ItimerClock {
    fn now_us(&self) -> u64;
}

/// Deterministic clock for tests and host-side drivers.
#[derive(Debug, Clone, Copy, Default)]
pub struct ManualClock {
    pub now_us: u64,
}

impl ManualClock {
    pub fn advance_us(&mut self, us: u64) {
        self.now_us = self.now_us.saturating_add(us);
    }
}

impl ItimerClock for ManualClock {
    fn now_us(&self) -> u64 {
        self.now_us
    }
}

#[derive(Debug, Clone, Copy, Default)]
struct TimerState {
    /// Absolute deadline on the injected clock; `None` is
    /// disarmed.
    deadline_us: Option<u64>,
    /// Reload interval; 0 is one-shot.
    interval_us: u64,
}

/// The three interval timers, one per selector.
#[derive(Debug, Clone, Default)]
pub struct ItimerCore {
    timers: [TimerState; 3],
}

impl ItimerCore {
    pub fn new() -> Self {
        Self::default()
    }

    fn index(which: u32) -> Result<usize, ItimerError> {
        if which > ITIMER_PROF {
            return Err(ItimerError::Invalid);
        }
        Ok(which as usize)
    }

    /// Current setting of one timer at `now_us`: remaining
    /// value (0 when disarmed) and the stored interval.
    pub fn snapshot(&self, which: u32, now_us: u64) -> Result<Itimerval, ItimerError> {
        let timer = &self.timers[Self::index(which)?];
        Ok(Itimerval {
            interval: Timeval::from_us(timer.interval_us),
            value: Timeval::from_us(timer.deadline_us.map_or(0, |d| d.saturating_sub(now_us))),
        })
    }

    /// `getitimer`: selector first, then copy out. A missing
    /// out-buffer is the caller's `NULL`, reported `Fault`
    /// by passing a closure that fails, or use
    /// [`Self::getitimer_opt`].
    pub fn getitimer<G>(&self, which: u32, now_us: u64, copy_out: G) -> Result<(), ItimerError>
    where
        G: FnOnce(Itimerval) -> Result<(), ItimerError>,
    {
        copy_out(self.snapshot(which, now_us)?)
    }

    /// `getitimer` with an optional out-buffer: `None` is a
    /// NULL pointer and faults, after the selector check.
    pub fn getitimer_opt<G>(
        &self,
        which: u32,
        now_us: u64,
        copy_out: Option<G>,
    ) -> Result<(), ItimerError>
    where
        G: FnOnce(Itimerval) -> Result<(), ItimerError>,
    {
        let snapshot = self.snapshot(which, now_us)?;
        match copy_out {
            Some(copy_out) => copy_out(snapshot),
            None => Err(ItimerError::Fault),
        }
    }

    /// `setitimer` with XNU copy order. `copy_in` is `None`
    /// for a NULL new value (pure query, no disarm);
    /// `copy_out` is `None` for a NULL old value.
    pub fn setitimer<F, G>(
        &mut self,
        which: u32,
        now_us: u64,
        copy_in: Option<F>,
        copy_out: Option<G>,
    ) -> Result<(), ItimerError>
    where
        F: FnOnce() -> Result<Itimerval, ItimerError>,
        G: FnOnce(Itimerval) -> Result<(), ItimerError>,
    {
        let idx = Self::index(which)?;
        // 1. Copy the new value in. On fault the old-value
        //    buffer is never written.
        let new = match copy_in {
            Some(copy_in) => Some(copy_in()?),
            None => None,
        };
        // 2. Copy the old value out. On fault the timer is
        //    unchanged.
        if let Some(copy_out) = copy_out {
            copy_out(self.snapshot(which, now_us)?)?;
        }
        // 3. Validate, then arm. An invalid new value leaves
        //    the timer unchanged, old already returned.
        if let Some(new) = new {
            if !new.is_valid() {
                return Err(ItimerError::Invalid);
            }
            let value_us = new.value.to_us();
            self.timers[idx] = TimerState {
                deadline_us: if value_us == 0 {
                    None
                } else {
                    Some(now_us.saturating_add(value_us))
                },
                interval_us: new.interval.to_us(),
            };
        }
        Ok(())
    }

    /// Collect signals due at `now_us`, rescheduling periodic
    /// timers past every missed period (one delivery per
    /// poll, as a pending signal coalesces) and disarming
    /// one-shots. Returned in REAL, VIRTUAL, PROF order.
    pub fn poll(&mut self, now_us: u64) -> Vec<i32> {
        let mut due = Vec::new();
        for (idx, timer) in self.timers.iter_mut().enumerate() {
            let Some(deadline) = timer.deadline_us else {
                continue;
            };
            if deadline > now_us {
                continue;
            }
            due.push(SIGNALS[idx]);
            if timer.interval_us == 0 {
                timer.deadline_us = None;
            } else {
                let missed = (now_us - deadline) / timer.interval_us;
                timer.deadline_us = Some(deadline.saturating_add((missed + 1) * timer.interval_us));
            }
        }
        due
    }

    /// Whether one timer is armed. Bad selector: `false`.
    pub fn is_armed(&self, which: u32) -> bool {
        Self::index(which)
            .map(|idx| self.timers[idx].deadline_us.is_some())
            .unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn tv(sec: i64, usec: i32) -> Timeval {
        Timeval { sec, usec }
    }

    fn ival(interval: Timeval, value: Timeval) -> Itimerval {
        Itimerval { interval, value }
    }

    fn arm(core: &mut ItimerCore, which: u32, now: u64, new: Itimerval) {
        core.setitimer(
            which,
            now,
            Some(|| Ok(new)),
            None::<fn(Itimerval) -> Result<(), ItimerError>>,
        )
        .unwrap();
    }

    #[test]
    fn padding_is_ignored_on_read_and_zero_on_write() {
        let mut bytes = [0u8; ITIMERVAL_SIZE];
        bytes[0..8].copy_from_slice(&2i64.to_le_bytes());
        bytes[8..12].copy_from_slice(&500_000i32.to_le_bytes());
        bytes[12..16].copy_from_slice(&0x7fff_ffffi32.to_le_bytes());
        bytes[16..24].copy_from_slice(&3i64.to_le_bytes());
        bytes[24..28].copy_from_slice(&250_000i32.to_le_bytes());
        bytes[28..32].copy_from_slice(&(-1i32).to_le_bytes());
        let parsed = Itimerval::from_bytes(&bytes);
        assert_eq!(parsed, ival(tv(2, 500_000), tv(3, 250_000)));
        assert!(parsed.is_valid());
        let out = parsed.to_bytes();
        assert_eq!(&out[12..16], &[0, 0, 0, 0]);
        assert_eq!(&out[28..32], &[0, 0, 0, 0]);
        assert_eq!(Itimerval::from_bytes(&out), parsed);
    }

    #[test]
    fn faulting_copy_in_never_writes_old() {
        let mut core = ItimerCore::new();
        arm(&mut core, ITIMER_REAL, 0, ival(tv(0, 0), tv(5, 0)));
        let wrote = Cell::new(false);
        let result = core.setitimer(
            ITIMER_REAL,
            1_000_000,
            Some(|| Err(ItimerError::Fault)),
            Some(|_: Itimerval| {
                wrote.set(true);
                Ok(())
            }),
        );
        assert_eq!(result, Err(ItimerError::Fault));
        assert!(!wrote.get());
        // Timer unchanged: still due at 5s.
        assert_eq!(core.poll(5_000_000), vec![SIGALRM]);
    }

    #[test]
    fn invalid_new_returns_old_and_leaves_timer_armed() {
        let mut core = ItimerCore::new();
        arm(&mut core, ITIMER_REAL, 0, ival(tv(1, 0), tv(5, 0)));
        let mut old = None;
        let result = core.setitimer(
            ITIMER_REAL,
            2_000_000,
            Some(|| Ok(ival(tv(0, 0), tv(0, 1_000_000)))),
            Some(|o: Itimerval| {
                old = Some(o);
                Ok(())
            }),
        );
        assert_eq!(result, Err(ItimerError::Invalid));
        // Old was already returned: 3s remaining, 1s interval.
        assert_eq!(old, Some(ival(tv(1, 0), tv(3, 0))));
        // Original timer still armed on its own schedule.
        assert_eq!(core.poll(5_000_000), vec![SIGALRM]);
        assert_eq!(core.poll(6_000_000), vec![SIGALRM]);
    }

    #[test]
    fn faulting_copy_out_leaves_timer_armed() {
        let mut core = ItimerCore::new();
        arm(&mut core, ITIMER_VIRTUAL, 0, ival(tv(0, 0), tv(5, 0)));
        let result = core.setitimer(
            ITIMER_VIRTUAL,
            1_000_000,
            Some(|| Ok(ival(tv(0, 0), tv(9, 0)))),
            Some(|_: Itimerval| Err(ItimerError::Fault)),
        );
        assert_eq!(result, Err(ItimerError::Fault));
        // Not re-armed to 9s: fires at the original 5s.
        assert_eq!(core.poll(5_000_000), vec![SIGVTALRM]);
        assert!(core.poll(9_000_000).is_empty());
    }

    #[test]
    fn validation_bounds() {
        let mut core = ItimerCore::new();
        // Largest valid seconds, both fields.
        arm(
            &mut core,
            ITIMER_REAL,
            0,
            ival(tv(ITIMER_MAX_SEC, 999_999), tv(ITIMER_MAX_SEC, 999_999)),
        );
        assert!(core.is_armed(ITIMER_REAL));
        for bad in [
            ival(tv(0, 0), tv(ITIMER_MAX_SEC + 1, 0)),
            ival(tv(ITIMER_MAX_SEC + 1, 0), tv(1, 0)),
            ival(tv(0, 0), tv(1, 1_000_000)),
            ival(tv(0, 1_000_000), tv(1, 0)),
            ival(tv(0, 0), tv(-1, 0)),
            ival(tv(-1, 0), tv(1, 0)),
            ival(tv(0, 0), tv(1, -1)),
            ival(tv(0, -1), tv(1, 0)),
        ] {
            let result = core.setitimer(
                ITIMER_REAL,
                0,
                Some(|| Ok(bad)),
                None::<fn(Itimerval) -> Result<(), ItimerError>>,
            );
            assert_eq!(result, Err(ItimerError::Invalid), "{bad:?}");
        }
        // Every rejection left the max-value timer in place.
        let snap = core.snapshot(ITIMER_REAL, 0).unwrap();
        assert_eq!(snap.value, tv(ITIMER_MAX_SEC, 999_999));
    }

    #[test]
    fn null_new_queries_without_disarming() {
        let mut core = ItimerCore::new();
        arm(&mut core, ITIMER_PROF, 0, ival(tv(2, 0), tv(5, 0)));
        let mut old = None;
        core.setitimer(
            ITIMER_PROF,
            1_500_000,
            None::<fn() -> Result<Itimerval, ItimerError>>,
            Some(|o: Itimerval| {
                old = Some(o);
                Ok(())
            }),
        )
        .unwrap();
        assert_eq!(old, Some(ival(tv(2, 0), tv(3, 500_000))));
        assert!(core.is_armed(ITIMER_PROF));
        assert_eq!(core.poll(5_000_000), vec![SIGPROF]);
    }

    #[test]
    fn zero_value_disarms() {
        let mut core = ItimerCore::new();
        arm(&mut core, ITIMER_REAL, 0, ival(tv(1, 0), tv(5, 0)));
        // Zero value with a nonzero interval still disarms.
        arm(&mut core, ITIMER_REAL, 1_000_000, ival(tv(1, 0), tv(0, 0)));
        assert!(!core.is_armed(ITIMER_REAL));
        assert!(core.poll(60_000_000).is_empty());
        let snap = core.snapshot(ITIMER_REAL, 1_000_000).unwrap();
        assert_eq!(snap.value, tv(0, 0));
    }

    #[test]
    fn three_timers_are_independent() {
        let mut clock = ManualClock::default();
        let mut core = ItimerCore::new();
        arm(
            &mut core,
            ITIMER_REAL,
            clock.now_us(),
            ival(tv(0, 0), tv(1, 0)),
        );
        arm(
            &mut core,
            ITIMER_VIRTUAL,
            clock.now_us(),
            ival(tv(0, 0), tv(2, 0)),
        );
        arm(
            &mut core,
            ITIMER_PROF,
            clock.now_us(),
            ival(tv(1, 0), tv(3, 0)),
        );
        clock.advance_us(1_000_000);
        assert_eq!(core.poll(clock.now_us()), vec![SIGALRM]);
        clock.advance_us(1_000_000);
        assert_eq!(core.poll(clock.now_us()), vec![SIGVTALRM]);
        clock.advance_us(1_000_000);
        assert_eq!(core.poll(clock.now_us()), vec![SIGPROF]);
        // Only PROF repeats; REAL/VIRTUAL stayed disarmed.
        clock.advance_us(10_000_000);
        assert_eq!(core.poll(clock.now_us()), vec![SIGPROF]);
        let snap = core.snapshot(ITIMER_PROF, clock.now_us()).unwrap();
        assert_eq!(snap, ival(tv(1, 0), tv(1, 0)));
        assert_eq!(
            core.snapshot(ITIMER_REAL, clock.now_us()).unwrap(),
            Itimerval::default()
        );
    }

    #[test]
    fn negative_and_large_selectors_are_invalid() {
        let mut core = ItimerCore::new();
        for which in [3u32, 100, u32::MAX, (-1i32) as u32, (-2i32) as u32] {
            let wrote = Cell::new(false);
            let result = core.setitimer(
                which,
                0,
                Some(|| Ok(ival(tv(0, 0), tv(1, 0)))),
                Some(|_: Itimerval| {
                    wrote.set(true);
                    Ok(())
                }),
            );
            assert_eq!(result, Err(ItimerError::Invalid), "which={which}");
            assert!(!wrote.get());
            assert_eq!(
                core.getitimer_opt(which, 0, Some(|_: Itimerval| Ok(()))),
                Err(ItimerError::Invalid)
            );
            assert!(!core.is_armed(which));
        }
    }

    #[test]
    fn getitimer_null_out_faults() {
        let core = ItimerCore::new();
        assert_eq!(
            core.getitimer_opt(
                ITIMER_REAL,
                0,
                None::<fn(Itimerval) -> Result<(), ItimerError>>
            ),
            Err(ItimerError::Fault)
        );
        // Bad selector wins over NULL out.
        assert_eq!(
            core.getitimer_opt(7, 0, None::<fn(Itimerval) -> Result<(), ItimerError>>),
            Err(ItimerError::Invalid)
        );
    }

    // ---------------------------------------------------------------
    // Layer probes: guest memory, errno shape, signal delivery.
    // ---------------------------------------------------------------

    use crate::{
        DarwinCompat, DarwinError, DarwinLayer, MAP_ANON, MAP_PRIVATE, SYS_GETITIMER, SYS_MMAP,
        SYS_SETITIMER, VM_PROT_READ, VM_PROT_WRITE,
    };

    fn layer_with_page() -> (DarwinLayer, u64) {
        let mut layer = DarwinLayer::new();
        let page = layer
            .syscall(
                SYS_MMAP,
                &[
                    0,
                    0x1000,
                    (VM_PROT_READ | VM_PROT_WRITE) as u64,
                    (MAP_PRIVATE | MAP_ANON) as u64,
                    u64::MAX,
                    0,
                ],
            )
            .unwrap();
        (layer, page)
    }

    fn write_ival(page: u64, off: u64, value: Itimerval) {
        unsafe {
            std::ptr::copy_nonoverlapping(
                value.to_bytes().as_ptr(),
                (page + off) as *mut u8,
                ITIMERVAL_SIZE,
            );
        }
    }

    fn read_ival(page: u64, off: u64) -> Itimerval {
        let mut bytes = [0u8; ITIMERVAL_SIZE];
        unsafe {
            std::ptr::copy_nonoverlapping(
                (page + off) as *const u8,
                bytes.as_mut_ptr(),
                ITIMERVAL_SIZE,
            );
        }
        Itimerval::from_bytes(&bytes)
    }

    fn errno_of(result: Result<u64, DarwinError>) -> i32 {
        match result {
            Err(DarwinError::SystemCall { errno, .. }) => errno,
            other => panic!("expected errno error, got {other:?}"),
        }
    }

    #[test]
    fn layer_arm_advance_delivers_sigalrm_and_repeats() {
        let (mut layer, page) = layer_with_page();
        // REAL, 1s value, 1s interval, via syscall 83.
        write_ival(page, 0, ival(tv(1, 0), tv(1, 0)));
        layer
            .syscall(SYS_SETITIMER, &[ITIMER_REAL as u64, page, 0])
            .unwrap();
        layer.advance_time(0, 500_000_000);
        assert_eq!(layer.signal_count(SIGALRM), 0);
        // Query via syscall 86: half a second left.
        layer
            .syscall(SYS_GETITIMER, &[ITIMER_REAL as u64, page + 64])
            .unwrap();
        assert_eq!(read_ival(page, 64), ival(tv(1, 0), tv(0, 500_000)));
        layer.advance_time(0, 500_000_000);
        assert_eq!(layer.signal_count(SIGALRM), 1);
        layer.advance_time(2, 0);
        // Periodic: one coalesced delivery for the 2s jump.
        assert_eq!(layer.signal_count(SIGALRM), 2);
        // Disarm with a zero value.
        write_ival(page, 0, Itimerval::default());
        layer
            .syscall(SYS_SETITIMER, &[ITIMER_REAL as u64, page, 0])
            .unwrap();
        layer.advance_time(5, 0);
        assert_eq!(layer.signal_count(SIGALRM), 2);
    }

    #[test]
    fn layer_copy_order_and_errno_shape() {
        let (mut layer, page) = layer_with_page();
        write_ival(page, 0, ival(tv(0, 0), tv(5, 0)));
        layer
            .syscall(SYS_SETITIMER, &[ITIMER_REAL as u64, page, 0])
            .unwrap();
        // Faulting new pointer: EFAULT, old buffer untouched.
        write_ival(page, 64, ival(tv(9, 9), tv(9, 9)));
        let result = layer.syscall(SYS_SETITIMER, &[ITIMER_REAL as u64, 0xdead, page + 64]);
        assert_eq!(errno_of(result), 14);
        assert_eq!(read_ival(page, 64), ival(tv(9, 9), tv(9, 9)));
        // Invalid new value: EINVAL, old already returned,
        // timer unchanged.
        write_ival(page, 0, ival(tv(0, 0), tv(0, 1_000_000)));
        let result = layer.syscall(SYS_SETITIMER, &[ITIMER_REAL as u64, page, page + 64]);
        assert_eq!(errno_of(result), 22);
        assert_eq!(read_ival(page, 64), ival(tv(0, 0), tv(5, 0)));
        // Faulting old pointer: EFAULT, timer not re-armed.
        write_ival(page, 0, ival(tv(0, 0), tv(9, 0)));
        let result = layer.syscall(SYS_SETITIMER, &[ITIMER_REAL as u64, page, 0xdead]);
        assert_eq!(errno_of(result), 14);
        layer.advance_time(5, 0);
        assert_eq!(layer.signal_count(SIGALRM), 1);
        layer.advance_time(4, 0);
        assert_eq!(layer.signal_count(SIGALRM), 1);
        // NULL new is a query, not a disarm; NULL old in
        // getitimer faults; negative selector is EINVAL.
        write_ival(page, 0, ival(tv(0, 0), tv(3, 0)));
        layer
            .syscall(SYS_SETITIMER, &[ITIMER_VIRTUAL as u64, page, 0])
            .unwrap();
        layer
            .syscall(SYS_SETITIMER, &[ITIMER_VIRTUAL as u64, 0, page + 64])
            .unwrap();
        assert_eq!(read_ival(page, 64), ival(tv(0, 0), tv(3, 0)));
        layer.advance_time(3, 0);
        assert_eq!(layer.signal_count(SIGVTALRM), 1);
        let result = layer.syscall(SYS_GETITIMER, &[ITIMER_REAL as u64, 0]);
        assert_eq!(errno_of(result), 14);
        let result = layer.syscall(SYS_SETITIMER, &[u64::from((-1i32) as u32), page, 0]);
        assert_eq!(errno_of(result), 22);
        let result = layer.syscall(SYS_GETITIMER, &[3, page]);
        assert_eq!(errno_of(result), 22);
    }

    #[test]
    fn periodic_poll_coalesces_missed_periods() {
        let mut core = ItimerCore::new();
        arm(
            &mut core,
            ITIMER_REAL,
            0,
            ival(tv(0, 100_000), tv(0, 100_000)),
        );
        // 1s late: one delivery, next deadline 1.1s.
        assert_eq!(core.poll(1_000_000), vec![SIGALRM]);
        let snap = core.snapshot(ITIMER_REAL, 1_000_000).unwrap();
        assert_eq!(snap.value, tv(0, 100_000));
    }
}
