//! Mach memory entries: root entries and sub-range views.
//!
//! A memory entry is the handle `mach_make_memory_entry` /
//! `mach_make_memory_entry_64` return for a range of a memory
//! object: another task maps the entry, not the object, so the
//! entry fixes the range and the mutability the holder may use.
//! Until now those two symbols were registry entries only; there
//! was no entry table behind them. This module is that table's
//! core: root entries that own a backing of a given size, and
//! sub-range views that share a root's backing at a base offset.
//!
//! Semantics (oracle: tiann/iDroid commit 88b4b97, #1292,
//! GPL-3.0, semantics and architecture only, no code copied):
//!
//! - A view of a view flattens: the new entry points at the
//!   root backing directly, at the accumulated offset, never at
//!   the intermediate view. Freeing the intermediate view
//!   therefore cannot strand the nested one.
//! - A request covering the whole root object retains the root
//!   entry itself (its port count goes up, no new entry is
//!   made). A request covering a whole view but only part of
//!   the root is not whole-object: it makes a flattened view,
//!   so a view can never widen into its root.
//! - Base and length are bounds-checked against the parent
//!   entry's range (and the flattened range against the root
//!   size), with overflow in either addition reported as its
//!   own error, distinct from merely out of bounds.
//! - Mutability is a filter, not a downgrade: a mutable view of
//!   an immutable entry is refused, and so is an immutable view
//!   of a mutable entry. The requested mutability must match
//!   the entry's exactly.
//! - A view holds a reference on its root backing, separate
//!   from the root's external port count, so releasing every
//!   external right to the root cannot free the backing under
//!   a live view.
//! - `collect` frees unreferenced views before roots in the
//!   same pass: freeing a view drops its backing reference,
//!   and a root that reaches zero because of that is freed in
//!   the same `collect`, not left for the next one.
//!
//! Limits, stated plainly: this is the entry-table core only.
//! There is no guest C dispatch for `_mach_make_memory_entry`
//! or `_mach_make_memory_entry_64` yet (the C function table is
//! full; wiring needs a slot), no byte backing or mapping of
//! an entry into a task, and no purgable, ownership, or
//! access-tracking state. Protection bits beyond the immutable
//! flag are not modeled.

use std::collections::HashMap;
use std::fmt;

/// A memory-entry handle. Ids are assigned monotonically from 1;
/// 0 is never a live entry, matching the null-port convention.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MemoryEntryId(pub u64);

/// Why a memory-entry operation was refused. Each refusal is a
/// distinct variant so a caller (and a test) can tell overflow
/// from out-of-bounds from a mutability mismatch.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryEntryError {
    /// No entry with this id exists (never made, or collected).
    UnknownEntry(MemoryEntryId),
    /// A root or a view of zero length.
    ZeroLength,
    /// Base plus length, or parent offset plus base, overflowed
    /// `u64` before any bounds comparison could be made.
    Overflow,
    /// The requested range falls outside the parent entry's
    /// range (or, flattened, outside the root).
    OutOfBounds {
        base: u64,
        length: u64,
        parent_length: u64,
    },
    /// Requested mutability does not match the entry's: a
    /// mutable view of an immutable entry, or the reverse.
    ImmutableMismatch {
        entry_immutable: bool,
        requested_immutable: bool,
    },
    /// `release` on an entry whose external port count is
    /// already zero. A view's backing reference on its root is
    /// not an external right and cannot be released this way.
    RefUnderflow(MemoryEntryId),
}

impl fmt::Display for MemoryEntryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownEntry(id) => write!(f, "unknown memory entry {}", id.0),
            Self::ZeroLength => write!(f, "memory entry of zero length"),
            Self::Overflow => write!(f, "memory entry range overflow"),
            Self::OutOfBounds {
                base,
                length,
                parent_length,
            } => write!(
                f,
                "memory entry range base {base} length {length} \
                 outside parent length {parent_length}"
            ),
            Self::ImmutableMismatch {
                entry_immutable,
                requested_immutable,
            } => write!(
                f,
                "memory entry immutable={entry_immutable}, \
                 requested immutable={requested_immutable}"
            ),
            Self::RefUnderflow(id) => {
                write!(f, "memory entry {} released below zero", id.0)
            }
        }
    }
}

impl std::error::Error for MemoryEntryError {}

