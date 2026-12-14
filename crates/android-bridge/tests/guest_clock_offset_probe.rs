//! Guest wall-clock offset probe (research round 83,
//! portquarry 0fa84a3 oracle; semantics only, our own code).
//!
//! Changing the date/time crashed there on a missing
//! `settimeofday`; the guest now keeps a saved offset from
//! the host clock, every guest wall-clock source follows
//! host + offset, the host clock is untouched, and turning
//! Set Automatically back on clears the offset.
//!
//! Assertions are guest-visible values through the same
//! `GuestClockOffset` the libSystem bridge handlers read
//! and write: a set/read round-trip at a fixed host
//! instant, a negative offset, the automatic clear, the
//! monotonic `clock_settime` refusal, and an `adjtime`
//! step. The core's own unit tests cover validation edges;
//! this probe pins the session-level contract.

use android_bridge::guest_libsystem::GuestClockOffset;

const HOST_NS: i64 = 1_766_534_400_000_000_000;
const HOUR_NS: i64 = 3_600_000_000_000;

#[test]
fn set_read_round_trip_and_automatic_clear() {
    let mut clock = GuestClockOffset::new();
    assert!(clock.is_automatic());
    assert_eq!(clock.wall_now_ns(HOST_NS), HOST_NS);

    // Guest sets two hours ahead; reads follow host+offset
    // and the host instant itself never moves.
    let requested = HOST_NS + 2 * HOUR_NS;
    clock.set_wall_ns(requested, HOST_NS).unwrap();
    assert!(!clock.is_automatic());
    assert_eq!(clock.wall_now_ns(HOST_NS), requested);
    assert_eq!(clock.wall_now_ns(HOST_NS + HOUR_NS), requested + HOUR_NS);

    // Set Automatically clears the offset.
    clock.set_automatic(true);
    assert!(clock.is_automatic());
    assert_eq!(clock.offset_ns(), 0);
    assert_eq!(clock.wall_now_ns(HOST_NS), HOST_NS);
}

#[test]
fn negative_offset_and_monotonic_refusal() {
    let mut clock = GuestClockOffset::new();
    let host_sec = HOST_NS / 1_000_000_000;
    clock.settimeofday(host_sec - 86_400, 0, HOST_NS).unwrap();
    assert_eq!(clock.offset_ns(), -24 * HOUR_NS);
    assert_eq!(clock.wall_now(host_sec, 0), (host_sec - 86_400, 0));

    // CLOCK_MONOTONIC (1) cannot be set; the refusal is
    // EINVAL-shaped and the wall offset is untouched.
    let err = clock.clock_settime(1, host_sec, 0, HOST_NS).unwrap_err();
    assert_eq!(err.errno(), 22);
    assert_eq!(clock.offset_ns(), -24 * HOUR_NS);
}

#[test]
fn adjtime_steps_and_records() {
    let mut clock = GuestClockOffset::new();
    assert_eq!(clock.remaining_adjtime_ns(), 0);
    let previous = clock.adjtime(90, 500_000, HOST_NS).unwrap();
    assert_eq!(previous, 0);
    assert_eq!(clock.wall_now_ns(HOST_NS), HOST_NS + 90_500_000_000);
    let record = clock.last_adjtime().expect("adjustment recorded");
    assert_eq!(record.delta_ns, 90_500_000_000);
    assert_eq!(record.remaining_ns, 0);
}
