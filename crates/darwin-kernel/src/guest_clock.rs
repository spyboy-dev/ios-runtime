//! Guest wall-clock offset: `settimeofday`, `clock_settime`,
//! `adjtime` (research round 83; portquarry 0fa84a3 oracle,
//! Apache-2.0, semantics only, our own code).
//!
//! Changing the date/time in guest Settings crashed there on a
//! missing `settimeofday`. The fix shape: the guest keeps a
//! saved offset from the host clock, every guest wall-clock
//! source reads host + offset, and the host clock itself is
//! never touched. Turning "Set Automatically" back on clears
//! the offset, so guest time follows the host again.
//!
//! Semantics here:
//!
//! - The offset is a signed nanosecond count. Setting the
//!   guest time records `offset = requested - host_now`; the
//!   host instant is injected by the caller, so tests are
//!   deterministic and nothing here reads a clock.
//! - A manual set turns automatic time off. `set_automatic`
//!   with `true` clears the offset to zero; with `false` it
//!   keeps the current offset, freezing the guest/host
//!   relationship where it stands.
//! - `clock_settime` accepts `CLOCK_REALTIME` only. The
//!   monotonic family (`CLOCK_MONOTONIC`, the raw/uptime and
//!   CPU-time ids) is refused `EINVAL`: monotonic time is an
//!   elapsed counter, and the offset never applies to it.
//!   There is no monotonic state in this module at all, which
//!   is what keeps it untouched.
//! - `adjtime` steps instead of slewing. A real kernel slews
//!   the clock rate so time never jumps; here every guest
//!   wall-clock read is host + offset, so a slew would need
//!   rate state consulted on every read to spread the delta
//!   out, and the only guest-visible difference is whether
//!   the correction lands at once or over the following
//!   seconds. The step applies the whole delta to the offset
//!   immediately, so the remaining adjustment is always zero
//!   and the `old_delta` out value reports that honestly.
//!   Each applied adjustment is recorded (`last_adjtime`)
//!   with the host instant it landed at.
//! - Validation is typed: a `timeval`/`timespec` sub-second
//!   field outside its range, an unknown or non-realtime
//!   clock id, and arithmetic that would leave the `i64`
//!   nanosecond range (about +/-292 years) are all refused
//!   with an `EINVAL`-shaped `ClockError`; state is unchanged
//!   on refusal.
//!
//! Limits, stated plainly: the offset lives in one guest
//! session's libSystem state, so it is not shared across
//! guest processes and does not persist across launches
//! (the oracle saves it; persistence is later work). Only
//! the libSystem time family reads through the offset;
//! Foundation `NSDate` and file timestamps still read the
//! host directly until they share this state.

/// Darwin `EINVAL`.
pub const EINVAL: i32 = 22;

const NS_PER_SEC: i64 = 1_000_000_000;
const NS_PER_USEC: i64 = 1_000;
const USEC_PER_SEC: i64 = 1_000_000;

/// A refused clock operation. Every variant is the Darwin
/// `EINVAL` shape; the variant says which check refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockError {
    /// `clock_settime` on a clock that is not
    /// `CLOCK_REALTIME` (monotonic family included), or an
    /// unknown clock id.
    InvalidClock(u32),
    /// Sub-second field outside its range: `tv_usec` outside
    /// `0..1_000_000` for `settimeofday`, `tv_nsec` outside
    /// `0..1_000_000_000` for `clock_settime`, `tv_usec`
    /// outside `-1_000_000..1_000_000` for an `adjtime`
    /// delta.
    InvalidSubSecond(i64),
    /// The requested time or resulting offset leaves the
    /// signed nanosecond range.
    OutOfRange,
}

impl ClockError {
    /// The Darwin errno the guest sees for this refusal.
    pub fn errno(self) -> i32 {
        EINVAL
    }
}

/// One applied `adjtime` adjustment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdjtimeRecord {
    /// The delta that was applied, in nanoseconds.
    pub delta_ns: i64,
    /// The injected host instant the step landed at.
    pub applied_at_host_ns: i64,
    /// Adjustment still outstanding after this call. Always
    /// zero: the step applies the whole delta at once.
    pub remaining_ns: i64,
}

/// The guest wall clock as a saved offset from the host.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GuestClockOffset {
    offset_ns: i64,
    automatic: bool,
    last_adjtime: Option<AdjtimeRecord>,
}

impl Default for GuestClockOffset {
    fn default() -> Self {
        Self::new()
    }
}