/// A root entry: owns the backing every view of it shares.
/// `port_refs` counts external rights handed out; `backing_refs`
/// counts live views holding the backing. The two are kept
/// apart so an external release can never consume a view's
/// reference, and the root is collectable only when both are
/// zero.
struct RootEntry {
    size: u64,
    immutable: bool,
    port_refs: u32,
    backing_refs: u32,
}

/// A sub-range view: shares `root`'s backing at `offset` for
/// `length` bytes. `root` is always a root entry, never another
/// view; nesting is flattened at creation time.
struct ViewEntry {
    root: MemoryEntryId,
    offset: u64,
    length: u64,
    immutable: bool,
    port_refs: u32,
}

enum Entry {
    Root(RootEntry),
    View(ViewEntry),
}

impl Entry {
    fn length(&self) -> u64 {
        match self {
            Entry::Root(root) => root.size,
            Entry::View(view) => view.length,
        }
    }

    fn immutable(&self) -> bool {
        match self {
            Entry::Root(root) => root.immutable,
            Entry::View(view) => view.immutable,
        }
    }

    fn port_refs(&self) -> u32 {
        match self {
            Entry::Root(root) => root.port_refs,
            Entry::View(view) => view.port_refs,
        }
    }

    fn port_refs_mut(&mut self) -> &mut u32 {
        match self {
            Entry::Root(root) => &mut root.port_refs,
            Entry::View(view) => &mut view.port_refs,
        }
    }
}

/// A snapshot of one entry, flattened to its root backing:
/// `(root, offset, length)` is the range of the root this entry
/// covers, which for a root entry is `(itself, 0, size)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryEntryInfo {
    pub id: MemoryEntryId,
    pub root: MemoryEntryId,
    pub offset: u64,
    pub length: u64,
    pub immutable: bool,
    /// External rights outstanding on this entry.
    pub port_refs: u32,
    /// Live views holding this entry's backing. Roots only;
    /// always 0 for a view.
    pub backing_refs: u32,
    pub is_view: bool,
}

/// What one `collect` pass freed. Views are freed first, then
/// roots that reached zero in the same pass; both lists are in
/// id order so the result is deterministic.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CollectReport {
    pub freed_views: Vec<MemoryEntryId>,
    pub freed_roots: Vec<MemoryEntryId>,
}

impl CollectReport {
    pub fn is_empty(&self) -> bool {
        self.freed_views.is_empty() && self.freed_roots.is_empty()
    }
}

/// The memory-entry table: every live root and view, by id.
#[derive(Default)]
pub struct MemoryEntryTable {
    entries: HashMap<MemoryEntryId, Entry>,
    next_id: u64,
}

impl MemoryEntryTable {
    pub fn new() -> Self {
        Self {
            entries: HashMap::new(),
            next_id: 1,
        }
    }

    fn alloc_id(&mut self) -> MemoryEntryId {
        let id = MemoryEntryId(self.next_id);
        self.next_id += 1;
        id
    }

    /// Create a root entry owning a backing of `size` bytes.
    /// The caller receives the first external right, so the
    /// port count starts at 1. A zero-size root is refused.
    pub fn create_root(
        &mut self,
        size: u64,
        immutable: bool,
    ) -> Result<MemoryEntryId, MemoryEntryError> {
        if size == 0 {
            return Err(MemoryEntryError::ZeroLength);
        }
        let id = self.alloc_id();
        self.entries.insert(
            id,
            Entry::Root(RootEntry {
                size,
                immutable,
                port_refs: 1,
                backing_refs: 0,
            }),
        );
        Ok(id)
    }

