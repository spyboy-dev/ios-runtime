//! Chunk-range sync accounting for copied buffer ranges.
//!
//! When a padded texture rectangle is copied through a buffer,
//! the bytes that must be synchronized between the CPU and GPU
//! copies are the copied rows, not the padding between them.
//! Recording one sync entry per row exhausts a fixed entry
//! budget on tall images even when the whole rectangle spans
//! only a couple of pages: one short padded row per entry hits
//! a 64-entry limit for a rectangle spanning two 4 KiB chunks
//! (oracle: `docs/reference/idroid.md` round 78, behavior only).
//!
//! This module accounts copied ranges in 4 KiB chunks instead:
//!
//! - A recorded byte range covers every chunk it touches.
//! - Consecutive (overlapping or adjacent) chunks merge into
//!   one run, separately for reads and for writes: a read run
//!   and a write run over the same chunks stay two runs,
//!   because the two directions synchronize differently.
//! - Row and image padding gaps smaller than one chunk fold
//!   when the copy is recorded: the rectangle is accounted as
//!   its full span, padding included, so a tall padded image
//!   needs no per-row walk. Over-synchronizing sub-chunk
//!   padding is safe; it is never under-synchronized. A gap of
//!   a chunk or more does not fold, and rows are then recorded
//!   individually (their chunk runs may still merge).
//! - At most [`MAX_SYNC_RUNS`] disjoint runs (reads and writes
//!   combined) are kept. More than that, or a use with no
//!   bounded range, latches a typed whole-copy fallback
//!   verdict: synchronize the whole copy instead of ranges.
//!   The latch is one-way; later records do not un-latch it,
//!   which bounds the recorder's storage at the run cap.
//!   Whole-copy is always correct, only slower.
//!
//! This is the accounting core only. `vulkan.rs` has no
//! range-sync surface yet, so nothing on the GPU path calls
//! this; wiring it into texture copies is parent work. No GPU
//! behavior is claimed here.

/// Bytes per sync chunk. Copied ranges are accounted at this
/// granularity, so a short row costs the chunks it touches,
/// not one sync entry per row.
pub const SYNC_CHUNK_BYTES: u64 = 4096;

/// Maximum disjoint runs (reads and writes combined) kept
/// before the recorder falls back to a whole-copy sync.
pub const MAX_SYNC_RUNS: usize = 64;

/// Direction of a recorded use. Reads and writes merge
/// separately and never into each other.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SyncAccess {
    Read,
    Write,
}

/// One merged run of consecutive chunks for one access
/// direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ChunkRun {
    pub access: SyncAccess,
    /// Index of the first chunk in the run.
    pub first_chunk: u64,
    /// Number of consecutive chunks in the run. Always >= 1.
    pub chunk_count: u64,
}

impl ChunkRun {
    /// First byte covered by the run.
    pub fn byte_start(&self) -> u64 {
        self.first_chunk.saturating_mul(SYNC_CHUNK_BYTES)
    }

    /// Bytes covered by the run, chunk granularity included.
    pub fn byte_len(&self) -> u64 {
        self.chunk_count.saturating_mul(SYNC_CHUNK_BYTES)
    }

    /// One past the last chunk in the run.
    pub fn end_chunk(&self) -> u64 {
        self.first_chunk.saturating_add(self.chunk_count)
    }
}

/// Why range accounting gave up and the whole copy must be
/// synchronized instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WholeCopyReason {
    /// A use with no bounded byte range was recorded (or a
    /// range whose span overflows `u64` and so cannot be
    /// bounded).
    Unbounded,
    /// Disjoint runs exceeded [`MAX_SYNC_RUNS`].
    TooManyRuns,
}

/// The recorder's verdict: sync these chunk runs, or sync the
/// whole copy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SyncVerdict {
    Ranges(Vec<ChunkRun>),
    WholeCopy(WholeCopyReason),
}

/// Accumulates copied ranges into merged chunk runs under the
/// [`MAX_SYNC_RUNS`] cap. See the module docs for the rules.
#[derive(Debug, Default)]
pub struct SyncRangeRecorder {
    /// Sorted, disjoint, non-adjacent `[start, end)` chunk
    /// ranges for reads.
    reads: Vec<(u64, u64)>,
    /// Same, for writes.
    writes: Vec<(u64, u64)>,
    /// Latched whole-copy fallback, once taken.
    fallback: Option<WholeCopyReason>,
}

