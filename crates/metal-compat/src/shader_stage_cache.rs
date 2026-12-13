//! Content-keyed shader stage cache: identical SPIR-V stage
//! bytecode reuses one created module across pipelines instead
//! of creating (and re-feeding the driver) a fresh module at
//! every pipeline creation.
//!
//! Shape (OneiOS `375d99d` stage reuse, MIT oracle only; see
//! `docs/reference/oneios.md` round-66 notes): stages shared
//! across pipelines are held once. The persistent pipeline
//! cache (`pipeline_cache.rs`) already carries compiled
//! pipelines across boots; this cache covers the within-session
//! half it cannot: module creation itself.
//!
//! Rules:
//!
//! - Keying is by SPIR-V content: a 64-bit FNV-1a hash of the
//!   words (seeded with the word count) selects candidates and
//!   the stored words are compared in full, so a hash collision
//!   can never hand back another stage's module.
//! - Every acquire returns a [`StageLease`] and increments the
//!   entry's reference count. The caller releases the lease
//!   only after the pipeline built from the module has been
//!   destroyed. Eviction considers only entries with zero
//!   references, so a module still referenced by a live
//!   pipeline is never destroyed by the cache.
//! - The cache is bounded by entry count and by total cached
//!   words. Eviction is least-recently-used among idle entries
//!   and runs on acquire and on release. When every entry over
//!   the bound is still referenced, the cache temporarily
//!   exceeds the bound rather than destroying a live module;
//!   the next release trims it back. A single stage larger
//!   than the word bound is still created and held while
//!   referenced, then evicted on release.
//! - Empty or malformed bytecode (shorter than the 5-word
//!   SPIR-V header, wrong magic, zero id bound) is refused
//!   with a typed [`ShaderStageError`] before the create
//!   callback runs. Deeper validation stays with the driver,
//!   which reports it at module creation.
//! - A failed creation caches nothing: the next acquire of the
//!   same words retries the create callback.
//!
//! The cache is generic over the module handle and takes
//! create/destroy callbacks, so it stays arch-independent:
//! `vulkan.rs` instantiates it with `vk::ShaderModule`, and
//! tests count creations through the callback seam without a
//! GPU.

use std::fmt;

/// SPIR-V magic number, first header word.
pub const SPIRV_MAGIC: u32 = 0x0723_0203;

/// Words in the SPIR-V module header (magic, version,
/// generator, id bound, schema).
pub const SPIRV_HEADER_WORDS: usize = 5;

/// Default bound on cached stages.
pub const DEFAULT_MAX_STAGE_ENTRIES: usize = 128;

/// Default bound on total cached SPIR-V words (4 MiB of
/// bytecode; driver module memory is additional).
pub const DEFAULT_MAX_CACHED_WORDS: usize = 1_048_576;

/// Why bytecode (or a cache limit) was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShaderStageError {
    /// No words at all.
    EmptyBytecode,
    /// Fewer words than the SPIR-V header.
    TruncatedHeader { words: usize },
    /// First word is not the SPIR-V magic.
    InvalidMagic { found: u32 },
    /// Header id bound (word 3) is zero; no valid module
    /// declares no ids.
    ZeroIdBound,
    /// A cache limit of zero would cache nothing and evict
    /// on every release; refused at construction.
    ZeroLimit,
}

impl fmt::Display for ShaderStageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyBytecode => write!(f, "empty SPIR-V bytecode"),
            Self::TruncatedHeader { words } => write!(
                f,
                "SPIR-V bytecode has {words} words, header needs {SPIRV_HEADER_WORDS}"
            ),
            Self::InvalidMagic { found } => {
                write!(f, "invalid SPIR-V magic {found:#010x}")
            }
            Self::ZeroIdBound => write!(f, "SPIR-V header id bound is zero"),
            Self::ZeroLimit => write!(f, "shader stage cache limit is zero"),
        }
    }
}

