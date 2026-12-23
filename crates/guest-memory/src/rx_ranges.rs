//! Fixed-size atomic table of private guest RX ranges: the one
//! mapping lifecycle owner a future trap-time SIGILL handler can
//! consult to decide whether a faulting PC is guest code it may
//! rewrite, or a host PC it must chain untouched.
//!
//! Why here and not in `native-executor`: the registrant is
//! [`crate::RealMapping`] in this crate, and `native-executor`
//! already depends on `guest-memory`, so the handler reads this
//! table with no new crate edge and no cycle. Nothing else
//! registers: `RealMapping` registers a range when the mapping
//! becomes executable and forgets it on protect-away-from-exec,
//! on any subrange protect, and on drop (before `munmap`, so a
//! reused address never inherits a stale registration).
//!
//! Concurrency contract:
//! - `register` / `forget` run in normal context only. Writers
//!   serialize on a spinlock; a signal handler must never call
//!   them (it could interrupt a writer holding the lock).
//! - `contains` is signal-safe: no lock, no allocation, only
//!   atomic loads. Each slot carries a sequence counter
//!   (odd = transition in progress, even = stable). A reader
//!   that sees an odd sequence, or a sequence that changed
//!   across its start/end loads, skips the slot. Every race
//!   therefore fails closed: the handler chains instead of
//!   rewriting. A torn start/end pair from two different
//!   registrations of one slot can never form a phantom range,
//!   because the sequence increments on every transition.
//! - A full table fails closed the same way: `register`
//!   returns `false` and bumps the overflow counter, the
//!   mapping itself is unaffected, and `contains` simply
//!   misses that range.
//!
//! Coverage: loader/dlopen/stub mappings `RealMapping`
//! creates, plus post-load guest code from the HLE session
//! path. HLE guest `mmap`/`mprotect`/`munmap`
//! (`guest_libsystem`) now use real host mappings honouring
//! protections: whole-mapping exec registers through
//! `RealMapping`, and exec subranges of a reservation (the
//! JIT pattern) register their exact span and are forgotten
//! before any overlapping protect or unmap. The handler
//! extension (`native-executor::pauth_trap`, extending the
//! `counter_emulation` SIGILL handler) now consults this
//! table, gated off by default until the on-device SELinux
//! protection-toggle proof lands. See
//! `docs/pauth-sigill-wiring-assessment.md`.

use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};

/// Slots in the process-wide table. Sized well past the segment
/// count of a large app plus its dylibs; the handler scan is
/// linear and runs only on SIGILL, so a generous table costs
/// nothing on the hot path. Overflow fails closed (see module
/// docs) and is counted.
pub const RX_RANGE_SLOTS: usize = 1024;

struct Slot {
    /// Sequence counter: odd while a writer is mutating
    /// `start`/`end`, even when stable. Increments on every
    /// transition, so readers can reject torn pairs.
    seq: AtomicU64,
    /// Range start, or 0 for an empty slot. Valid ranges never
    /// start at 0 (`register` rejects them; a host `mmap`
    /// never returns 0 for these mappings).
    start: AtomicUsize,
    /// Range end, exclusive.
    end: AtomicUsize,
}

impl Slot {
    const fn new() -> Self {
        Self {
            seq: AtomicU64::new(0),
            start: AtomicUsize::new(0),
            end: AtomicUsize::new(0),
        }
    }
}

/// A fixed-size RX range table. The process-wide instance is
/// [`RX_RANGES`]; tests build small local tables so filling one
/// cannot disturb parallel tests using the global.
pub struct RxRangeTable<const N: usize> {
    slots: [Slot; N],
    /// Serializes writers. Readers never take it.
    writer: AtomicBool,
    /// Registrations refused because the table was full.
    overflow: AtomicU64,
}

impl<const N: usize> RxRangeTable<N> {
    pub const fn new() -> Self {
        Self {
            slots: [const { Slot::new() }; N],
            writer: AtomicBool::new(false),
            overflow: AtomicU64::new(0),
        }
    }

    fn lock_writer(&self) {
        while self
            .writer
            .compare_exchange_weak(false, true, Ordering::Acquire, Ordering::Relaxed)
            .is_err()
        {
            std::hint::spin_loop();
        }
    }

    fn unlock_writer(&self) {
        self.writer.store(false, Ordering::Release);
    }