    /// Make an entry for the range `[base, base + length)` of
    /// `parent`, with the requested mutability. This is the
    /// core of `mach_make_memory_entry`: `parent` may itself be
    /// a view, in which case the result is flattened onto the
    /// root backing at the accumulated offset.
    ///
    /// A range covering the whole root retains the root entry
    /// directly and returns its id. Any other range makes a new
    /// view entry holding a backing reference on the root. The
    /// caller receives one external right on the result either
    /// way.
    pub fn make_memory_entry(
        &mut self,
        parent: MemoryEntryId,
        base: u64,
        length: u64,
        immutable: bool,
    ) -> Result<MemoryEntryId, MemoryEntryError> {
        if length == 0 {
            return Err(MemoryEntryError::ZeroLength);
        }
        // Resolve the parent to its root backing first; every
        // check below is against the flattened range, which is
        // what makes nested views flatten instead of chain.
        let (root_id, parent_offset, parent_length, parent_immutable, root_size) =
            match self.entries.get(&parent) {
                None => return Err(MemoryEntryError::UnknownEntry(parent)),
                Some(Entry::Root(root)) => (parent, 0, root.size, root.immutable, root.size),
                Some(Entry::View(view)) => {
                    let root_size = match self.entries.get(&view.root) {
                        Some(Entry::Root(root)) => root.size,
                        // A view holds a backing reference, so its
                        // root cannot have been collected under it.
                        _ => return Err(MemoryEntryError::UnknownEntry(view.root)),
                    };
                    (
                        view.root,
                        view.offset,
                        view.length,
                        view.immutable,
                        root_size,
                    )
                }
            };

        // Mutability is a filter: mismatch in either direction
        // is refused, including for a whole-object request.
        if immutable != parent_immutable {
            return Err(MemoryEntryError::ImmutableMismatch {
                entry_immutable: parent_immutable,
                requested_immutable: immutable,
            });
        }

        // Overflow before bounds: a wrapping range is reported
        // as overflow, not as a small in-bounds range.
        let offset = parent_offset
            .checked_add(base)
            .ok_or(MemoryEntryError::Overflow)?;
        let parent_end = base.checked_add(length).ok_or(MemoryEntryError::Overflow)?;
        if parent_end > parent_length {
            return Err(MemoryEntryError::OutOfBounds {
                base,
                length,
                parent_length,
            });
        }
        // Defense in depth: the flattened range must also sit
        // inside the root. Parent bounds already imply this
        // while view invariants hold.
        let root_end = offset
            .checked_add(length)
            .ok_or(MemoryEntryError::Overflow)?;
        if root_end > root_size {
            return Err(MemoryEntryError::OutOfBounds {
                base,
                length,
                parent_length,
            });
        }

        // Whole-object: retain the root directly, no new entry.
        // Only a range covering the entire root qualifies; a
        // whole view of part of the root falls through to a
        // flattened view below and does not widen.
        if offset == 0 && length == root_size {
            if let Some(Entry::Root(root)) = self.entries.get_mut(&root_id) {
                root.port_refs += 1;
            }
            return Ok(root_id);
        }

        // The view holds a reference on the root backing for as
        // long as the view entry exists, referenced or not;
        // `collect` drops it when the view is freed.
        if let Some(Entry::Root(root)) = self.entries.get_mut(&root_id) {
            root.backing_refs += 1;
        }
        let id = self.alloc_id();
        self.entries.insert(
            id,
            Entry::View(ViewEntry {
                root: root_id,
                offset,
                length,
                immutable,
                port_refs: 1,
            }),
        );
        Ok(id)
    }

    /// Take another external right on an entry.
    pub fn retain(&mut self, id: MemoryEntryId) -> Result<(), MemoryEntryError> {
        match self.entries.get_mut(&id) {
            None => Err(MemoryEntryError::UnknownEntry(id)),
            Some(entry) => {
                *entry.port_refs_mut() += 1;
                Ok(())
            }
        }
    }

    /// Drop one external right on an entry. The entry itself is
    /// freed by `collect` once its count reaches zero; releasing
    /// below zero is refused and changes nothing.
    pub fn release(&mut self, id: MemoryEntryId) -> Result<(), MemoryEntryError> {
        match self.entries.get_mut(&id) {
            None => Err(MemoryEntryError::UnknownEntry(id)),
            Some(entry) => {
                let refs = entry.port_refs_mut();
                if *refs == 0 {
                    return Err(MemoryEntryError::RefUnderflow(id));
                }
                *refs -= 1;
                Ok(())
            }
        }
    }

    /// Free every entry with no external rights, views before
    /// roots, in one pass. Freeing a view drops its backing
    /// reference, so a root whose last reference was that view
    /// is freed by the same pass. A root still held by a
    /// referenced view survives however few external rights it
    /// has.
    pub fn collect(&mut self) -> CollectReport {
        let mut report = CollectReport::default();

        // Views first: each freed view releases its backing
        // reference before roots are considered.
        let mut dead_views: Vec<MemoryEntryId> = self
            .entries
            .iter()
            .filter_map(|(id, entry)| match entry {
                Entry::View(view) if view.port_refs == 0 => Some(*id),
                _ => None,
            })
            .collect();
        dead_views.sort_unstable();
        for id in dead_views {
            if let Some(Entry::View(view)) = self.entries.remove(&id) {
                if let Some(Entry::Root(root)) = self.entries.get_mut(&view.root) {
                    root.backing_refs = root.backing_refs.saturating_sub(1);
                }
                report.freed_views.push(id);
            }
        }

        // Then roots: collectable only with no external rights
        // and no live view holding the backing.
        let mut dead_roots: Vec<MemoryEntryId> = self
            .entries
            .iter()
            .filter_map(|(id, entry)| match entry {
                Entry::Root(root) if root.port_refs == 0 && root.backing_refs == 0 => Some(*id),
                _ => None,
            })
            .collect();
        dead_roots.sort_unstable();
        for id in dead_roots {
            if self.entries.remove(&id).is_some() {
                report.freed_roots.push(id);
            }
        }

        report
    }