impl SyncRangeRecorder {
    pub fn new() -> Self {
        Self::default()
    }

    /// Disjoint runs currently kept, reads and writes
    /// combined. Zero once the whole-copy fallback latched
    /// (the runs are dropped).
    pub fn run_count(&self) -> usize {
        self.reads.len() + self.writes.len()
    }

    /// The latched whole-copy reason, if the fallback was
    /// taken.
    pub fn fallback(&self) -> Option<WholeCopyReason> {
        self.fallback
    }

    fn latch(&mut self, reason: WholeCopyReason) {
        if self.fallback.is_none() {
            self.fallback = Some(reason);
        }
        self.reads.clear();
        self.writes.clear();
    }

    /// Record a use with no bounded range: the whole copy
    /// must be synchronized. Latches the fallback.
    pub fn record_unbounded(&mut self, _access: SyncAccess) {
        self.latch(WholeCopyReason::Unbounded);
    }

    /// Record one copied byte range `[offset, offset + len)`.
    /// A zero length records nothing. A range whose end
    /// overflows `u64` cannot be bounded and latches the
    /// unbounded fallback.
    pub fn record(&mut self, access: SyncAccess, offset: u64, len: u64) {
        if self.fallback.is_some() || len == 0 {
            return;
        }
        let Some(end) = offset.checked_add(len) else {
            self.latch(WholeCopyReason::Unbounded);
            return;
        };
        let first = offset / SYNC_CHUNK_BYTES;
        let last_exclusive = (end - 1) / SYNC_CHUNK_BYTES + 1;
        self.insert_chunks(access, first, last_exclusive);
    }

    /// Record a padded rectangle copy: `height` rows of
    /// `row_bytes` copied bytes at `row_pitch` stride starting
    /// at `offset`. Padding gaps below one chunk fold into a
    /// single span; larger gaps record row by row.
    pub fn record_rectangle(
        &mut self,
        access: SyncAccess,
        offset: u64,
        row_bytes: u64,
        row_pitch: u64,
        height: u64,
    ) {
        if self.fallback.is_some() || height == 0 || row_bytes == 0 {
            return;
        }
        if row_pitch <= row_bytes || row_pitch - row_bytes < SYNC_CHUNK_BYTES {
            // Tight, overlapping, or sub-chunk padding: the
            // union is one span, padding included. No per-row
            // walk however tall the image is.
            let span = (height as u128 - 1) * row_pitch as u128 + row_bytes as u128;
            self.record_span(access, offset as u128, span);
            return;
        }
        for row in 0..height {
            if self.fallback.is_some() {
                return;
            }
            let row_offset = offset as u128 + row as u128 * row_pitch as u128;
            self.record_span(access, row_offset, row_bytes as u128);
        }
    }

    /// Record a padded volume copy: `depth` images of the
    /// rectangle shape in [`Self::record_rectangle`], each
    /// image at `image_pitch` stride. When both the row gap
    /// and the image gap are below one chunk the whole volume
    /// folds into one span; otherwise images record one by
    /// one (each still folding its own sub-chunk row gaps).
    #[allow(clippy::too_many_arguments)]
    pub fn record_volume(
        &mut self,
        access: SyncAccess,
        offset: u64,
        row_bytes: u64,
        row_pitch: u64,
        height: u64,
        image_pitch: u64,
        depth: u64,
    ) {
        if self.fallback.is_some() || depth == 0 || height == 0 || row_bytes == 0 {
            return;
        }
        let image_span = (height as u128 - 1) * row_pitch as u128 + row_bytes as u128;
        let rows_fold = row_pitch <= row_bytes || row_pitch - row_bytes < SYNC_CHUNK_BYTES;
        let images_fold = (image_pitch as u128) <= image_span
            || (image_pitch as u128 - image_span) < SYNC_CHUNK_BYTES as u128;
        if rows_fold && images_fold {
            let span = (depth as u128 - 1) * image_pitch as u128 + image_span;
            self.record_span(access, offset as u128, span);
            return;
        }
        for image in 0..depth {
            if self.fallback.is_some() {
                return;
            }
            let image_offset = offset as u128 + image as u128 * image_pitch as u128;
            if image_offset > u64::MAX as u128 {
                self.latch(WholeCopyReason::Unbounded);
                return;
            }
            self.record_rectangle(access, image_offset as u64, row_bytes, row_pitch, height);
        }
    }