impl std::error::Error for ShaderStageError {}

/// An acquire that produced no lease: the bytecode was
/// refused, or the create callback failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AcquireStageError<E> {
    Invalid(ShaderStageError),
    Create(E),
}

impl<E: fmt::Display> fmt::Display for AcquireStageError<E> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Invalid(e) => write!(f, "{e}"),
            Self::Create(e) => write!(f, "shader module creation failed: {e}"),
        }
    }
}

impl<E: fmt::Debug + fmt::Display> std::error::Error for AcquireStageError<E> {}

/// Check the SPIR-V header shape the cache requires before
/// keying or creating anything.
pub fn validate_spirv_header(words: &[u32]) -> Result<(), ShaderStageError> {
    if words.is_empty() {
        return Err(ShaderStageError::EmptyBytecode);
    }
    if words.len() < SPIRV_HEADER_WORDS {
        return Err(ShaderStageError::TruncatedHeader { words: words.len() });
    }
    if words[0] != SPIRV_MAGIC {
        return Err(ShaderStageError::InvalidMagic { found: words[0] });
    }
    if words[3] == 0 {
        return Err(ShaderStageError::ZeroIdBound);
    }
    Ok(())
}

/// Content hash of a stage: FNV-1a 64 over the words, seeded
/// with the word count so a prefix cannot collide with the
/// whole. Candidates are always verified against the stored
/// words, so this hash only needs to distribute, not to be
/// collision-proof.
pub fn spirv_content_hash(words: &[u32]) -> u64 {
    let mut hash: u64 =
        0xcbf2_9ce4_8422_2325 ^ (words.len() as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    for &word in words {
        for byte in word.to_le_bytes() {
            hash ^= u64::from(byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    hash
}

/// One held reference to a cached stage. Release it through
/// [`ShaderStageCache::release`] after the pipeline built
/// from `handle` has been destroyed; until then the entry is
/// pinned against eviction. Dropping a lease without
/// releasing leaks the reference (the entry stays pinned,
/// never destroyed early), so every acquire site pairs with
/// exactly one release.
#[derive(Debug)]
pub struct StageLease<H> {
    id: u64,
    handle: H,
    reused: bool,
}

impl<H: Copy> StageLease<H> {
    /// The module handle to build a pipeline stage from.
    pub fn handle(&self) -> H {
        self.handle
    }

    /// True when an existing cached module was reused, false
    /// when this acquire created it.
    pub fn reused(&self) -> bool {
        self.reused
    }
}

/// Cache counters and occupancy, for logs and diagnostics.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ShaderStageCacheStats {
    pub entries: usize,
    pub cached_words: usize,
    /// Sum of outstanding lease references.
    pub live_refs: usize,
    pub hits: u64,
    pub misses: u64,
    /// Successful create-callback invocations.
    pub creations: u64,
    pub create_failures: u64,
    pub evictions: u64,
    /// Acquires refused for empty/invalid bytecode.
    pub refusals: u64,
}

struct StageEntry<H> {
    id: u64,
    hash: u64,
    words: Vec<u32>,
    handle: H,
    refs: usize,
    last_used: u64,
}

/// Bounded, refcounted, content-keyed stage cache. See the
/// module docs for the eviction and lifetime rules.
pub struct ShaderStageCache<H> {
    entries: Vec<StageEntry<H>>,
    max_entries: usize,
    max_cached_words: usize,
    next_id: u64,
    tick: u64,
    hits: u64,
    misses: u64,
    creations: u64,
    create_failures: u64,
    evictions: u64,
    refusals: u64,
}

impl<H: Copy> Default for ShaderStageCache<H> {
    fn default() -> Self {
        Self::with_limits(DEFAULT_MAX_STAGE_ENTRIES, DEFAULT_MAX_CACHED_WORDS)
            .expect("default limits are non-zero")
    }
}

impl<H: Copy> ShaderStageCache<H> {
    pub fn with_limits(
        max_entries: usize,
        max_cached_words: usize,
    ) -> Result<Self, ShaderStageError> {
        if max_entries == 0 || max_cached_words == 0 {
            return Err(ShaderStageError::ZeroLimit);
        }
        Ok(Self {
            entries: Vec::new(),
            max_entries,
            max_cached_words,
            next_id: 1,
            tick: 0,
            hits: 0,
            misses: 0,
            creations: 0,
            create_failures: 0,
            evictions: 0,
            refusals: 0,
        })
    }

    fn next_tick(&mut self) -> u64 {
        self.tick += 1;
        self.tick
    }

    fn cached_words(&self) -> usize {
        self.entries.iter().map(|e| e.words.len()).sum()
    }

    fn over_bound(&self) -> bool {
        self.entries.len() > self.max_entries || self.cached_words() > self.max_cached_words
    }

    /// Evict least-recently-used idle entries until within
    /// bounds. Stops when every remaining entry is referenced:
    /// live modules are never destroyed here.
    fn evict_idle_excess(&mut self, destroy: &mut impl FnMut(H)) {
        while self.over_bound() {
            let Some(index) = self
                .entries
                .iter()
                .enumerate()
                .filter(|(_, e)| e.refs == 0)
                .min_by_key(|(_, e)| e.last_used)
                .map(|(i, _)| i)
            else {
                break;
            };
            let entry = self.entries.remove(index);
            self.evictions += 1;
            destroy(entry.handle);
        }
    }

    /// Acquire a lease on the module for `words`, creating it
    /// through `create` only when no identical stage is
    /// cached. `destroy` receives handles evicted to make
    /// room (idle entries only). On a hit neither callback
    /// runs for the requested stage.
    pub fn acquire<E>(
        &mut self,
        words: &[u32],
        create: impl FnOnce(&[u32]) -> Result<H, E>,
        mut destroy: impl FnMut(H),
    ) -> Result<StageLease<H>, AcquireStageError<E>> {
        if let Err(e) = validate_spirv_header(words) {
            self.refusals += 1;
            return Err(AcquireStageError::Invalid(e));
        }
        let hash = spirv_content_hash(words);
        if let Some(entry) = self
            .entries
            .iter_mut()
            .find(|e| e.hash == hash && e.words.as_slice() == words)
        {
            entry.refs += 1;
            let tick = self.tick + 1;
            entry.last_used = tick;
            self.tick = tick;
            self.hits += 1;
            return Ok(StageLease {
                id: entry.id,
                handle: entry.handle,
                reused: true,
            });
        }
        self.misses += 1;
        let handle = match create(words) {
            Ok(handle) => handle,
            Err(e) => {
                self.create_failures += 1;
                return Err(AcquireStageError::Create(e));
            }
        };
        self.creations += 1;
        let id = self.next_id;
        self.next_id += 1;
        let tick = self.next_tick();
        self.entries.push(StageEntry {
            id,
            hash,
            words: words.to_vec(),
            handle,
            refs: 1,
            last_used: tick,
        });
        self.evict_idle_excess(&mut destroy);
        Ok(StageLease {
            id,
            handle,
            reused: false,
        })
    }

    /// Release one lease. Call only after the pipeline built
    /// from the lease's handle has been destroyed. Releasing
    /// may evict idle entries (possibly this one, when the
    /// cache is over its bound); evicted handles go to
    /// `destroy`. A lease whose entry is already gone (device
    /// teardown drained the cache) is a no-op.
    pub fn release(&mut self, lease: StageLease<H>, mut destroy: impl FnMut(H)) {
        if let Some(entry) = self.entries.iter_mut().find(|e| e.id == lease.id) {
            entry.refs = entry.refs.saturating_sub(1);
            let tick = self.tick + 1;
            entry.last_used = tick;
            self.tick = tick;
        }
        self.evict_idle_excess(&mut destroy);
    }

    /// Destroy and drop every idle entry; referenced entries
    /// stay. Returns how many were removed.
    pub fn drain_idle(&mut self, mut destroy: impl FnMut(H)) -> usize {
        let mut removed = 0;
        let mut index = 0;
        while index < self.entries.len() {
            if self.entries[index].refs == 0 {
                let entry = self.entries.remove(index);
                removed += 1;
                destroy(entry.handle);
            } else {
                index += 1;
            }
        }
        removed
    }

    /// Destroy and drop every entry, referenced or not. For
    /// device teardown only, after the device has gone idle
    /// and no pipeline can still reference a module.
    pub fn drain_all(&mut self, mut destroy: impl FnMut(H)) -> usize {
        let removed = self.entries.len();
        for entry in self.entries.drain(..) {
            destroy(entry.handle);
        }
        removed
    }

    /// True when identical bytecode already has a cached
    /// module (referenced or idle).
    pub fn is_cached(&self, words: &[u32]) -> bool {
        let hash = spirv_content_hash(words);
        self.entries
            .iter()
            .any(|e| e.hash == hash && e.words.as_slice() == words)
    }

    pub fn stats(&self) -> ShaderStageCacheStats {
        ShaderStageCacheStats {
            entries: self.entries.len(),
            cached_words: self.cached_words(),
            live_refs: self.entries.iter().map(|e| e.refs).sum(),
            hits: self.hits,
            misses: self.misses,
            creations: self.creations,
            create_failures: self.create_failures,
            evictions: self.evictions,
            refusals: self.refusals,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    /// Minimal header-valid SPIR-V-shaped words; `payload`
    /// distinguishes stages. The cache never parses past the
    /// header, and the fake create callback stands in for the
    /// driver, so no real module body is needed here.
    fn spv(payload: u32) -> Vec<u32> {
        vec![SPIRV_MAGIC, 0x0001_0000, 0, 16, 0, payload]
    }

    /// Counting create seam: handles are 1, 2, 3, ... in
    /// creation order.
    struct Seam {
        creations: Cell<u64>,
        destroyed: RefCell<Vec<u64>>,
    }

    impl Seam {
        fn new() -> Self {
            Self {
                creations: Cell::new(0),
                destroyed: RefCell::new(Vec::new()),
            }
        }

        fn acquire(
            &self,
            cache: &mut ShaderStageCache<u64>,
            words: &[u32],
        ) -> Result<StageLease<u64>, AcquireStageError<()>> {
            cache.acquire(
                words,
                |_| {
                    let n = self.creations.get() + 1;
                    self.creations.set(n);
                    Ok(n)
                },
                |h| self.destroyed.borrow_mut().push(h),
            )
        }

        fn release(&self, cache: &mut ShaderStageCache<u64>, lease: StageLease<u64>) {
            cache.release(lease, |h| self.destroyed.borrow_mut().push(h));
        }
    }

    #[test]
    fn duplicate_spirv_creates_one_module() {
        let seam = Seam::new();
        let mut cache = ShaderStageCache::default();
        let first = seam.acquire(&mut cache, &spv(7)).unwrap();
        // Same content, different allocation.
        let second = seam.acquire(&mut cache, &spv(7)).unwrap();
        assert_eq!(seam.creations.get(), 1, "duplicate stage created twice");
        assert_eq!(first.handle(), second.handle());
        assert!(!first.reused());
        assert!(second.reused());
        let stats = cache.stats();
        assert_eq!((stats.hits, stats.misses, stats.creations), (1, 1, 1));
        assert_eq!(stats.live_refs, 2);
        seam.release(&mut cache, first);
        seam.release(&mut cache, second);
        assert_eq!(cache.stats().live_refs, 0);
        assert!(
            seam.destroyed.borrow().is_empty(),
            "idle entry kept for reuse"
        );
        // Still cached after both pipelines are gone.
        let third = seam.acquire(&mut cache, &spv(7)).unwrap();
        assert!(third.reused());
        assert_eq!(seam.creations.get(), 1);
        seam.release(&mut cache, third);
    }

    #[test]
    fn distinct_bytecode_gets_distinct_entries() {
        let seam = Seam::new();
        let mut cache = ShaderStageCache::default();
        let a = seam.acquire(&mut cache, &spv(1)).unwrap();
        let b = seam.acquire(&mut cache, &spv(2)).unwrap();
        // Same length, differs only in the last word.
        let mut longer = spv(1);
        longer.push(9);
        let c = seam.acquire(&mut cache, &longer).unwrap();
        assert_eq!(seam.creations.get(), 3);
        assert_ne!(a.handle(), b.handle());
        assert_ne!(a.handle(), c.handle());
        assert_eq!(cache.stats().entries, 3);
        assert!(cache.is_cached(&spv(2)));
        assert!(!cache.is_cached(&spv(3)));
        seam.release(&mut cache, a);
        seam.release(&mut cache, b);
        seam.release(&mut cache, c);
    }

    #[test]
    fn eviction_never_destroys_a_referenced_module() {
        let seam = Seam::new();
        let mut cache = ShaderStageCache::with_limits(2, DEFAULT_MAX_CACHED_WORDS).unwrap();
        let a = seam.acquire(&mut cache, &spv(1)).unwrap();
        let b = seam.acquire(&mut cache, &spv(2)).unwrap();
        // Third stage pushes past the entry bound, but every
        // entry is referenced: nothing may be destroyed.
        let c = seam.acquire(&mut cache, &spv(3)).unwrap();
        assert_eq!(cache.stats().entries, 3, "bound exceeded while all live");
        assert!(seam.destroyed.borrow().is_empty());
        // Releasing A makes it the only idle entry; the trim
        // on release evicts it, not the still-live B or C.
        let a_handle = a.handle();
        seam.release(&mut cache, a);
        assert_eq!(seam.destroyed.borrow().as_slice(), &[a_handle]);
        assert_eq!(cache.stats().entries, 2);
        assert_eq!(cache.stats().evictions, 1);
        // B survived and is still a hit; A must be recreated.
        seam.release(&mut cache, b);
        seam.release(&mut cache, c);
        let b_again = seam.acquire(&mut cache, &spv(2)).unwrap();
        assert!(b_again.reused());
        seam.release(&mut cache, b_again);
        let before = seam.creations.get();
        let a_again = seam.acquire(&mut cache, &spv(1)).unwrap();
        assert!(!a_again.reused());
        assert_eq!(seam.creations.get(), before + 1);
        seam.release(&mut cache, a_again);
    }

    #[test]
    fn eviction_is_least_recently_used_among_idle() {
        let seam = Seam::new();
        let mut cache = ShaderStageCache::with_limits(2, DEFAULT_MAX_CACHED_WORDS).unwrap();
        let a = seam.acquire(&mut cache, &spv(1)).unwrap();
        seam.release(&mut cache, a);
        let b = seam.acquire(&mut cache, &spv(2)).unwrap();
        seam.release(&mut cache, b);
        // Inserting C evicts A, the least recently used idle.
        let c = seam.acquire(&mut cache, &spv(3)).unwrap();
        assert_eq!(seam.destroyed.borrow().len(), 1);
        assert!(!cache.is_cached(&spv(1)));
        assert!(cache.is_cached(&spv(2)));
        seam.release(&mut cache, c);
    }

    #[test]
    fn oversized_stage_held_while_referenced_then_evicted() {
        let seam = Seam::new();
        // Word bound smaller than one stage.
        let mut cache = ShaderStageCache::with_limits(8, 4).unwrap();
        let lease = seam.acquire(&mut cache, &spv(1)).unwrap();
        assert!(
            seam.destroyed.borrow().is_empty(),
            "live oversized stage kept"
        );
        seam.release(&mut cache, lease);
        assert_eq!(seam.destroyed.borrow().len(), 1, "evicted once idle");
        assert_eq!(cache.stats().entries, 0);
    }

    #[test]
    fn empty_and_invalid_bytecode_refused_without_creating() {
        let seam = Seam::new();
        let mut cache = ShaderStageCache::default();
        let cases: Vec<(Vec<u32>, ShaderStageError)> = vec![
            (vec![], ShaderStageError::EmptyBytecode),
            (
                vec![SPIRV_MAGIC, 0x0001_0000],
                ShaderStageError::TruncatedHeader { words: 2 },
            ),
            (
                vec![0x1234_5678, 0x0001_0000, 0, 16, 0],
                ShaderStageError::InvalidMagic { found: 0x1234_5678 },
            ),
            (
                vec![SPIRV_MAGIC, 0x0001_0000, 0, 0, 0],
                ShaderStageError::ZeroIdBound,
            ),
        ];
        for (words, expected) in cases {
            assert_eq!(
                seam.acquire(&mut cache, &words).unwrap_err(),
                AcquireStageError::Invalid(expected)
            );
        }
        assert_eq!(seam.creations.get(), 0, "refused bytecode reached create");
        assert_eq!(cache.stats().refusals, 4);
        assert_eq!(cache.stats().entries, 0);
        assert!(ShaderStageCache::<u64>::with_limits(0, 16).is_err());
        assert!(ShaderStageCache::<u64>::with_limits(16, 0).is_err());
    }

    #[test]
    fn failed_creation_is_not_cached() {
        let mut cache = ShaderStageCache::<u64>::default();
        let attempts = Cell::new(0);
        let failed = cache.acquire(
            &spv(5),
            |_| {
                attempts.set(attempts.get() + 1);
                Err("driver refused")
            },
            |_| {},
        );
        assert_eq!(
            failed.unwrap_err(),
            AcquireStageError::Create("driver refused")
        );
        assert_eq!(cache.stats().entries, 0);
        assert_eq!(cache.stats().create_failures, 1);
        let lease = cache
            .acquire(
                &spv(5),
                |_| {
                    attempts.set(attempts.get() + 1);
                    Ok::<u64, &str>(42)
                },
                |_| {},
            )
            .unwrap();
        assert_eq!(attempts.get(), 2, "retry reached create again");
        assert_eq!(lease.handle(), 42);
        cache.release(lease, |_| {});
    }

    #[test]
    fn drain_idle_keeps_referenced_drain_all_clears() {
        let seam = Seam::new();
        let mut cache = ShaderStageCache::default();
        let a = seam.acquire(&mut cache, &spv(1)).unwrap();
        let b = seam.acquire(&mut cache, &spv(2)).unwrap();
        seam.release(&mut cache, b);
        assert_eq!(cache.drain_idle(|h| seam.destroyed.borrow_mut().push(h)), 1);
        assert!(
            cache.is_cached(&spv(1)),
            "referenced entry survives drain_idle"
        );
        assert_eq!(cache.drain_all(|h| seam.destroyed.borrow_mut().push(h)), 1);
        assert_eq!(cache.stats().entries, 0);
        // Releasing after teardown drain is a no-op, not a
        // double destroy.
        let destroyed_before = seam.destroyed.borrow().len();
        seam.release(&mut cache, a);
        assert_eq!(seam.destroyed.borrow().len(), destroyed_before);
    }

    #[test]
    fn content_hash_distinguishes_content_and_length() {
        assert_eq!(spirv_content_hash(&spv(1)), spirv_content_hash(&spv(1)));
        assert_ne!(spirv_content_hash(&spv(1)), spirv_content_hash(&spv(2)));
        let mut longer = spv(1);
        longer.push(0);
        assert_ne!(spirv_content_hash(&spv(1)), spirv_content_hash(&longer));
    }
}