    /// Flattened snapshot of one entry, or `None` if unknown.
    pub fn info(&self, id: MemoryEntryId) -> Option<MemoryEntryInfo> {
        match self.entries.get(&id)? {
            Entry::Root(root) => Some(MemoryEntryInfo {
                id,
                root: id,
                offset: 0,
                length: root.size,
                immutable: root.immutable,
                port_refs: root.port_refs,
                backing_refs: root.backing_refs,
                is_view: false,
            }),
            Entry::View(view) => Some(MemoryEntryInfo {
                id,
                root: view.root,
                offset: view.offset,
                length: view.length,
                immutable: view.immutable,
                port_refs: view.port_refs,
                backing_refs: 0,
                is_view: true,
            }),
        }
    }

    pub fn contains(&self, id: MemoryEntryId) -> bool {
        self.entries.contains_key(&id)
    }

    /// Live entries, roots and views together.
    pub fn entry_count(&self) -> usize {
        self.entries.len()
    }

    /// External rights outstanding on an entry, if it exists.
    pub fn port_refs(&self, id: MemoryEntryId) -> Option<u32> {
        self.entries.get(&id).map(|entry| entry.port_refs())
    }

    /// Length of the range an entry covers, if it exists.
    pub fn length(&self, id: MemoryEntryId) -> Option<u64> {
        self.entries.get(&id).map(|entry| entry.length())
    }