impl GuestClockOffset {
    /// Automatic time, no offset: guest wall time is host
    /// wall time.
    pub fn new() -> Self {
        Self {
            offset_ns: 0,
            automatic: true,
            last_adjtime: None,
        }
    }

    /// The saved offset from the host clock, in nanoseconds.
    pub fn offset_ns(&self) -> i64 {
        self.offset_ns
    }

    /// Whether guest time follows the host automatically.
    pub fn is_automatic(&self) -> bool {
        self.automatic
    }

    /// The most recent applied `adjtime`, if any.
    pub fn last_adjtime(&self) -> Option<AdjtimeRecord> {
        self.last_adjtime
    }

    /// Guest wall time for an injected host instant, in
    /// nanoseconds since the epoch. Saturates at the `i64`
    /// ends rather than wrapping.
    pub fn wall_now_ns(&self, host_now_ns: i64) -> i64 {
        host_now_ns.saturating_add(self.offset_ns)
    }

    /// Guest wall time as a normalized `(sec, nsec)` pair
    /// with `nsec` in `0..1_000_000_000`, for `clock_gettime`
    /// and `gettimeofday` shapes. Correct for negative
    /// (pre-epoch) guest times.
    pub fn wall_now(&self, host_sec: i64, host_nsec: i64) -> (i64, i64) {
        let host_ns = host_sec
            .saturating_mul(NS_PER_SEC)
            .saturating_add(host_nsec);
        let guest_ns = self.wall_now_ns(host_ns);
        (
            guest_ns.div_euclid(NS_PER_SEC),
            guest_ns.rem_euclid(NS_PER_SEC),
        )
    }

    /// Set the guest wall time to `requested_ns` at host
    /// instant `host_now_ns`: records the offset between
    /// them and turns automatic time off. Returns the new
    /// offset.
    pub fn set_wall_ns(&mut self, requested_ns: i64, host_now_ns: i64) -> Result<i64, ClockError> {
        let offset = requested_ns
            .checked_sub(host_now_ns)
            .ok_or(ClockError::OutOfRange)?;
        self.offset_ns = offset;
        self.automatic = false;
        Ok(offset)
    }

    /// `settimeofday`: `usec` must be in `0..1_000_000`.
    /// A negative `sec` (pre-epoch guest time) is accepted;
    /// the offset model carries it.
    pub fn settimeofday(
        &mut self,
        sec: i64,
        usec: i32,
        host_now_ns: i64,
    ) -> Result<i64, ClockError> {
        if !(0..USEC_PER_SEC).contains(&(usec as i64)) {
            return Err(ClockError::InvalidSubSecond(usec as i64));
        }
        let requested = sec
            .checked_mul(NS_PER_SEC)
            .and_then(|ns| ns.checked_add(usec as i64 * NS_PER_USEC))
            .ok_or(ClockError::OutOfRange)?;
        self.set_wall_ns(requested, host_now_ns)
    }

    /// `clock_settime`: `CLOCK_REALTIME` only, checked
    /// before the timespec so a monotonic set is refused
    /// whatever value it carries. `nsec` must be in
    /// `0..1_000_000_000`.
    pub fn clock_settime(
        &mut self,
        clock_id: u32,
        sec: i64,
        nsec: i64,
        host_now_ns: i64,
    ) -> Result<i64, ClockError> {
        if clock_id != crate::CLOCK_REALTIME {
            return Err(ClockError::InvalidClock(clock_id));
        }
        if !(0..NS_PER_SEC).contains(&nsec) {
            return Err(ClockError::InvalidSubSecond(nsec));
        }
        let requested = sec
            .checked_mul(NS_PER_SEC)
            .and_then(|ns| ns.checked_add(nsec))
            .ok_or(ClockError::OutOfRange)?;
        self.set_wall_ns(requested, host_now_ns)
    }

    /// Adjustment still outstanding. Always zero under the
    /// step decision (see the module note), which is what
    /// an `adjtime(NULL, old)` query reports.
    pub fn remaining_adjtime_ns(&self) -> i64 {
        0
    }

