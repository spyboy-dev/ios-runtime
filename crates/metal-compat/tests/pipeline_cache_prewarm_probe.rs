//! Probe gate for pipeline-cache prewarm at device start
//! (`verify/pipeline-cache-prewarm`): stored generations are
//! validated and warmed with X-of-Y progress, bad entries
//! are dropped for self-heal recompile, an empty cache (or a
//! driver switch) is first-run live-count mode, and no
//! validation failure ever errors out. Semantics follow the
//! i2D64 PR #68 oracle notes (`docs/reference/i2d64.md`,
//! round 64); the on-disk format is unchanged.

use metal_compat::pipeline_cache::{
    keyed_cache_path, prewarm_generations, prewarm_generations_with_progress, DriverFingerprint,
    EntryValidity, PersistentPipelineCache, PrewarmAction, PrewarmPhase, PrewarmProgress,
    PrewarmStatus,
};
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn fresh_dir(tag: &str) -> PathBuf {
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let dir = std::env::temp_dir().join(format!("prewarm-probe-{}-{tag}-{n}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn blob(len: usize, fill: u8) -> Vec<u8> {
    (0..len)
        .map(|i| fill.wrapping_add((i % 251) as u8))
        .collect()
}

fn generation(n: u8) -> DriverFingerprint {
    DriverFingerprint::new([n; 16], 0x5143, 0x4301, 0x1000 + u32::from(n))
}

/// Write one generation file directly (legacy open on the
/// keyed path) so open-time prune/prewarm does not run
/// before the fixture is complete.
fn write_generation(base: &PathBuf, fp: &DriverFingerprint, fill: u8) {
    let (mut cache, _) = PersistentPipelineCache::open(keyed_cache_path(base, fp));
    cache.persist(&blob(120, fill)).unwrap();
}

fn sibling(path: &PathBuf, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

#[test]
fn valid_entries_are_warmed_with_x_of_y_progress() {
    let dir = fresh_dir("valid");
    let base = dir.join("pipeline-cache.bin");
    let (a, b) = (generation(1), generation(2));
    write_generation(&base, &a, 1);
    write_generation(&base, &b, 2);

    let status = PrewarmStatus::new();
    let mut seen: Vec<PrewarmProgress> = Vec::new();
    let report =
        prewarm_generations_with_progress(&base, Some(&b.key()), Some(&status), &mut |progress| {
            seen.push(*progress)
        });

    assert_eq!(report.total, 2);
    assert_eq!(report.warmed, 2);
    assert_eq!(report.self_heal, 0);
    assert_eq!(report.dropped_files, 0);
    assert_eq!(report.failures, 0);
    assert!(!report.first_run);
    assert!(report
        .entries
        .iter()
        .all(|e| e.action == PrewarmAction::Warmed && e.validity == EntryValidity::Ok));
    // Valid files stay exactly where they were.
    assert!(keyed_cache_path(&base, &a).exists());
    assert!(keyed_cache_path(&base, &b).exists());

    // Progress advances 0 of 2, 1 of 2, 2 of 2 while warming,
    // then goes idle with empty overlay text.
    let warming: Vec<String> = seen
        .iter()
        .filter(|p| p.phase == PrewarmPhase::Warming)
        .map(|p| p.status_text())
        .collect();
    assert_eq!(
        warming,
        vec![
            "Precompiling shaders 0 of 2",
            "Precompiling shaders 1 of 2",
            "Precompiling shaders 2 of 2",
        ]
    );
    let last = seen.last().unwrap();
    assert_eq!(last.phase, PrewarmPhase::Idle);
    assert_eq!(last.status_text(), "");
    assert_eq!(status.snapshot(), *last);
    assert_eq!(status.status_text(), "");
    // Live compiles are not counted on a warmed launch.
    assert_eq!(status.note_live_compile(), 0);

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bad_entries_are_dropped_and_counted_as_self_heal() {
    let dir = fresh_dir("bad");
    let base = dir.join("pipeline-cache.bin");
    let good = generation(1);
    let bad_magic = generation(2);
    let truncated = generation(3);
    let checksum = generation(4);
    write_generation(&base, &good, 5);
    fs::write(keyed_cache_path(&base, &bad_magic), b"not a pipeline cache").unwrap();
    write_generation(&base, &truncated, 6);
    let trunc_path = keyed_cache_path(&base, &truncated);
    let bytes = fs::read(&trunc_path).unwrap();
    fs::write(&trunc_path, &bytes[..bytes.len() / 2]).unwrap();
    write_generation(&base, &checksum, 7);
    let sum_path = keyed_cache_path(&base, &checksum);
    let mut bytes = fs::read(&sum_path).unwrap();
    let last = bytes.len() - 1;
    bytes[last] ^= 0xff;
    fs::write(&sum_path, &bytes).unwrap();
    // A stale .tmp beside the good entry is dropped too,
    // without turning the entry into a self-heal.
    let tmp = sibling(&keyed_cache_path(&base, &good), ".tmp");
    fs::write(&tmp, b"partial").unwrap();

    let mut texts: Vec<String> = Vec::new();
    let report =
        prewarm_generations_with_progress(&base, Some(&good.key()), None, &mut |progress| {
            texts.push(progress.status_text())
        });

    assert_eq!(report.total, 4);
    assert_eq!(report.warmed, 1);
    assert_eq!(report.self_heal, 3);
    assert_eq!(report.dropped_files, 4, "3 bad mains + 1 stale tmp");
    assert_eq!(report.failures, 0);
    assert!(!report.first_run, "current generation warmed");
    let by_key = |fp: &DriverFingerprint| {
        report
            .entries
            .iter()
            .find(|e| e.key == fp.key())
            .unwrap_or_else(|| panic!("entry {} missing from {report:?}", fp.key()))
    };
    assert_eq!(by_key(&good).action, PrewarmAction::Warmed);
    assert_eq!(by_key(&bad_magic).validity, EntryValidity::BadMagic);
    assert_eq!(by_key(&bad_magic).action, PrewarmAction::SelfHeal);
    assert_eq!(by_key(&truncated).validity, EntryValidity::Truncated);
    assert_eq!(by_key(&checksum).validity, EntryValidity::ChecksumFail);
    // Bad files are gone (next compile recreates them), the
    // good blob and its format are untouched.
    assert!(!keyed_cache_path(&base, &bad_magic).exists());
    assert!(!trunc_path.exists());
    assert!(!sum_path.exists());
    assert!(!tmp.exists());
    assert!(keyed_cache_path(&base, &good).exists());
    assert_eq!(
        PersistentPipelineCache::load_from(&keyed_cache_path(&base, &good)),
        blob(120, 5)
    );
    assert_eq!(texts.first().unwrap(), "Precompiling shaders 0 of 4");
    assert_eq!(texts.last().unwrap(), "");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn bad_main_beside_good_bak_warms_and_drops_only_main() {
    let dir = fresh_dir("bak");
    let base = dir.join("pipeline-cache.bin");
    let fp = generation(1);
    let path = keyed_cache_path(&base, &fp);
    let (mut cache, _) = PersistentPipelineCache::open(&path);
    cache.persist(&blob(120, 1)).unwrap();
    cache.persist(&blob(160, 2)).unwrap(); // rotates 120-byte blob to .bak
    drop(cache);
    fs::write(&path, b"garbage garbage garbage").unwrap();

    // open_keyed runs prune + prewarm before loading: the
    // bad main is dropped, the .bak blob is what loads.
    let (cache, initial) = PersistentPipelineCache::open_keyed(&base, &fp);
    assert_eq!(initial, blob(120, 1));
    let report = cache.prewarm_report();
    assert_eq!(report.total, 1);
    assert_eq!(report.warmed, 1);
    assert_eq!(report.self_heal, 0);
    assert_eq!(report.dropped_files, 1);
    assert!(!report.first_run);
    assert!(!path.exists(), "bad main dropped");
    assert!(sibling(&path, ".bak").exists(), "good bak kept");
    assert_eq!(cache.prewarm_status_text(), "");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn empty_cache_is_first_run_live_count_mode() {
    let dir = fresh_dir("empty");
    let base = dir.join("pipeline-cache.bin");

    let status = PrewarmStatus::new();
    let report = prewarm_generations_with_progress(
        &base,
        Some(&generation(1).key()),
        Some(&status),
        &mut |_| {},
    );
    assert_eq!(report.total, 0);
    assert_eq!(report.warmed, 0);
    assert!(report.first_run);
    assert_eq!(status.snapshot().phase, PrewarmPhase::FirstRun);
    assert_eq!(status.status_text(), "Compiling shaders: 0");
    assert_eq!(status.note_live_compile(), 1);
    assert_eq!(status.note_live_compiles(2), 3);
    assert_eq!(status.status_text(), "Compiling shaders: 3");
    status.finish();
    assert_eq!(status.snapshot().phase, PrewarmPhase::Idle);
    assert_eq!(status.status_text(), "");

    // The keyed open on an empty cache lands in the same
    // mode, and noting compiles through the cache counts.
    let (cache, initial) = PersistentPipelineCache::open_keyed(&base, &generation(1));
    assert!(initial.is_empty());
    assert!(cache.prewarm_report().first_run);
    assert_eq!(cache.prewarm_status_text(), "Compiling shaders: 0");
    assert_eq!(cache.note_live_compile(), 1);
    assert_eq!(cache.prewarm_status_text(), "Compiling shaders: 1");
    // The cloned handle observes the same status.
    let handle = cache.prewarm_status();
    assert_eq!(handle.status_text(), "Compiling shaders: 1");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn driver_switch_warms_previous_but_stays_first_run() {
    let dir = fresh_dir("switch");
    let base = dir.join("pipeline-cache.bin");
    let previous = generation(1);
    let current = generation(2);
    write_generation(&base, &previous, 1);

    // Current generation has nothing stored: previous warms,
    // but this driver's compiles are still live.
    let (cache, initial) = PersistentPipelineCache::open_keyed(&base, &current);
    assert!(initial.is_empty(), "previous blob never offered");
    let report = cache.prewarm_report();
    assert_eq!(report.total, 1);
    assert_eq!(report.warmed, 1);
    assert!(report.first_run);
    assert_eq!(cache.prewarm_progress().phase, PrewarmPhase::FirstRun);
    assert_eq!(cache.prewarm_status_text(), "Compiling shaders: 0");
    assert!(keyed_cache_path(&base, &previous).exists());

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn corrupt_current_entry_self_heals_through_open_keyed() {
    let dir = fresh_dir("heal");
    let base = dir.join("pipeline-cache.bin");
    let fp = generation(1);
    fs::write(keyed_cache_path(&base, &fp), b"junkjunkjunkjunkjunk").unwrap();

    let (mut cache, initial) = PersistentPipelineCache::open_keyed(&base, &fp);
    assert!(initial.is_empty());
    assert_eq!(cache.prewarm_report().self_heal, 1);
    assert!(cache.prewarm_report().first_run);
    assert!(!keyed_cache_path(&base, &fp).exists(), "bad entry dropped");
    // The real compile that follows recreates the entry, and
    // the next open warms it with no overlay.
    cache.persist(&blob(120, 9)).unwrap();
    let (reopened, loaded) = PersistentPipelineCache::open_keyed(&base, &fp);
    assert_eq!(loaded, blob(120, 9));
    assert_eq!(reopened.prewarm_report().warmed, 1);
    assert!(!reopened.prewarm_report().first_run);
    assert_eq!(reopened.prewarm_status_text(), "");

    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn validation_failure_never_errors_out() {
    // Missing directory, a base path under a regular file,
    // and a directory where a cache file belongs: all are
    // best-effort empty/self-heal results, never an error.
    let dir = fresh_dir("best-effort");
    let missing = dir.join("no/such/dir/pipeline-cache.bin");
    let report = prewarm_generations(&missing, Some(&generation(1).key()));
    assert_eq!(report.total, 0);
    assert!(report.first_run);

    let blocker = dir.join("blocker");
    fs::write(&blocker, b"x").unwrap();
    let under_file = blocker.join("pipeline-cache.bin");
    let report = prewarm_generations(&under_file, None);
    assert_eq!(report.total, 0);
    assert!(report.first_run);
    let (cache, initial) = PersistentPipelineCache::open_keyed(&under_file, &generation(1));
    assert!(initial.is_empty());
    assert!(cache.prewarm_report().first_run);

    // A directory squatting on a generation file name cannot
    // be classified or removed as a file; it is counted as a
    // self-heal with a failure, and the open still succeeds.
    let base = dir.join("pipeline-cache.bin");
    let fp = generation(2);
    fs::create_dir_all(keyed_cache_path(&base, &fp)).unwrap();
    let report = prewarm_generations(&base, Some(&fp.key()));
    assert_eq!(report.total, 1);
    assert_eq!(report.self_heal, 1);
    assert_eq!(report.failures, 1);
    assert!(report.first_run);
    let (_, initial) = PersistentPipelineCache::open_keyed(&base, &fp);
    assert!(initial.is_empty());

    let _ = fs::remove_dir_all(&dir);
}