    /// Record a span computed in `u128`; anything that does
    /// not fit a bounded `u64` range latches unbounded.
    fn record_span(&mut self, access: SyncAccess, offset: u128, len: u128) {
        if len == 0 {
            return;
        }
        if offset > u64::MAX as u128 || len > u64::MAX as u128 {
            self.latch(WholeCopyReason::Unbounded);
            return;
        }
        self.record(access, offset as u64, len as u64);
    }

    /// Insert chunk range `[first, end)` into one access
    /// direction's runs, merging overlapping and adjacent
    /// (consecutive) chunks. Latches the fallback when the
    /// combined run count passes the cap.
    fn insert_chunks(&mut self, access: SyncAccess, first: u64, end: u64) {
        debug_assert!(first < end);
        let runs = match access {
            SyncAccess::Read => &mut self.reads,
            SyncAccess::Write => &mut self.writes,
        };
        // First run that could touch [first, end): its end is
        // at or after `first` (adjacent counts as touching).
        let start_idx = runs.partition_point(|&(_, run_end)| run_end < first);
        let mut merged_first = first;
        let mut merged_end = end;
        let mut stop_idx = start_idx;
        while stop_idx < runs.len() && runs[stop_idx].0 <= merged_end {
            merged_first = merged_first.min(runs[stop_idx].0);
            merged_end = merged_end.max(runs[stop_idx].1);
            stop_idx += 1;
        }
        runs.splice(start_idx..stop_idx, [(merged_first, merged_end)]);
        if self.reads.len() + self.writes.len() > MAX_SYNC_RUNS {
            self.latch(WholeCopyReason::TooManyRuns);
        }
    }