    /// `adjtime`: step the offset by the delta at once and
    /// record the adjustment. Returns the adjustment that
    /// was outstanding before this call (the `old_delta`
    /// out value), always zero under the step decision.
    /// The delta's `usec` may be negative, inside
    /// `-1_000_000..1_000_000`.
    pub fn adjtime(
        &mut self,
        delta_sec: i64,
        delta_usec: i32,
        host_now_ns: i64,
    ) -> Result<i64, ClockError> {
        if !(-USEC_PER_SEC..USEC_PER_SEC).contains(&(delta_usec as i64)) {
            return Err(ClockError::InvalidSubSecond(delta_usec as i64));
        }
        let delta_ns = delta_sec
            .checked_mul(NS_PER_SEC)
            .and_then(|ns| ns.checked_add(delta_usec as i64 * NS_PER_USEC))
            .ok_or(ClockError::OutOfRange)?;
        let offset = self
            .offset_ns
            .checked_add(delta_ns)
            .ok_or(ClockError::OutOfRange)?;
        let previous_remaining = self.remaining_adjtime_ns();
        self.offset_ns = offset;
        self.automatic = false;
        self.last_adjtime = Some(AdjtimeRecord {
            delta_ns,
            applied_at_host_ns: host_now_ns,
            remaining_ns: 0,
        });
        Ok(previous_remaining)
    }

