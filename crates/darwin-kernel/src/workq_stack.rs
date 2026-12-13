//! Workqueue thread-stack layout: fixed-size stack, hard
//! guard page, pthread struct above the stack.
//!
//! Oracle: ipswrun 2396684 (MIT), notes in
//! `docs/reference/ipswrun.md` round 71. libpthread
//! `workq_create_threadstack` maps the stack and the pthread
//! struct read/write and denies access to the lowest page.
//! The stack is fixed-size: descending past its base faults
//! on the guard page. It never grows the way the main-thread
//! stack does (`Backing15::Stack` in round 15 grows into its
//! guard page), and the fault lands before any write can
//! reach the pthread struct.
//!
//! Layout of one allocation, low to high:
//!
//! ```text
//! [ guard page ][ fixed stack, RW ][ pthread struct page, RW ]
//! ^ base         ^ stack_base       ^ struct_base = stack_top
//! ```
//!
//! The usable stack top (`stack_top`, the initial SP side) is
//! the struct page base; the struct sits above/outside the
//! guard, in its own RW page. Teardown releases the whole
//! mapping: all three regions leave the page ledger and the
//! address range returns to the free list.
//!
//! This is the address-space model over `VmFaults15`, wired
//! into `Workq8` thread creation/exit in round 8. The real
//! guest dispatch stack (`RealMapping::new_stack` in
//! `run_guest_job`) does not use this layout yet: denying the
//! lowest host page there needs a guest-memory guard-page
//! mapping at the host granule, which is a separate slice.

use std::collections::HashMap;

use crate::round15::{Access15, Backing15, FaultOutcome15, Region15, VmFaults15, PAGE_SIZE_15};

/// Model page size for the layout; the guard is one page.
pub const WORKQ_STACK_PAGE: u64 = PAGE_SIZE_15;

/// Stack size a workqueue thread gets when the caller does
/// not name one. Matches the runtime's default thread stack
/// (`DEFAULT_THREAD_STACK_SIZE`); it is a runtime choice, not
/// an oracle value.
pub const DEFAULT_WORKQ_STACK_SIZE: u64 = 64 * 1024;

/// Bytes reserved above the stack for the pthread struct: one
/// page, RW, outside the guard.
pub const WORKQ_PTHREAD_STRUCT_SIZE: u64 = PAGE_SIZE_15;

/// First allocation base. Deterministic so probes can name
/// addresses; freed ranges are reused before the arena grows.
const WORKQ_STACK_ARENA_BASE: u64 = 0x0000_6000_0000_0000;

/// Addresses of one workqueue thread-stack allocation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct WorkqStackLayout {
    /// Mapping base: the guard page.
    pub base: u64,
    /// Guard page base (== `base`); any access faults.
    pub guard_base: u64,
    /// Lowest usable stack address, one page above the guard.
    pub stack_base: u64,
    /// Usable stack top (initial SP side), exclusive.
    pub stack_top: u64,
    /// Pthread struct page base (== `stack_top`), RW.
    pub struct_base: u64,
    /// Fixed usable stack size; never grows.
    pub stack_size: u64,
    /// Whole mapping size: guard + stack + struct page.
    pub mapping_size: u64,
}

struct Allocation {
    layout: WorkqStackLayout,
    /// Bytes for the stack and struct pages (guard has none),
    /// indexed from `stack_base`.
    storage: Vec<u8>,
}

/// Allocator for workqueue thread stacks over a `VmFaults15`
/// page ledger. Allocation registers three regions (guard,
/// RW stack, RW struct page); the stack region is anonymous,
/// never `Backing15::Stack`, so a guard fault cannot grow it.
pub struct WorkqStacks {
    vm: VmFaults15,
    live: HashMap<u64, Allocation>,
    next_id: u64,
    next_base: u64,
    /// Freed (base, mapping_size) ranges, reused first-fit.
    free_ranges: Vec<(u64, u64)>,
}

impl WorkqStacks {
    pub fn new() -> Self {
        Self {
            vm: VmFaults15::new15(),
            live: HashMap::new(),
            next_id: 1,
            next_base: WORKQ_STACK_ARENA_BASE,
            free_ranges: Vec::new(),
        }
    }

    pub fn live_count(&self) -> usize {
        self.live.len()
    }

    /// Regions currently in the page ledger: three per live
    /// allocation, zero when nothing is live.
    pub fn region_count(&self) -> usize {
        self.vm.region_count15()
    }

    pub fn layout(&self, id: u64) -> Option<WorkqStackLayout> {
        self.live.get(&id).map(|a| a.layout)
    }

    pub fn guard_faults(&self) -> u64 {
        self.vm.stats.guard_faults
    }

    pub fn stack_growths(&self) -> u64 {
        self.vm.stats.stack_growths
    }