    /// Register `[start, end)` as private guest RX. Normal
    /// context only. Returns `false` (and counts an overflow)
    /// when the range is invalid or the table is full; the
    /// caller proceeds either way, the range is just not
    /// covered. Registering an already-registered exact range
    /// is a no-op success, so protect toggling cannot double
    /// count one mapping.
    pub fn register(&self, start: usize, end: usize) -> bool {
        if start == 0 || end <= start {
            return false;
        }
        self.lock_writer();
        let mut empty: Option<&Slot> = None;
        for slot in &self.slots {
            // Writers are serialized, so a plain load is the
            // stable value here; no transition can be running.
            let s = slot.start.load(Ordering::Relaxed);
            if s == 0 {
                if empty.is_none() {
                    empty = Some(slot);
                }
            } else if s == start && slot.end.load(Ordering::Relaxed) == end {
                self.unlock_writer();
                return true;
            }
        }
        let Some(slot) = empty else {
            self.overflow.fetch_add(1, Ordering::Relaxed);
            self.unlock_writer();
            return false;
        };
        // Odd sequence first, then the pair, then the next
        // even sequence publishes both.
        let seq = slot.seq.load(Ordering::Relaxed);
        slot.seq.store(seq.wrapping_add(1), Ordering::Release);
        slot.start.store(start, Ordering::Relaxed);
        slot.end.store(end, Ordering::Relaxed);
        slot.seq.store(seq.wrapping_add(2), Ordering::Release);
        self.unlock_writer();
        true
    }

    /// Forget the exact range `[start, end)`. Normal context
    /// only. Returns whether a registration was removed.
    /// Forgetting a range that was never registered (or whose
    /// registration overflowed) is a harmless `false`.
    pub fn forget(&self, start: usize, end: usize) -> bool {
        if start == 0 || end <= start {
            return false;
        }
        self.lock_writer();
        for slot in &self.slots {
            if slot.start.load(Ordering::Relaxed) == start
                && slot.end.load(Ordering::Relaxed) == end
            {
                let seq = slot.seq.load(Ordering::Relaxed);
                slot.seq.store(seq.wrapping_add(1), Ordering::Release);
                slot.start.store(0, Ordering::Relaxed);
                slot.end.store(0, Ordering::Relaxed);
                slot.seq.store(seq.wrapping_add(2), Ordering::Release);
                self.unlock_writer();
                return true;
            }
        }
        self.unlock_writer();
        false
    }

    /// Whether `addr` lies in a registered RX range.
    /// Signal-safe: atomic loads only, no lock, no allocation.
    /// A slot mid-transition, or changed under the reader, is
    /// skipped, so races fail closed.
    pub fn contains(&self, addr: usize) -> bool {
        if addr == 0 {
            return false;
        }
        for slot in &self.slots {
            let seq = slot.seq.load(Ordering::Acquire);
            if seq % 2 != 0 {
                continue;
            }
            let start = slot.start.load(Ordering::Relaxed);
            if start == 0 {
                continue;
            }
            let end = slot.end.load(Ordering::Relaxed);
            if slot.seq.load(Ordering::Acquire) != seq {
                continue;
            }
            if addr >= start && addr < end {
                return true;
            }
        }
        false
    }

    /// Number of registered ranges. A diagnostic scan; under
    /// concurrent writers it is a snapshot, not a transaction.
    pub fn count(&self) -> usize {
        self.slots
            .iter()
            .filter(|slot| slot.start.load(Ordering::Relaxed) != 0)
            .count()
    }

    /// Registrations refused because the table was full.
    pub fn overflow_count(&self) -> u64 {
        self.overflow.load(Ordering::Relaxed)
    }
}

impl<const N: usize> Default for RxRangeTable<N> {
    fn default() -> Self {
        Self::new()
    }
}

/// The process-wide guest RX range table. Only
/// [`crate::RealMapping`] registers into it.
pub static RX_RANGES: RxRangeTable<RX_RANGE_SLOTS> = RxRangeTable::new();

/// Register `[start, end)` in the process-wide table.
/// Normal context only; see [`RxRangeTable::register`].
pub fn register_rx_range(start: usize, end: usize) -> bool {
    RX_RANGES.register(start, end)
}

/// Forget `[start, end)` from the process-wide table.
/// Normal context only; see [`RxRangeTable::forget`].
pub fn forget_rx_range(start: usize, end: usize) -> bool {
    RX_RANGES.forget(start, end)
}