    /// The Set Automatically switch. Turning it on clears
    /// the offset so guest time follows the host again;
    /// turning it off keeps the current offset. Returns the
    /// previous setting.
    pub fn set_automatic(&mut self, automatic: bool) -> bool {
        let previous = self.automatic;
        self.automatic = automatic;
        if automatic {
            self.offset_ns = 0;
        }
        previous
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fixed host instant in the 2020s; the exact date is
    /// arbitrary, the magnitude is realistic.
    const HOST_NS: i64 = 1_766_534_400_000_000_000;
    const HOUR_NS: i64 = 3_600 * NS_PER_SEC;

    #[test]
    fn automatic_by_default_guest_time_is_host_time() {
        let clock = GuestClockOffset::new();
        assert!(clock.is_automatic());
        assert_eq!(clock.offset_ns(), 0);
        assert_eq!(clock.wall_now_ns(HOST_NS), HOST_NS);
        assert_eq!(clock.last_adjtime(), None);
    }

    #[test]
    fn set_read_round_trip() {
        let mut clock = GuestClockOffset::new();
        // Guest sets the clock two hours ahead of the host.
        let requested = HOST_NS + 2 * HOUR_NS;
        let offset = clock.set_wall_ns(requested, HOST_NS).unwrap();
        assert_eq!(offset, 2 * HOUR_NS);
        assert!(!clock.is_automatic());
        // Read back at the same host instant: the requested
        // time. Later host instants keep the same offset.
        assert_eq!(clock.wall_now_ns(HOST_NS), requested);
        assert_eq!(
            clock.wall_now_ns(HOST_NS + 90 * NS_PER_SEC),
            requested + 90 * NS_PER_SEC
        );
        // The host instant itself is an input, never moved:
        // clearing returns reads to it exactly.
        clock.set_automatic(true);
        assert_eq!(clock.wall_now_ns(HOST_NS), HOST_NS);
    }

    #[test]
    fn settimeofday_and_clock_settime_round_trip() {
        let mut clock = GuestClockOffset::new();
        let host_sec = HOST_NS / NS_PER_SEC;
        clock
            .settimeofday(host_sec + 3600, 250_000, HOST_NS)
            .unwrap();
        assert_eq!(clock.offset_ns(), HOUR_NS + 250_000_000);
        assert_eq!(clock.wall_now(host_sec, 0), (host_sec + 3600, 250_000_000));

        clock
            .clock_settime(crate::CLOCK_REALTIME, host_sec - 60, 500, HOST_NS)
            .unwrap();
        assert_eq!(clock.offset_ns(), -60 * NS_PER_SEC + 500);
        assert_eq!(clock.wall_now(host_sec, 0), (host_sec - 60, 500));
    }

    #[test]
    fn negative_offset_reads_behind_host() {
        let mut clock = GuestClockOffset::new();
        // Guest clock set a day behind the host.
        clock.set_wall_ns(HOST_NS - 24 * HOUR_NS, HOST_NS).unwrap();
        assert_eq!(clock.offset_ns(), -24 * HOUR_NS);
        assert_eq!(clock.wall_now_ns(HOST_NS), HOST_NS - 24 * HOUR_NS);
        // Pre-epoch guest time normalizes with positive nsec.
        clock.set_wall_ns(-1_500_000_000, HOST_NS).unwrap();
        assert_eq!(clock.wall_now(HOST_NS / NS_PER_SEC, 0), (-2, 500_000_000));
    }

    #[test]
    fn automatic_clears_offset_manual_keeps_it() {
        let mut clock = GuestClockOffset::new();
        clock.set_wall_ns(HOST_NS + HOUR_NS, HOST_NS).unwrap();
        // Manual stays manual, offset kept.
        assert!(!clock.set_automatic(false));
        assert_eq!(clock.offset_ns(), HOUR_NS);
        assert!(!clock.is_automatic());
        // Set Automatically clears the offset.
        assert!(!clock.set_automatic(true));
        assert!(clock.is_automatic());
        assert_eq!(clock.offset_ns(), 0);
        assert_eq!(clock.wall_now_ns(HOST_NS), HOST_NS);
        // Already automatic: still cleared, reports previous.
        assert!(clock.set_automatic(true));
        assert_eq!(clock.offset_ns(), 0);
    }

    #[test]
    fn monotonic_and_unknown_clocks_refused() {
        let mut clock = GuestClockOffset::new();
        clock.set_wall_ns(HOST_NS + HOUR_NS, HOST_NS).unwrap();
        // CLOCK_MONOTONIC, the raw/uptime ids, CPU-time ids,
        // and an unknown id: all EINVAL, offset untouched.
        for id in [crate::CLOCK_MONOTONIC, 4, 5, 8, 9, 12, 16, 99] {
            let err = clock.clock_settime(id, 0, 0, HOST_NS).unwrap_err();
            assert_eq!(err, ClockError::InvalidClock(id));
            assert_eq!(err.errno(), 22);
        }
        assert_eq!(clock.offset_ns(), HOUR_NS);
        assert!(!clock.is_automatic());
        // Clock id is checked before the timespec: a bad
        // nsec on a monotonic set still reports the clock.
        assert_eq!(
            clock.clock_settime(crate::CLOCK_MONOTONIC, 0, -1, HOST_NS),
            Err(ClockError::InvalidClock(crate::CLOCK_MONOTONIC))
        );
    }

    #[test]
    fn invalid_subsecond_and_overflow_refused_state_kept() {
        let mut clock = GuestClockOffset::new();
        clock.set_wall_ns(HOST_NS + HOUR_NS, HOST_NS).unwrap();
        for usec in [-1, 1_000_000] {
            assert_eq!(
                clock.settimeofday(0, usec, HOST_NS),
                Err(ClockError::InvalidSubSecond(usec as i64))
            );
        }
        for nsec in [-1, 1_000_000_000] {
            assert_eq!(
                clock.clock_settime(crate::CLOCK_REALTIME, 0, nsec, HOST_NS),
                Err(ClockError::InvalidSubSecond(nsec))
            );
        }
        // Requested time outside the i64 nanosecond range.
        assert_eq!(
            clock.settimeofday(i64::MAX, 0, HOST_NS),
            Err(ClockError::OutOfRange)
        );
        assert_eq!(
            clock.set_wall_ns(i64::MIN, HOST_NS),
            Err(ClockError::OutOfRange)
        );
        assert_eq!(clock.offset_ns(), HOUR_NS);
    }

    #[test]
    fn adjtime_steps_records_and_reports_no_remaining() {
        let mut clock = GuestClockOffset::new();
        // Query shape: nothing outstanding before any adjtime.
        assert_eq!(clock.remaining_adjtime_ns(), 0);
        // Step forward 90.5 seconds: lands at once.
        let previous = clock.adjtime(90, 500_000, HOST_NS).unwrap();
        assert_eq!(previous, 0);
        assert_eq!(clock.offset_ns(), 90_500_000_000);
        assert_eq!(clock.wall_now_ns(HOST_NS), HOST_NS + 90_500_000_000);
        assert!(!clock.is_automatic());
        assert_eq!(
            clock.last_adjtime(),
            Some(AdjtimeRecord {
                delta_ns: 90_500_000_000,
                applied_at_host_ns: HOST_NS,
                remaining_ns: 0,
            })
        );
        // Negative delta steps back; old remaining still zero.
        let previous = clock.adjtime(-30, -250_000, HOST_NS + NS_PER_SEC).unwrap();
        assert_eq!(previous, 0);
        assert_eq!(clock.offset_ns(), 60_250_000_000);
        assert_eq!(clock.remaining_adjtime_ns(), 0);
        // Out-of-range delta refused, record and offset kept.
        assert_eq!(
            clock.adjtime(0, 1_000_000, HOST_NS),
            Err(ClockError::InvalidSubSecond(1_000_000))
        );
        assert_eq!(clock.offset_ns(), 60_250_000_000);
        // Automatic clears an adjtime offset too.
        clock.set_automatic(true);
        assert_eq!(clock.offset_ns(), 0);
    }
}