    /// Whether an entry is immutable, if it exists.
    pub fn is_immutable(&self, id: MemoryEntryId) -> Option<bool> {
        self.entries.get(&id).map(|entry| entry.immutable())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn root_entry_reports_itself() {
        let mut table = MemoryEntryTable::new();
        let root = table.create_root(0x4000, false).unwrap();
        let info = table.info(root).unwrap();
        assert_eq!(info.root, root);
        assert_eq!(info.offset, 0);
        assert_eq!(info.length, 0x4000);
        assert!(!info.immutable);
        assert!(!info.is_view);
        assert_eq!(info.port_refs, 1);
        assert_eq!(info.backing_refs, 0);
        assert_eq!(table.entry_count(), 1);
    }

    #[test]
    fn subrange_view_shares_root_backing_at_offset() {
        let mut table = MemoryEntryTable::new();
        let root = table.create_root(0x4000, false).unwrap();
        let view = table.make_memory_entry(root, 0x1000, 0x800, false).unwrap();
        assert_ne!(view, root);
        let info = table.info(view).unwrap();
        assert!(info.is_view);
        assert_eq!(info.root, root);
        assert_eq!(info.offset, 0x1000);
        assert_eq!(info.length, 0x800);
        // The view holds a backing reference on the root; the
        // root's external port count is untouched.
        let root_info = table.info(root).unwrap();
        assert_eq!(root_info.backing_refs, 1);
        assert_eq!(root_info.port_refs, 1);
    }

    #[test]
    fn nested_views_flatten_to_root_with_accumulated_offset() {
        let mut table = MemoryEntryTable::new();
        let root = table.create_root(0x1_0000, false).unwrap();
        let outer = table
            .make_memory_entry(root, 0x4000, 0x4000, false)
            .unwrap();
        let inner = table
            .make_memory_entry(outer, 0x1000, 0x1000, false)
            .unwrap();
        let info = table.info(inner).unwrap();
        // Flattened: root directly, offsets accumulated, no
        // reference to the intermediate view.
        assert_eq!(info.root, root);
        assert_eq!(info.offset, 0x5000);
        assert_eq!(info.length, 0x1000);
        // Both views hold the root backing directly.
        assert_eq!(table.info(root).unwrap().backing_refs, 2);
        // Freeing the intermediate view cannot strand the inner
        // one: it never pointed at the intermediate.
        table.release(outer).unwrap();
        let report = table.collect();
        assert_eq!(report.freed_views, vec![outer]);
        assert!(report.freed_roots.is_empty());
        assert!(table.contains(inner));
        assert_eq!(table.info(root).unwrap().backing_refs, 1);
    }

    #[test]
    fn whole_object_request_retains_root_directly() {
        let mut table = MemoryEntryTable::new();
        let root = table.create_root(0x4000, true).unwrap();
        let again = table.make_memory_entry(root, 0, 0x4000, true).unwrap();
        assert_eq!(again, root);
        // No new entry; the root's port count took the right.
        assert_eq!(table.entry_count(), 1);
        assert_eq!(table.port_refs(root), Some(2));
        assert_eq!(table.info(root).unwrap().backing_refs, 0);
    }

    #[test]
    fn whole_view_does_not_widen_into_root() {
        let mut table = MemoryEntryTable::new();
        let root = table.create_root(0x4000, false).unwrap();
        let view = table
            .make_memory_entry(root, 0x1000, 0x1000, false)
            .unwrap();
        // The whole view, but only part of the root: a new
        // flattened view, not the root itself.
        let whole_view = table.make_memory_entry(view, 0, 0x1000, false).unwrap();
        assert_ne!(whole_view, root);
        assert_ne!(whole_view, view);
        let info = table.info(whole_view).unwrap();
        assert!(info.is_view);
        assert_eq!(info.root, root);
        assert_eq!(info.offset, 0x1000);
        assert_eq!(info.length, 0x1000);
    }

    #[test]
    fn bounds_checked_against_parent_range() {
        let mut table = MemoryEntryTable::new();
        let root = table.create_root(0x4000, false).unwrap();
        // Base past the end.
        assert_eq!(
            table.make_memory_entry(root, 0x4000, 1, false),
            Err(MemoryEntryError::OutOfBounds {
                base: 0x4000,
                length: 1,
                parent_length: 0x4000,
            })
        );
        // Base inside, length running past the end.
        assert!(matches!(
            table.make_memory_entry(root, 0x3f00, 0x200, false),
            Err(MemoryEntryError::OutOfBounds { .. })
        ));
        // Exactly to the end is in bounds.
        assert!(table.make_memory_entry(root, 0x3f00, 0x100, false).is_ok());
        // A nested request inside the root but outside the
        // parent view is refused against the view, not the root.
        let view = table
            .make_memory_entry(root, 0x1000, 0x1000, false)
            .unwrap();
        assert_eq!(
            table.make_memory_entry(view, 0x800, 0x1000, false),
            Err(MemoryEntryError::OutOfBounds {
                base: 0x800,
                length: 0x1000,
                parent_length: 0x1000,
            })
        );
    }

    #[test]
    fn overflow_is_distinct_from_out_of_bounds() {
        let mut table = MemoryEntryTable::new();
        let root = table.create_root(0x4000, false).unwrap();
        // Base + length wraps.
        assert_eq!(
            table.make_memory_entry(root, u64::MAX - 0x10, 0x100, false),
            Err(MemoryEntryError::Overflow)
        );
        // Accumulated offset wraps: parent view sits at 0x1000,
        // base is near the top of the address space.
        let view = table
            .make_memory_entry(root, 0x1000, 0x1000, false)
            .unwrap();
        assert_eq!(
            table.make_memory_entry(view, u64::MAX - 0x800, 1, false),
            Err(MemoryEntryError::Overflow)
        );
        // A huge but non-wrapping range is out of bounds, not
        // overflow.
        assert!(matches!(
            table.make_memory_entry(root, 0x1_0000_0000, 0x1000, false),
            Err(MemoryEntryError::OutOfBounds { .. })
        ));
    }

    #[test]
    fn immutable_filter_refuses_both_directions() {
        let mut table = MemoryEntryTable::new();
        let immutable_root = table.create_root(0x4000, true).unwrap();
        let mutable_root = table.create_root(0x4000, false).unwrap();
        // Mutable view of an immutable entry.
        assert_eq!(
            table.make_memory_entry(immutable_root, 0, 0x1000, false),
            Err(MemoryEntryError::ImmutableMismatch {
                entry_immutable: true,
                requested_immutable: false,
            })
        );
        // Immutable view of a mutable entry.
        assert_eq!(
            table.make_memory_entry(mutable_root, 0, 0x1000, true),
            Err(MemoryEntryError::ImmutableMismatch {
                entry_immutable: false,
                requested_immutable: true,
            })
        );
        // The filter applies to whole-object requests too: no
        // retaining the root under the wrong mutability.
        assert!(matches!(
            table.make_memory_entry(immutable_root, 0, 0x4000, false),
            Err(MemoryEntryError::ImmutableMismatch { .. })
        ));
        assert_eq!(table.port_refs(immutable_root), Some(1));
        // Matching mutability succeeds in both cases, and a
        // view inherits it for nested requests.
        let view = table
            .make_memory_entry(immutable_root, 0x1000, 0x1000, true)
            .unwrap();
        assert_eq!(table.is_immutable(view), Some(true));
        assert!(matches!(
            table.make_memory_entry(view, 0, 0x100, false),
            Err(MemoryEntryError::ImmutableMismatch { .. })
        ));
        assert!(table
            .make_memory_entry(mutable_root, 0, 0x1000, false)
            .is_ok());
    }

    #[test]
    fn zero_length_and_unknown_entries_are_refused() {
        let mut table = MemoryEntryTable::new();
        assert_eq!(
            table.create_root(0, false),
            Err(MemoryEntryError::ZeroLength)
        );
        let root = table.create_root(0x1000, false).unwrap();
        assert_eq!(
            table.make_memory_entry(root, 0, 0, false),
            Err(MemoryEntryError::ZeroLength)
        );
        let unknown = MemoryEntryId(9999);
        assert_eq!(
            table.make_memory_entry(unknown, 0, 0x100, false),
            Err(MemoryEntryError::UnknownEntry(unknown))
        );
        assert_eq!(
            table.retain(unknown),
            Err(MemoryEntryError::UnknownEntry(unknown))
        );
        assert_eq!(
            table.release(unknown),
            Err(MemoryEntryError::UnknownEntry(unknown))
        );
        assert_eq!(table.info(unknown), None);
    }

    #[test]
    fn collect_frees_views_before_roots_in_same_pass() {
        let mut table = MemoryEntryTable::new();
        let root = table.create_root(0x4000, false).unwrap();
        let view = table
            .make_memory_entry(root, 0x1000, 0x1000, false)
            .unwrap();
        // Drop every external right. The root still has the
        // view's backing reference, so only freeing the view
        // first lets the root go in the same pass.
        table.release(view).unwrap();
        table.release(root).unwrap();
        let report = table.collect();
        assert_eq!(report.freed_views, vec![view]);
        assert_eq!(report.freed_roots, vec![root]);
        assert_eq!(table.entry_count(), 0);
        // A second pass has nothing to do.
        assert!(table.collect().is_empty());
    }

    #[test]
    fn referenced_view_keeps_root_backing_alive() {
        let mut table = MemoryEntryTable::new();
        let root = table.create_root(0x4000, false).unwrap();
        let view = table
            .make_memory_entry(root, 0x1000, 0x1000, false)
            .unwrap();
        // Root's external rights are gone, but the live view
        // holds the backing: nothing is collectable.
        table.release(root).unwrap();
        assert!(table.collect().is_empty());
        assert!(table.contains(root));
        // Releasing the view makes both collectable, view first.
        table.release(view).unwrap();
        let report = table.collect();
        assert_eq!(report.freed_views, vec![view]);
        assert_eq!(report.freed_roots, vec![root]);
    }

    #[test]
    fn retain_release_and_underflow() {
        let mut table = MemoryEntryTable::new();
        let root = table.create_root(0x1000, false).unwrap();
        table.retain(root).unwrap();
        assert_eq!(table.port_refs(root), Some(2));
        table.release(root).unwrap();
        // Still referenced: collect leaves it alone.
        assert!(table.collect().is_empty());
        table.release(root).unwrap();
        // Below zero is refused and changes nothing; the entry
        // waits for collect.
        assert_eq!(
            table.release(root),
            Err(MemoryEntryError::RefUnderflow(root))
        );
        assert_eq!(table.port_refs(root), Some(0));
        let report = table.collect();
        assert_eq!(report.freed_roots, vec![root]);
        assert!(!table.contains(root));
    }

    #[test]
    fn external_release_cannot_consume_backing_reference() {
        let mut table = MemoryEntryTable::new();
        let root = table.create_root(0x4000, false).unwrap();
        let view = table.make_memory_entry(root, 0, 0x1000, false).unwrap();
        table.release(root).unwrap();
        // The root's external count is zero; another release is
        // underflow, not a bite out of the view's backing ref.
        assert_eq!(
            table.release(root),
            Err(MemoryEntryError::RefUnderflow(root))
        );
        assert_eq!(table.info(root).unwrap().backing_refs, 1);
        assert!(table.collect().is_empty());
        assert!(table.contains(view));
    }
}