    /// The sync verdict: merged runs (reads first, then
    /// writes, each sorted by chunk), or the latched
    /// whole-copy fallback.
    pub fn verdict(&self) -> SyncVerdict {
        if let Some(reason) = self.fallback {
            return SyncVerdict::WholeCopy(reason);
        }
        let mut runs = Vec::with_capacity(self.run_count());
        for (access, list) in [
            (SyncAccess::Read, &self.reads),
            (SyncAccess::Write, &self.writes),
        ] {
            runs.extend(list.iter().map(|&(first, end)| ChunkRun {
                access,
                first_chunk: first,
                chunk_count: end - first,
            }));
        }
        SyncVerdict::Ranges(runs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ranges(recorder: &SyncRangeRecorder) -> Vec<ChunkRun> {
        match recorder.verdict() {
            SyncVerdict::Ranges(runs) => runs,
            other => panic!("expected Ranges, got {other:?}"),
        }
    }

    /// The oracle probe: a padded rectangle spanning two
    /// chunks with one short row per range. 128 rows of 32
    /// copied bytes at 64-byte pitch span exactly two chunks;
    /// per-row entries would need 128 slots and exhaust the
    /// 64-entry budget, chunk accounting needs one run.
    #[test]
    fn two_chunk_padded_rectangle_stays_within_budget() {
        let mut recorder = SyncRangeRecorder::new();
        recorder.record_rectangle(SyncAccess::Write, 0, 32, 64, 128);
        let runs = ranges(&recorder);
        assert_eq!(
            runs,
            [ChunkRun {
                access: SyncAccess::Write,
                first_chunk: 0,
                chunk_count: 2,
            }]
        );
        assert!(runs.len() <= MAX_SYNC_RUNS);
        assert_eq!(runs[0].byte_start(), 0);
        assert_eq!(runs[0].byte_len(), 2 * SYNC_CHUNK_BYTES);
    }

    #[test]
    fn reads_and_writes_merge_separately() {
        let mut recorder = SyncRangeRecorder::new();
        // Adjacent read chunks merge into one read run.
        recorder.record(SyncAccess::Read, 0, SYNC_CHUNK_BYTES);
        recorder.record(SyncAccess::Read, SYNC_CHUNK_BYTES, SYNC_CHUNK_BYTES);
        // A write over the same chunks stays its own run.
        recorder.record(SyncAccess::Write, 0, 2 * SYNC_CHUNK_BYTES);
        // A write adjacent to the write run merges with it,
        // not with the read run.
        recorder.record(SyncAccess::Write, 2 * SYNC_CHUNK_BYTES, 16);
        assert_eq!(
            ranges(&recorder),
            [
                ChunkRun {
                    access: SyncAccess::Read,
                    first_chunk: 0,
                    chunk_count: 2,
                },
                ChunkRun {
                    access: SyncAccess::Write,
                    first_chunk: 0,
                    chunk_count: 3,
                },
            ]
        );
    }

    #[test]
    fn row_gap_below_a_chunk_folds_without_per_row_entries() {
        // Gap of chunk - 1 between full-chunk rows: folds.
        let mut recorder = SyncRangeRecorder::new();
        recorder.record_rectangle(
            SyncAccess::Read,
            0,
            SYNC_CHUNK_BYTES,
            2 * SYNC_CHUNK_BYTES - 1,
            3,
        );
        let runs = ranges(&recorder);
        assert_eq!(runs.len(), 1);
        // Span is 2 * 8191 + 4096 = 20478 bytes: chunks 0..5.
        assert_eq!(runs[0].chunk_count, 5);

        // A tall image with short rows and sub-chunk padding
        // is still one run, however many rows it has.
        let mut tall = SyncRangeRecorder::new();
        tall.record_rectangle(SyncAccess::Write, 0, 16, 16 + SYNC_CHUNK_BYTES - 1, 512);
        let runs = ranges(&tall);
        assert_eq!(runs.len(), 1);
        assert!(runs[0].chunk_count > 512);
    }

    #[test]
    fn row_gap_of_a_chunk_does_not_fold() {
        // Gap of exactly one chunk between full-chunk rows:
        // rows land on chunks 0, 2, 4 and stay disjoint.
        let mut recorder = SyncRangeRecorder::new();
        recorder.record_rectangle(
            SyncAccess::Read,
            0,
            SYNC_CHUNK_BYTES,
            2 * SYNC_CHUNK_BYTES,
            3,
        );
        assert_eq!(
            ranges(&recorder),
            [
                ChunkRun {
                    access: SyncAccess::Read,
                    first_chunk: 0,
                    chunk_count: 1,
                },
                ChunkRun {
                    access: SyncAccess::Read,
                    first_chunk: 2,
                    chunk_count: 1,
                },
                ChunkRun {
                    access: SyncAccess::Read,
                    first_chunk: 4,
                    chunk_count: 1,
                },
            ]
        );
    }

    #[test]
    fn image_gap_below_a_chunk_folds_and_at_a_chunk_does_not() {
        // One chunk per image, sub-chunk image gap: one run.
        let mut folded = SyncRangeRecorder::new();
        folded.record_volume(
            SyncAccess::Write,
            0,
            SYNC_CHUNK_BYTES,
            SYNC_CHUNK_BYTES,
            1,
            2 * SYNC_CHUNK_BYTES - 1,
            4,
        );
        assert_eq!(ranges(&folded).len(), 1);

        // Image gap of exactly one chunk: images stay disjoint.
        let mut disjoint = SyncRangeRecorder::new();
        disjoint.record_volume(
            SyncAccess::Write,
            0,
            SYNC_CHUNK_BYTES,
            SYNC_CHUNK_BYTES,
            1,
            2 * SYNC_CHUNK_BYTES,
            4,
        );
        let runs = ranges(&disjoint);
        assert_eq!(runs.len(), 4);
        assert_eq!(runs[3].first_chunk, 6);
    }

    #[test]
    fn overlapping_and_contained_uses_merge() {
        let mut recorder = SyncRangeRecorder::new();
        // Out of order, overlapping, contained, and bridging.
        recorder.record(SyncAccess::Write, 4 * SYNC_CHUNK_BYTES, SYNC_CHUNK_BYTES);
        recorder.record(SyncAccess::Write, 0, SYNC_CHUNK_BYTES);
        recorder.record(SyncAccess::Write, 100, 200);
        recorder.record(SyncAccess::Write, SYNC_CHUNK_BYTES, 3 * SYNC_CHUNK_BYTES);
        assert_eq!(
            ranges(&recorder),
            [ChunkRun {
                access: SyncAccess::Write,
                first_chunk: 0,
                chunk_count: 5,
            }]
        );
    }

    #[test]
    fn more_than_64_disjoint_runs_fall_back_to_whole_copy() {
        // Exactly at the cap: still ranges.
        let mut at_cap = SyncRangeRecorder::new();
        for i in 0..MAX_SYNC_RUNS as u64 {
            at_cap.record(SyncAccess::Read, i * 2 * SYNC_CHUNK_BYTES, 16);
        }
        assert_eq!(ranges(&at_cap).len(), MAX_SYNC_RUNS);

        // One past the cap: typed whole-copy fallback, latched
        // even if a later record would bridge every gap.
        let mut over = SyncRangeRecorder::new();
        for i in 0..=MAX_SYNC_RUNS as u64 {
            over.record(SyncAccess::Read, i * 2 * SYNC_CHUNK_BYTES, 16);
        }
        assert_eq!(
            over.verdict(),
            SyncVerdict::WholeCopy(WholeCopyReason::TooManyRuns)
        );
        over.record(SyncAccess::Read, 0, 200 * SYNC_CHUNK_BYTES);
        assert_eq!(
            over.verdict(),
            SyncVerdict::WholeCopy(WholeCopyReason::TooManyRuns)
        );
        assert_eq!(over.run_count(), 0);

        // The cap counts reads and writes combined.
        let mut combined = SyncRangeRecorder::new();
        for i in 0..32u64 {
            combined.record(SyncAccess::Read, i * 2 * SYNC_CHUNK_BYTES, 16);
            combined.record(SyncAccess::Write, i * 2 * SYNC_CHUNK_BYTES, 16);
        }
        assert_eq!(ranges(&combined).len(), MAX_SYNC_RUNS);
        combined.record(SyncAccess::Write, 1000 * SYNC_CHUNK_BYTES, 16);
        assert_eq!(
            combined.verdict(),
            SyncVerdict::WholeCopy(WholeCopyReason::TooManyRuns)
        );
    }

    #[test]
    fn unbounded_use_falls_back_to_whole_copy() {
        let mut recorder = SyncRangeRecorder::new();
        recorder.record(SyncAccess::Read, 0, SYNC_CHUNK_BYTES);
        recorder.record_unbounded(SyncAccess::Write);
        assert_eq!(
            recorder.verdict(),
            SyncVerdict::WholeCopy(WholeCopyReason::Unbounded)
        );
        // Latched: later bounded records change nothing.
        recorder.record(SyncAccess::Read, 0, SYNC_CHUNK_BYTES);
        assert_eq!(
            recorder.verdict(),
            SyncVerdict::WholeCopy(WholeCopyReason::Unbounded)
        );

        // A range that overflows u64 cannot be bounded.
        let mut overflow = SyncRangeRecorder::new();
        overflow.record(SyncAccess::Read, u64::MAX - 8, 64);
        assert_eq!(
            overflow.verdict(),
            SyncVerdict::WholeCopy(WholeCopyReason::Unbounded)
        );
    }

    #[test]
    fn empty_records_are_no_ops() {
        let mut recorder = SyncRangeRecorder::new();
        recorder.record(SyncAccess::Read, 0, 0);
        recorder.record_rectangle(SyncAccess::Write, 0, 32, 64, 0);
        recorder.record_rectangle(SyncAccess::Write, 0, 0, 64, 128);
        recorder.record_volume(SyncAccess::Write, 0, 32, 64, 8, 512, 0);
        assert_eq!(recorder.verdict(), SyncVerdict::Ranges(Vec::new()));
        assert_eq!(recorder.fallback(), None);
    }
}
