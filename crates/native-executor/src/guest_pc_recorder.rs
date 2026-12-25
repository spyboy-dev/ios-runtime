//! Guest-PC recorder: a fixed ring of the most recent guest
//! entries, readable from signal context.
//!
//! The SwiftUI fixture dies on the emulator tile tap with
//! SIGSEGV SI_KERNEL, fault address 0, and an all-zero
//! ucontext: the translator gives the host handler no guest
//! registers to work with. Bridge entries cannot be the
//! source (enter_guest validates pc != 0 before the
//! trampoline), so the null branch happens inside guest
//! code during one entry. This recorder names that entry:
//! every trampoline entry stamps its pc, sp, fp, lr, x0, x1
//! and nesting depth into a slot before branching to the
//! guest. The bridge crash-record signal writer reads the
//! ring back and prints the last entries, so the fault log
//! names the exact guest function that was running when it
//! branched to null. Entries are serialized by the
//! trampoline lock, and slots are plain atomics, so the
//! signal-context read needs no lock and no allocation.

use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// Ring slots kept. The last entry is the one running at
/// the fault; the ones before it name the host callback
/// chain that led there.
pub const RECORDER_SLOTS: usize = 16;

struct Slot {
    seq: AtomicU64,
    pc: AtomicU64,
    sp: AtomicU64,
    fp: AtomicU64,
    lr: AtomicU64,
    x0: AtomicU64,
    x1: AtomicU64,
    depth: AtomicU64,
}

const fn slot() -> Slot {
    Slot {
        seq: AtomicU64::new(0),
        pc: AtomicU64::new(0),
        sp: AtomicU64::new(0),
        fp: AtomicU64::new(0),
        lr: AtomicU64::new(0),
        x0: AtomicU64::new(0),
        x1: AtomicU64::new(0),
        depth: AtomicU64::new(0),
    }
}

static RING: [Slot; RECORDER_SLOTS] = [
    slot(),
    slot(),
    slot(),
    slot(),
    slot(),
    slot(),
    slot(),
    slot(),
    slot(),
    slot(),
    slot(),
    slot(),
    slot(),
    slot(),
    slot(),
    slot(),
];

static NEXT_SEQ: AtomicU64 = AtomicU64::new(1);
static ENTRY_DEPTH: AtomicUsize = AtomicUsize::new(0);

/// One recorded guest entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GuestEntryRecord {
    /// Monotonic entry sequence; 0 means never written.
    pub seq: u64,
    /// Guest pc the trampoline branched to.
    pub pc: u64,
    /// Guest stack pointer at entry.
    pub sp: u64,
    /// Guest frame pointer (x29) at entry.
    pub fp: u64,
    /// Guest link register (x30) at entry: the host return
    /// label, or 0 for a nested callback entry whose lr the
    /// caller did not set.
    pub lr: u64,
    /// Guest x0 at entry (self for IMP calls).
    pub x0: u64,
    /// Guest x1 at entry (selector for IMP calls).
    pub x1: u64,
    /// Nesting depth of guest entries on this thread stack.
    pub depth: u64,
}

/// Stamp one guest entry. Called from `enter_guest_once`
/// after validation, before the trampoline branch. Never
/// allocates; safe to call on every entry.
pub fn record_entry(pc: u64, sp: u64, fp: u64, lr: u64, x0: u64, x1: u64) {
    let seq = NEXT_SEQ.fetch_add(1, Ordering::Relaxed);
    let depth = ENTRY_DEPTH.fetch_add(1, Ordering::Relaxed) as u64 + 1;
    let slot = &RING[(seq as usize) % RECORDER_SLOTS];
    // Publish seq last-to-first is unnecessary: entries are
    // serialized by the trampoline lock, and the signal
    // reader only needs a consistent-enough last entry.
    slot.pc.store(pc, Ordering::Relaxed);
    slot.sp.store(sp, Ordering::Relaxed);
    slot.fp.store(fp, Ordering::Relaxed);
    slot.lr.store(lr, Ordering::Relaxed);
    slot.x0.store(x0, Ordering::Relaxed);
    slot.x1.store(x1, Ordering::Relaxed);
    slot.depth.store(depth, Ordering::Relaxed);
    slot.seq.store(seq, Ordering::Relaxed);
}