/// Whether `addr` is in a registered guest RX range.
/// Signal-safe; see [`RxRangeTable::contains`].
pub fn rx_range_contains(addr: usize) -> bool {
    RX_RANGES.contains(addr)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register_contains_forget() {
        let table = RxRangeTable::<4>::new();
        assert!(!table.contains(0x1000));
        assert!(table.register(0x1000, 0x2000));
        assert!(table.contains(0x1000));
        assert!(table.contains(0x1fff));
        assert!(!table.contains(0x2000), "end is exclusive");
        assert!(!table.contains(0x0fff));
        assert_eq!(table.count(), 1);
        assert!(table.forget(0x1000, 0x2000));
        assert!(!table.contains(0x1000));
        assert_eq!(table.count(), 0);
        assert!(!table.forget(0x1000, 0x2000), "second forget is a no-op");
    }

    #[test]
    fn invalid_ranges_rejected() {
        let table = RxRangeTable::<4>::new();
        assert!(!table.register(0, 0x1000));
        assert!(!table.register(0x1000, 0x1000));
        assert!(!table.register(0x2000, 0x1000));
        assert!(!table.contains(0));
        assert_eq!(table.count(), 0);
        assert_eq!(table.overflow_count(), 0, "invalid is not overflow");
    }

    #[test]
    fn duplicate_register_is_one_slot() {
        let table = RxRangeTable::<2>::new();
        assert!(table.register(0x1000, 0x2000));
        assert!(table.register(0x1000, 0x2000));
        assert_eq!(table.count(), 1);
        assert!(table.forget(0x1000, 0x2000));
        assert!(!table.contains(0x1000), "one forget clears the range");
    }

    #[test]
    fn full_table_fails_closed_and_counts_overflow() {
        let table = RxRangeTable::<2>::new();
        assert!(table.register(0x1000, 0x2000));
        assert!(table.register(0x3000, 0x4000));
        assert!(!table.register(0x5000, 0x6000));
        assert!(!table.contains(0x5000), "overflow range is not covered");
        assert!(table.contains(0x1000), "existing ranges unaffected");
        assert_eq!(table.overflow_count(), 1);
        // A freed slot is reusable.
        assert!(table.forget(0x1000, 0x2000));
        assert!(table.register(0x5000, 0x6000));
        assert!(table.contains(0x5000));
        assert!(!table.contains(0x1000));
    }

    #[test]
    fn overlapping_ranges_both_covered() {
        // RealMapping ranges never overlap, but the table must
        // not assume it: forgetting one leaves the other.
        let table = RxRangeTable::<4>::new();
        assert!(table.register(0x1000, 0x3000));
        assert!(table.register(0x2000, 0x4000));
        assert!(table.forget(0x1000, 0x3000));
        assert!(!table.contains(0x1000));
        assert!(table.contains(0x2500));
    }

    #[test]
    fn concurrent_writers_and_readers_stay_consistent() {
        // Writers register/forget disjoint ranges while readers
        // scan: no deadlock, no phantom coverage outside every
        // range ever registered, and the table ends empty.
        use std::sync::Arc;
        let table = Arc::new(RxRangeTable::<64>::new());
        let mut handles = Vec::new();
        for i in 0..8usize {
            let table = Arc::clone(&table);
            handles.push(std::thread::spawn(move || {
                let start = 0x10_0000 + i * 0x1_0000;
                for _ in 0..200 {
                    assert!(table.register(start, start + 0x8000));
                    assert!(table.contains(start));
                    assert!(table.forget(start, start + 0x8000));
                }
            }));
        }
        for _ in 0..4 {
            let table = Arc::clone(&table);
            handles.push(std::thread::spawn(move || {
                for _ in 0..200 {
                    // Any answer is fine mid-flight; the scan
                    // must simply never panic or hang, and the
                    // gap half of each stride is never
                    // registered, so it must never be covered.
                    for i in 0..8usize {
                        let start = 0x10_0000 + i * 0x1_0000;
                        let _ = table.contains(start);
                        assert!(!table.contains(start + 0xC000));
                    }
                }
            }));
        }
        for handle in handles {
            handle.join().unwrap();
        }
        assert_eq!(table.count(), 0);
        assert_eq!(table.overflow_count(), 0);
    }
}