    /// Allocate one fixed-size workqueue thread stack.
    /// `stack_size` rounds up to whole pages; zero is refused.
    /// Returns the allocation id and its layout.
    pub fn alloc(&mut self, stack_size: u64) -> Result<(u64, WorkqStackLayout), &'static str> {
        if stack_size == 0 {
            return Err("workqueue stack size must be non-zero");
        }
        let stack_size = stack_size.div_ceil(WORKQ_STACK_PAGE) * WORKQ_STACK_PAGE;
        let mapping_size = WORKQ_STACK_PAGE + stack_size + WORKQ_PTHREAD_STRUCT_SIZE;
        let base = match self
            .free_ranges
            .iter()
            .position(|&(_, size)| size == mapping_size)
        {
            Some(index) => self.free_ranges.remove(index).0,
            None => {
                let base = self.next_base;
                self.next_base += mapping_size;
                base
            }
        };
        let layout = WorkqStackLayout {
            base,
            guard_base: base,
            stack_base: base + WORKQ_STACK_PAGE,
            stack_top: base + WORKQ_STACK_PAGE + stack_size,
            struct_base: base + WORKQ_STACK_PAGE + stack_size,
            stack_size,
            mapping_size,
        };
        let regions = [
            Region15 {
                base: layout.guard_base,
                size: WORKQ_STACK_PAGE,
                read: false,
                write: false,
                exec: false,
                max_write: false,
                backing: Backing15::Guard,
            },
            Region15 {
                base: layout.stack_base,
                size: stack_size,
                read: true,
                write: true,
                exec: false,
                max_write: true,
                backing: Backing15::Anonymous,
            },
            Region15 {
                base: layout.struct_base,
                size: WORKQ_PTHREAD_STRUCT_SIZE,
                read: true,
                write: true,
                exec: false,
                max_write: true,
                backing: Backing15::Anonymous,
            },
        ];
        for (index, region) in regions.clone().into_iter().enumerate() {
            if let Err(err) = self.vm.add_region15(region) {
                // Roll back the regions already registered so a
                // failed allocation leaves no partial mapping.
                for added in &regions[..index] {
                    self.vm.remove_region15(added.base);
                }
                self.free_ranges.push((base, mapping_size));
                return Err(err);
            }
        }
        let id = self.next_id;
        self.next_id += 1;
        self.live.insert(
            id,
            Allocation {
                layout,
                storage: vec![0u8; (stack_size + WORKQ_PTHREAD_STRUCT_SIZE) as usize],
            },
        );
        Ok((id, layout))
    }

    /// Release the whole mapping: guard, stack, and struct
    /// regions leave the ledger and the range returns to the
    /// free list. False for an unknown or already-freed id.
    pub fn free(&mut self, id: u64) -> bool {
        let Some(allocation) = self.live.remove(&id) else {
            return false;
        };
        let layout = allocation.layout;
        self.vm.remove_region15(layout.guard_base);
        self.vm.remove_region15(layout.stack_base);
        self.vm.remove_region15(layout.struct_base);
        self.free_ranges.push((layout.base, layout.mapping_size));
        true
    }

    /// Fault-check every page a range touches. Returns the
    /// first faulting outcome, or the last page's outcome
    /// when the whole range is accessible. No bytes move on a
    /// fault, so a guard write cannot partially land.
    fn fault_range(&mut self, addr: u64, len: usize, access: Access15) -> FaultOutcome15 {
        if len == 0 {
            return self.vm.fault15(addr, access);
        }
        let mut page = addr & !(WORKQ_STACK_PAGE - 1);
        let end = addr.saturating_add(len as u64);
        let mut outcome = FaultOutcome15::Resident;
        while page < end {
            outcome = self.vm.fault15(page.max(addr), access);
            if matches!(
                outcome,
                FaultOutcome15::GuardFault
                    | FaultOutcome15::ProtectionFault
                    | FaultOutcome15::InvalidAddress
                    | FaultOutcome15::StackOverflow
            ) {
                return outcome;
            }
            page += WORKQ_STACK_PAGE;
        }
        outcome
    }

    /// Write `bytes` at `addr` in allocation `id`. A write
    /// into the guard page returns `GuardFault` and stores
    /// nothing; the stack does not grow to meet it.
    pub fn write(&mut self, id: u64, addr: u64, bytes: &[u8]) -> FaultOutcome15 {
        let Some(layout) = self.layout(id) else {
            return FaultOutcome15::InvalidAddress;
        };
        if !Self::in_storage(layout, addr, bytes.len()) {
            // Guard and unmapped addresses report their fault;
            // an address in some other mapping is not this
            // allocation's to write.
            let outcome = self.fault_range(addr, bytes.len(), Access15::Write);
            return if matches!(outcome, FaultOutcome15::GuardFault) {
                outcome
            } else {
                FaultOutcome15::InvalidAddress
            };
        }
        let outcome = self.fault_range(addr, bytes.len(), Access15::Write);
        if matches!(
            outcome,
            FaultOutcome15::GuardFault
                | FaultOutcome15::ProtectionFault
                | FaultOutcome15::InvalidAddress
                | FaultOutcome15::StackOverflow
        ) {
            return outcome;
        }
        let allocation = self.live.get_mut(&id).expect("checked above");
        let offset = (addr - allocation.layout.stack_base) as usize;
        allocation.storage[offset..offset + bytes.len()].copy_from_slice(bytes);
        outcome
    }

    /// Read `len` bytes at `addr` in allocation `id`. A read
    /// touching the guard page faults the same way a write
    /// does.
    pub fn read(&mut self, id: u64, addr: u64, len: usize) -> Result<Vec<u8>, FaultOutcome15> {
        let Some(layout) = self.layout(id) else {
            return Err(FaultOutcome15::InvalidAddress);
        };
        if !Self::in_storage(layout, addr, len) {
            let outcome = self.fault_range(addr, len, Access15::Read);
            return Err(if matches!(outcome, FaultOutcome15::GuardFault) {
                outcome
            } else {
                FaultOutcome15::InvalidAddress
            });
        }
        let outcome = self.fault_range(addr, len, Access15::Read);
        if matches!(
            outcome,
            FaultOutcome15::GuardFault
                | FaultOutcome15::ProtectionFault
                | FaultOutcome15::InvalidAddress
                | FaultOutcome15::StackOverflow
        ) {
            return Err(outcome);
        }
        let allocation = self.live.get(&id).expect("checked above");
        let offset = (addr - allocation.layout.stack_base) as usize;
        Ok(allocation.storage[offset..offset + len].to_vec())
    }

    /// True when `[addr, addr+len)` lies in the stack or
    /// struct pages of `layout` (the guard is not storage).
    fn in_storage(layout: WorkqStackLayout, addr: u64, len: usize) -> bool {
        addr >= layout.stack_base
            && addr
                .checked_add(len as u64)
                .map_or(false, |end| end <= layout.base + layout.mapping_size)
    }

    /// Region snapshot for probes: (base, size, read, write,
    /// backing) per live region, in address order.
    pub fn regions(&self) -> Vec<(u64, u64, bool, bool, Backing15)> {
        self.vm
            .regions15()
            .iter()
            .map(|r| (r.base, r.size, r.read, r.write, r.backing))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn alloc_default(stacks: &mut WorkqStacks) -> (u64, WorkqStackLayout) {
        stacks.alloc(DEFAULT_WORKQ_STACK_SIZE).unwrap()
    }

    #[test]
    fn layout_is_guard_then_fixed_stack_then_struct_page() {
        let mut stacks = WorkqStacks::new();
        let (_id, layout) = alloc_default(&mut stacks);
        assert_eq!(layout.guard_base, layout.base);
        assert_eq!(layout.stack_base, layout.base + WORKQ_STACK_PAGE);
        assert_eq!(
            layout.stack_top,
            layout.stack_base + DEFAULT_WORKQ_STACK_SIZE
        );
        assert_eq!(layout.struct_base, layout.stack_top);
        assert_eq!(
            layout.mapping_size,
            WORKQ_STACK_PAGE + DEFAULT_WORKQ_STACK_SIZE + WORKQ_PTHREAD_STRUCT_SIZE
        );
        // Guard denied, stack and struct RW, stack not growable.
        assert_eq!(
            stacks.regions(),
            vec![
                (
                    layout.guard_base,
                    WORKQ_STACK_PAGE,
                    false,
                    false,
                    Backing15::Guard
                ),
                (
                    layout.stack_base,
                    DEFAULT_WORKQ_STACK_SIZE,
                    true,
                    true,
                    Backing15::Anonymous
                ),
                (
                    layout.struct_base,
                    WORKQ_PTHREAD_STRUCT_SIZE,
                    true,
                    true,
                    Backing15::Anonymous
                ),
            ]
        );
        // Non-page sizes round up; zero is refused.
        let (_id2, small) = stacks.alloc(1).unwrap();
        assert_eq!(small.stack_size, WORKQ_STACK_PAGE);
        assert!(stacks.alloc(0).is_err());
    }

    #[test]
    fn write_at_stack_top_and_struct_ok() {
        let mut stacks = WorkqStacks::new();
        let (id, layout) = alloc_default(&mut stacks);
        // Topmost stack word, just below the struct page.
        let top_word = layout.stack_top - 8;
        assert_eq!(
            stacks.write(id, top_word, &0xdead_beef_u64.to_le_bytes()),
            FaultOutcome15::ZeroFilled
        );
        assert_eq!(
            stacks.read(id, top_word, 8).unwrap(),
            0xdead_beef_u64.to_le_bytes()
        );
        // Lowest usable stack page is writable too.
        assert!(matches!(
            stacks.write(id, layout.stack_base, &[0xa5; 16]),
            FaultOutcome15::ZeroFilled | FaultOutcome15::Resident
        ));
        // Pthread struct page is RW.
        assert!(matches!(
            stacks.write(id, layout.struct_base, &[0x5a; 32]),
            FaultOutcome15::ZeroFilled | FaultOutcome15::Resident
        ));
        assert_eq!(
            stacks.read(id, layout.struct_base, 32).unwrap(),
            vec![0x5a; 32]
        );
    }

    #[test]
    fn guard_write_faults_without_growing_and_struct_stays_intact() {
        let mut stacks = WorkqStacks::new();
        let (id, layout) = alloc_default(&mut stacks);
        // Seed the pthread struct and the stack bottom.
        let struct_bytes: Vec<u8> = (0..64u8).collect();
        stacks.write(id, layout.struct_base, &struct_bytes);
        stacks.write(id, layout.stack_base, &[0x11; 16]);

        // Descending one word past the stack base hits the
        // guard: hard fault, distinct from StackGrown.
        let outcome = stacks.write(id, layout.stack_base - 8, &[0xff; 8]);
        assert_eq!(outcome, FaultOutcome15::GuardFault);
        assert_ne!(
            outcome,
            FaultOutcome15::StackGrown {
                new_base: layout.guard_base
            }
        );
        // Read and execute-shaped access fault the same way;
        // repeated faults keep faulting (no growth, ever).
        assert_eq!(
            stacks.read(id, layout.guard_base, 8),
            Err(FaultOutcome15::GuardFault)
        );
        assert_eq!(
            stacks.write(id, layout.guard_base, &[0xff; 8]),
            FaultOutcome15::GuardFault
        );
        assert_eq!(stacks.guard_faults(), 3);
        assert_eq!(stacks.stack_growths(), 0);
        // Layout unchanged by the faults.
        assert_eq!(stacks.layout(id), Some(layout));
        // Pthread struct bytes intact after the guard faults,
        // and the stack bottom was not overwritten either.
        assert_eq!(
            stacks.read(id, layout.struct_base, 64).unwrap(),
            struct_bytes
        );
        assert_eq!(
            stacks.read(id, layout.stack_base, 16).unwrap(),
            vec![0x11; 16]
        );
    }

    #[test]
    fn spanning_write_into_guard_stores_nothing() {
        let mut stacks = WorkqStacks::new();
        let (id, layout) = alloc_default(&mut stacks);
        stacks.write(id, layout.stack_base, &[0x22; 16]);
        // A write straddling guard and stack base faults as a
        // whole; the stack bytes it would have covered stay.
        let outcome = stacks.write(id, layout.stack_base - 4, &[0xff; 16]);
        assert_eq!(outcome, FaultOutcome15::GuardFault);
        assert_eq!(
            stacks.read(id, layout.stack_base, 16).unwrap(),
            vec![0x22; 16]
        );
    }

    #[test]
    fn repeated_alloc_free_does_not_leak_regions() {
        let mut stacks = WorkqStacks::new();
        assert_eq!(stacks.region_count(), 0);
        let mut first_base = None;
        for _ in 0..64 {
            let (id, layout) = alloc_default(&mut stacks);
            // Freed ranges are reused: same base every round.
            assert_eq!(*first_base.get_or_insert(layout.base), layout.base);
            assert_eq!(stacks.live_count(), 1);
            assert_eq!(stacks.region_count(), 3);
            stacks.write(id, layout.stack_top - 8, &[1; 8]);
            assert!(stacks.free(id));
            assert_eq!(stacks.live_count(), 0);
            assert_eq!(stacks.region_count(), 0);
            // Double free and use-after-free are refused.
            assert!(!stacks.free(id));
            assert_eq!(
                stacks.write(id, layout.stack_base, &[1; 8]),
                FaultOutcome15::InvalidAddress
            );
        }
        // Concurrent allocations get disjoint mappings and all
        // release cleanly.
        let mut ids = Vec::new();
        for _ in 0..8 {
            ids.push(alloc_default(&mut stacks).0);
        }
        assert_eq!(stacks.region_count(), 24);
        let mut bases: Vec<u64> = ids
            .iter()
            .map(|id| stacks.layout(*id).unwrap().base)
            .collect();
        bases.sort_unstable();
        bases.dedup();
        assert_eq!(bases.len(), 8);
        for id in ids {
            assert!(stacks.free(id));
        }
        assert_eq!(stacks.live_count(), 0);
        assert_eq!(stacks.region_count(), 0);
    }
}