/// Mark one guest entry returned. Depth bookkeeping only;
/// the ring keeps the entry as history.
pub fn record_exit() {
    ENTRY_DEPTH.fetch_sub(1, Ordering::Relaxed);
}

/// Guest entries currently open across all threads. The
/// ring's per-entry depth is the depth at entry time, so a
/// frozen sequence alone cannot tell a guest still inside
/// that entry (current depth above zero: spinning or
/// blocked in guest/host code under it) from a host thread
/// blocked before its next entry (current depth zero).
/// The v0.247.0 SwiftUI launch hang froze at seq 1693,
/// depth 8, for 25 s with no way to split those two.
pub fn current_depth() -> u64 {
    ENTRY_DEPTH.load(Ordering::Relaxed) as u64
}

/// Snapshot the ring, oldest to newest, written slots only.
/// Signal-context safe: fixed array, atomic loads, no alloc
/// beyond the returned Vec (callers in signal context copy
/// out through `for_each_recorded` instead).
pub fn recorded_entries() -> Vec<GuestEntryRecord> {
    let mut out = Vec::new();
    for_each_recorded(|rec| out.push(*rec));
    out
}

/// Visit recorded entries oldest to newest without
/// allocating. For the bridge signal writer.
pub fn for_each_recorded(mut visit: impl FnMut(&GuestEntryRecord)) {
    let mut recs = [GuestEntryRecord::default(); RECORDER_SLOTS];
    let mut n = 0usize;
    for slot in &RING {
        let seq = slot.seq.load(Ordering::Relaxed);
        if seq == 0 {
            continue;
        }
        recs[n] = GuestEntryRecord {
            seq,
            pc: slot.pc.load(Ordering::Relaxed),
            sp: slot.sp.load(Ordering::Relaxed),
            fp: slot.fp.load(Ordering::Relaxed),
            lr: slot.lr.load(Ordering::Relaxed),
            x0: slot.x0.load(Ordering::Relaxed),
            x1: slot.x1.load(Ordering::Relaxed),
            depth: slot.depth.load(Ordering::Relaxed),
        };
        n += 1;
    }
    recs[..n].sort_by_key(|r| r.seq);
    for rec in &recs[..n] {
        visit(rec);
    }
}

/// The most recent recorded guest entry, if any. Signal
/// context safe.
pub fn last_entry() -> Option<GuestEntryRecord> {
    let mut best: Option<GuestEntryRecord> = None;
    for slot in &RING {
        let seq = slot.seq.load(Ordering::Relaxed);
        if seq == 0 {
            continue;
        }
        if best.is_none_or(|b| seq > b.seq) {
            best = Some(GuestEntryRecord {
                seq,
                pc: slot.pc.load(Ordering::Relaxed),
                sp: slot.sp.load(Ordering::Relaxed),
                fp: slot.fp.load(Ordering::Relaxed),
                lr: slot.lr.load(Ordering::Relaxed),
                x0: slot.x0.load(Ordering::Relaxed),
                x1: slot.x1.load(Ordering::Relaxed),
                depth: slot.depth.load(Ordering::Relaxed),
            });
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_and_reads_back_last_entry() {
        record_entry(0x1000, 0x2000, 0x2100, 0x3000, 0x4000, 0x5000);
        record_exit();
        let last = last_entry().expect("one entry recorded");
        assert_eq!(last.pc, 0x1000);
        assert_eq!(last.sp, 0x2000);
        assert_eq!(last.fp, 0x2100);
        assert_eq!(last.depth, 1);
        let all = recorded_entries();
        assert!(all.iter().any(|r| r.pc == 0x1000));
    }

    #[test]
    fn ring_keeps_newest_oldest_first() {
        for i in 0..4u64 {
            record_entry(0x9000 + i, 0, 0, 0, 0, 0);
            record_exit();
        }
        let all = recorded_entries();
        let pcs: Vec<u64> = all.iter().map(|r| r.pc).collect();
        // Whatever earlier tests recorded, these four are
        // consecutive at the tail in order.
        let tail = &pcs[pcs.len() - 4..];
        assert_eq!(tail, [0x9000, 0x9001, 0x9002, 0x9003]);
    }
}
