//! `host_processor_info` (host MIG request 204).
//!
//! Semantics follow the Mach interface as described for the
//! iDroid oracle (GPL-3.0, semantics only; this is our own
//! implementation): `_host_processor_info(host, flavor,
//! &processor_count, &info_array, &info_count)` returns an
//! out-of-line array of `natural_t` words, a separate processor
//! count, and a word count (`cpus * words-per-processor`).
//!
//! Flavors:
//! - `PROCESSOR_BASIC_INFO` (1): 5 words per processor
//!   (`cpu_type`, `cpu_subtype`, `running`, `slot_num`,
//!   `is_master`), using the same arm64 values as `host_info`
//!   in `exceptions.rs`.
//! - `PROCESSOR_CPU_LOAD_INFO` (2): 4 cumulative tick counters
//!   per processor in user, system, idle, nice order.
//!   Source is `/proc/stat` where readable (system bucket also
//!   takes irq + softirq, idle also takes iowait); where that
//!   is denied, cpuidle residency
//!   (`/sys/devices/system/cpu/cpuN/cpuidle/state*/time`,
//!   microseconds) against `CLOCK_MONOTONIC`, with busy time in
//!   the user bucket and ticks = microseconds / 10000 (100 Hz).
//!   Counters are cumulative and clamped monotonic per
//!   processor, so a source that goes backwards (CPU hotplug,
//!   counter reset, source switch) never makes them decrease.
//!
//! Unknown flavors fail with `KERN_INVALID_ARGUMENT`. Short
//! output buffers and malformed source data fail typed and
//! write nothing.
//!
//! Dispatch limit: the guest C-function stub table
//! (`kind::C_FN`, 1024 slots) is full at this base (1020 nib,
//! 1021 media, 1022 metal, 1023 swift_once), so this slice
//! wires the core into `DarwinLayer` and exposes the MIG-204
//! dispatch entry here, but does not claim a C_FN slot for
//! `_host_processor_info`. Guest reachability needs a slot
//! freed or the table widened by the parent.

/// Host MIG request id for `host_processor_info`.
pub const HOST_PROCESSOR_INFO_MIG_REQUEST: u32 = 204;
/// `PROCESSOR_BASIC_INFO`.
pub const PROCESSOR_BASIC_INFO: i32 = 1;
/// `PROCESSOR_CPU_LOAD_INFO`.
pub const PROCESSOR_CPU_LOAD_INFO: i32 = 2;
/// Words per processor for `PROCESSOR_BASIC_INFO`.
pub const PROCESSOR_BASIC_INFO_COUNT: usize = 5;
/// Words per processor for `PROCESSOR_CPU_LOAD_INFO`.
pub const PROCESSOR_CPU_LOAD_INFO_COUNT: usize = 4;
/// `KERN_SUCCESS`.
pub const KERN_SUCCESS: i32 = 0;
/// `KERN_INVALID_ARGUMENT`.
pub const KERN_INVALID_ARGUMENT: i32 = 4;
/// `KERN_FAILURE`, for malformed host source data.
pub const KERN_FAILURE: i32 = 5;

/// `CPU_TYPE_ARM64`, matching `exceptions::HostInfo`.
pub const CPU_TYPE_ARM64: u32 = 0x0100_000c;
/// `CPU_SUBTYPE_ARM64E`, matching `exceptions::HostInfo`.
pub const CPU_SUBTYPE_ARM64E: u32 = 2;

/// Microseconds per tick at the 100 Hz rate the load counters
/// are reported in.
const US_PER_TICK: u64 = 10_000;

/// Typed failures. Every variant writes nothing to caller
/// output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessorInfoError {
    /// Flavor other than 1 or 2.
    InvalidFlavor(i32),
    /// MIG request id other than 204.
    InvalidMigRequest(u32),
    /// Caller output buffer shorter than `cpus * words`.
    ShortBuffer { needed: usize, provided: usize },
    /// `processor_info` slot outside the processor count.
    InvalidSlot { slot: u32, processor_count: u32 },
    /// A `cpuN` line in the stat source was short or
    /// non-numeric.
    MalformedStat { cpu: usize },
}

impl ProcessorInfoError {
    /// The `kern_return_t` this failure reports as.
    pub fn kern_return(&self) -> i32 {
        match self {
            ProcessorInfoError::MalformedStat { .. } => KERN_FAILURE,
            _ => KERN_INVALID_ARGUMENT,
        }
    }
}

impl std::fmt::Display for ProcessorInfoError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidFlavor(flavor) => {
                write!(f, "host_processor_info: unknown flavor {flavor}")
            }
            Self::InvalidMigRequest(id) => {
                write!(f, "host MIG request {id} is not host_processor_info")
            }
            Self::ShortBuffer { needed, provided } => write!(
                f,
                "host_processor_info: output holds {provided} words, needs {needed}"
            ),
            Self::InvalidSlot {
                slot,
                processor_count,
            } => write!(
                f,
                "processor_info: slot {slot} outside {processor_count} processors"
            ),
            Self::MalformedStat { cpu } => {
                write!(f, "host_processor_info: malformed stat line for cpu{cpu}")
            }
        }
    }
}

impl std::error::Error for ProcessorInfoError {}

/// The out-of-line result: the word array plus the separate
/// processor count and word count the MIG reply carries.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostProcessorInfo {
    pub processor_count: u32,
    /// `natural_t` words, `processor_count * words-per-flavor`.
    pub info: Vec<u32>,
    /// Word count of `info` (the MIG `info_count`).
    pub info_count: u32,
}

/// Injectable host sources, so tests are deterministic. The
/// default reads the real host.
pub struct ProcessorInfoSources {
    /// Processor count (sanitized to at least 1 by the core).
    pub processor_count: Box<dyn Fn() -> usize + Send>,
    /// Whole `/proc/stat` contents, or `None` where denied /
    /// unreadable (the cpuidle fallback then applies).
    pub stat: Box<dyn Fn() -> Option<String> + Send>,
    /// Summed cpuidle residency in microseconds for one CPU,
    /// or `None` where cpuidle is absent for it.
    pub cpuidle_idle_us: Box<dyn Fn(usize) -> Option<u64> + Send>,
    /// `CLOCK_MONOTONIC` in microseconds.
    pub monotonic_us: Box<dyn Fn() -> u64 + Send>,
}

impl Default for ProcessorInfoSources {
    fn default() -> Self {
        Self {
            processor_count: Box::new(host_processor_count),
            stat: Box::new(|| std::fs::read_to_string("/proc/stat").ok()),
            cpuidle_idle_us: Box::new(host_cpuidle_idle_us),
            monotonic_us: Box::new(host_monotonic_us),
        }
    }
}

/// Host processor count: `sysconf(_SC_NPROCESSORS_CONF)` where
/// available, else `available_parallelism`, at least 1.
pub fn host_processor_count() -> usize {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        // SAFETY: sysconf with a valid name has no preconditions.
        let raw = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_CONF) };
        if raw > 0 {
            return raw as usize;
        }
    }
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1)
        .max(1)
}

fn host_monotonic_us() -> u64 {
    let mut ts = libc::timespec {
        tv_sec: 0,
        tv_nsec: 0,
    };
    // SAFETY: ts is a valid out-pointer for clock_gettime.
    let rc = unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut ts) };
    if rc != 0 || ts.tv_sec < 0 {
        return 0;
    }
    (ts.tv_sec as u64)
        .saturating_mul(1_000_000)
        .saturating_add((ts.tv_nsec.max(0) as u64) / 1_000)
}

fn host_cpuidle_idle_us(cpu: usize) -> Option<u64> {
    let dir = format!("/sys/devices/system/cpu/cpu{cpu}/cpuidle");
    let entries = std::fs::read_dir(dir).ok()?;
    let mut total: u64 = 0;
    let mut seen = false;
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if !name.starts_with("state") {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(entry.path().join("time")) {
            if let Ok(us) = text.trim().parse::<u64>() {
                total = total.saturating_add(us);
                seen = true;
            }
        }
    }
    seen.then_some(total)
}

/// Parse `/proc/stat` per-CPU lines into cumulative
/// `[user, system, idle, nice]` tick counters, indexed by CPU
/// number. The aggregate `cpu ` line is ignored. Field order
/// in the file is user, nice, system, idle, iowait, irq,
/// softirq, ...; system folds in irq + softirq and idle folds
/// in iowait. A short or non-numeric `cpuN` line is a typed
/// failure, not a fabricated zero.
pub fn parse_proc_stat(text: &str) -> Result<Vec<[u64; 4]>, ProcessorInfoError> {
    let mut cpus: Vec<[u64; 4]> = Vec::new();
    for line in text.lines() {
        let mut fields = line.split_whitespace();
        let Some(label) = fields.next() else { continue };
        let Some(index) = label
            .strip_prefix("cpu")
            .and_then(|rest| rest.parse::<usize>().ok())
        else {
            continue;
        };
        let values: Vec<&str> = fields.collect();
        if values.len() < 4 {
            return Err(ProcessorInfoError::MalformedStat { cpu: index });
        }
        let mut parsed = [0u64; 7];
        for (slot, raw) in parsed.iter_mut().zip(values.iter()) {
            *slot = raw
                .parse::<u64>()
                .map_err(|_| ProcessorInfoError::MalformedStat { cpu: index })?;
        }
        let [user, nice, system, idle, iowait, irq, softirq] = parsed;
        if cpus.len() <= index {
            cpus.resize(index + 1, [0; 4]);
        }
        cpus[index] = [
            user,
            system.saturating_add(irq).saturating_add(softirq),
            idle.saturating_add(iowait),
            nice,
        ];
    }
    Ok(cpus)
}

/// cpuidle fallback counters for one CPU: idle residency
/// against monotonic elapsed time, busy time in the user
/// bucket, system and nice zero, ticks at 100 Hz. Idle is
/// clamped to elapsed time so busy never goes negative.
pub fn cpuidle_load_ticks(idle_us: u64, monotonic_us: u64) -> [u64; 4] {
    let idle = idle_us.min(monotonic_us);
    let busy = monotonic_us - idle;
    [busy / US_PER_TICK, 0, idle / US_PER_TICK, 0]
}

fn words_per_processor(flavor: i32) -> Result<usize, ProcessorInfoError> {
    match flavor {
        PROCESSOR_BASIC_INFO => Ok(PROCESSOR_BASIC_INFO_COUNT),
        PROCESSOR_CPU_LOAD_INFO => Ok(PROCESSOR_CPU_LOAD_INFO_COUNT),
        other => Err(ProcessorInfoError::InvalidFlavor(other)),
    }
}

/// The stateful core. State is the last load counters per
/// processor, for the monotonic clamp.
pub struct HostProcessorInfoCore {
    sources: ProcessorInfoSources,
    last_load: Vec<[u64; 4]>,
}

impl Default for HostProcessorInfoCore {
    fn default() -> Self {
        Self::new(ProcessorInfoSources::default())
    }
}

impl HostProcessorInfoCore {
    pub fn new(sources: ProcessorInfoSources) -> Self {
        Self {
            sources,
            last_load: Vec::new(),
        }
    }

    fn processor_count(&self) -> usize {
        (self.sources.processor_count)().max(1)
    }

    /// `host_processor_info`: the out-of-line array plus
    /// separate processor and word counts.
    pub fn host_processor_info(
        &mut self,
        flavor: i32,
    ) -> Result<HostProcessorInfo, ProcessorInfoError> {
        let words = words_per_processor(flavor)?;
        let cpus = self.processor_count();
        let info = match flavor {
            PROCESSOR_BASIC_INFO => self.basic_info(cpus),
            _ => self.load_info(cpus)?,
        };
        debug_assert_eq!(info.len(), cpus * words);
        Ok(HostProcessorInfo {
            processor_count: cpus as u32,
            info_count: info.len() as u32,
            info,
        })
    }

    /// Caller-buffer form. A short buffer (or any other
    /// failure) writes nothing: neither `out` nor the counts
    /// are touched, and no sample is taken.
    pub fn host_processor_info_into(
        &mut self,
        flavor: i32,
        out: &mut [u32],
        processor_count: &mut u32,
        info_count: &mut u32,
    ) -> Result<(), ProcessorInfoError> {
        let words = words_per_processor(flavor)?;
        let needed = self.processor_count() * words;
        if out.len() < needed {
            return Err(ProcessorInfoError::ShortBuffer {
                needed,
                provided: out.len(),
            });
        }
        let result = self.host_processor_info(flavor)?;
        out[..result.info.len()].copy_from_slice(&result.info);
        *processor_count = result.processor_count;
        *info_count = result.info_count;
        Ok(())
    }

    /// `processor_info` for one slot: that processor's words
    /// from the same flavors. An out-of-range slot fails typed.
    pub fn processor_info(
        &mut self,
        slot: u32,
        flavor: i32,
    ) -> Result<Vec<u32>, ProcessorInfoError> {
        let words = words_per_processor(flavor)?;
        let result = self.host_processor_info(flavor)?;
        if slot >= result.processor_count {
            return Err(ProcessorInfoError::InvalidSlot {
                slot,
                processor_count: result.processor_count,
            });
        }
        let start = slot as usize * words;
        Ok(result.info[start..start + words].to_vec())
    }

    /// MIG dispatch entry: request 204 is
    /// `host_processor_info`; anything else is invalid here.
    pub fn dispatch_host_mig(
        &mut self,
        request_id: u32,
        flavor: i32,
    ) -> Result<HostProcessorInfo, ProcessorInfoError> {
        if request_id != HOST_PROCESSOR_INFO_MIG_REQUEST {
            return Err(ProcessorInfoError::InvalidMigRequest(request_id));
        }
        self.host_processor_info(flavor)
    }

    fn basic_info(&self, cpus: usize) -> Vec<u32> {
        let mut info = Vec::with_capacity(cpus * PROCESSOR_BASIC_INFO_COUNT);
        for slot in 0..cpus {
            info.extend_from_slice(&[
                CPU_TYPE_ARM64,
                CPU_SUBTYPE_ARM64E,
                1, // running
                slot as u32,
                u32::from(slot == 0), // is_master
            ]);
        }
        info
    }

    fn load_info(&mut self, cpus: usize) -> Result<Vec<u32>, ProcessorInfoError> {
        let sampled = self.sample_load(cpus)?;
        if self.last_load.len() < cpus {
            self.last_load.resize(cpus, [0; 4]);
        }
        let mut info = Vec::with_capacity(cpus * PROCESSOR_CPU_LOAD_INFO_COUNT);
        for (cpu, counters) in sampled.iter().enumerate() {
            for (bucket, value) in counters.iter().enumerate() {
                // Cumulative and monotonic: never report less
                // than a previous call reported.
                let clamped = (*value).max(self.last_load[cpu][bucket]);
                self.last_load[cpu][bucket] = clamped;
                info.push(clamped as u32);
            }
        }
        Ok(info)
    }

    fn sample_load(&self, cpus: usize) -> Result<Vec<[u64; 4]>, ProcessorInfoError> {
        if let Some(text) = (self.sources.stat)() {
            let parsed = parse_proc_stat(&text)?;
            if !parsed.is_empty() {
                // CPUs the stat source does not list (offline
                // or a short file) fall through to cpuidle
                // for those slots only.
                let mut sampled = Vec::with_capacity(cpus);
                for cpu in 0..cpus {
                    match parsed.get(cpu) {
                        Some(counters) => sampled.push(*counters),
                        None => sampled.push(self.cpuidle_sample(cpu)),
                    }
                }
                return Ok(sampled);
            }
        }
        Ok((0..cpus).map(|cpu| self.cpuidle_sample(cpu)).collect())
    }

    fn cpuidle_sample(&self, cpu: usize) -> [u64; 4] {
        let monotonic = (self.sources.monotonic_us)();
        // No cpuidle for this CPU: all elapsed time is busy.
        let idle = (self.sources.cpuidle_idle_us)(cpu).unwrap_or(0);
        cpuidle_load_ticks(idle, monotonic)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    fn make_core(
        cpus: usize,
        stat: Option<String>,
        idle_us: Vec<Option<u64>>,
        monotonic_us: u64,
    ) -> HostProcessorInfoCore {
        HostProcessorInfoCore::new(ProcessorInfoSources {
            processor_count: Box::new(move || cpus),
            stat: Box::new(move || stat.clone()),
            cpuidle_idle_us: Box::new(move |cpu| idle_us.get(cpu).copied().flatten()),
            monotonic_us: Box::new(move || monotonic_us),
        })
    }

    #[test]
    fn basic_info_word_count_and_field_order() {
        let mut core = make_core(3, None, vec![], 0);
        let result = core.host_processor_info(PROCESSOR_BASIC_INFO).unwrap();
        assert_eq!(result.processor_count, 3);
        assert_eq!(result.info_count, 15);
        assert_eq!(
            result.info,
            vec![
                0x0100_000c,
                2,
                1,
                0,
                1, // cpu0, master
                0x0100_000c,
                2,
                1,
                1,
                0, // cpu1
                0x0100_000c,
                2,
                1,
                2,
                0, // cpu2
            ]
        );
        // Consistent with host_info's fixed arm64 values.
        let host = crate::exceptions::HostInfo::test_values();
        assert_eq!(result.info[0], host.cpu_type);
        assert_eq!(result.info[1], host.cpu_subtype);
    }

    #[test]
    fn load_info_from_proc_stat_folds_irq_softirq_iowait() {
        // user nice system idle iowait irq softirq steal guest guest_nice
        let stat = "\
cpu  1000 20 500 8000 100 30 40 0 0 0
cpu0 600 12 300 4000 60 10 15 0 0 0
cpu1 400 8 200 4000 40 20 25 0 0 0
intr 12345
";
        let mut core = make_core(2, Some(stat.to_string()), vec![], 0);
        let result = core.host_processor_info(PROCESSOR_CPU_LOAD_INFO).unwrap();
        assert_eq!(result.processor_count, 2);
        assert_eq!(result.info_count, 8);
        // [user, system+irq+softirq, idle+iowait, nice] per cpu.
        assert_eq!(result.info, vec![600, 325, 4060, 12, 400, 245, 4040, 8]);
    }

    #[test]
    fn parse_proc_stat_ignores_aggregate_and_rejects_short_lines() {
        let parsed = parse_proc_stat("cpu 1 2 3 4\ncpu0 10 1 5 80 2 3 4\n").unwrap();
        assert_eq!(parsed, vec![[10, 12, 82, 1]]);
        let short = parse_proc_stat("cpu0 10 1 5\n").unwrap_err();
        assert_eq!(short, ProcessorInfoError::MalformedStat { cpu: 0 });
        assert_eq!(short.kern_return(), KERN_FAILURE);
        let junk = parse_proc_stat("cpu1 10 x 5 80\n").unwrap_err();
        assert_eq!(junk, ProcessorInfoError::MalformedStat { cpu: 1 });
    }

    #[test]
    fn cpuidle_fallback_math_when_stat_denied() {
        // 10 s elapsed; cpu0 idle 7.5 s, cpu1 idle 2 s.
        let mut core = make_core(2, None, vec![Some(7_500_000), Some(2_000_000)], 10_000_000);
        let result = core.host_processor_info(PROCESSOR_CPU_LOAD_INFO).unwrap();
        // Busy in user, idle in idle, 100 Hz ticks.
        assert_eq!(result.info, vec![250, 0, 750, 0, 800, 0, 200, 0]);
        // Idle past elapsed clamps; busy never negative.
        assert_eq!(cpuidle_load_ticks(99_000_000, 10_000_000), [0, 0, 1000, 0]);
        // No cpuidle at all: elapsed time is all busy.
        let mut bare = make_core(1, None, vec![None], 3_000_000);
        assert_eq!(
            bare.host_processor_info(PROCESSOR_CPU_LOAD_INFO)
                .unwrap()
                .info,
            vec![300, 0, 0, 0]
        );
    }

    #[test]
    fn unknown_flavor_is_kern_invalid_argument_and_writes_nothing() {
        let mut core = make_core(2, None, vec![], 0);
        for flavor in [0, 3, -1, 99] {
            let err = core.host_processor_info(flavor).unwrap_err();
            assert_eq!(err, ProcessorInfoError::InvalidFlavor(flavor));
            assert_eq!(err.kern_return(), KERN_INVALID_ARGUMENT);
        }
        let mut out = [0xdead_beef; 16];
        let (mut count, mut words) = (77, 88);
        assert!(core
            .host_processor_info_into(3, &mut out, &mut count, &mut words)
            .is_err());
        assert_eq!(out, [0xdead_beef; 16]);
        assert_eq!((count, words), (77, 88));
    }

    #[test]
    fn short_buffer_fails_typed_and_writes_nothing() {
        let mut core = make_core(4, None, vec![], 0);
        let mut out = [0xdead_beef; 19]; // basic needs 20
        let (mut count, mut words) = (77, 88);
        let err = core
            .host_processor_info_into(PROCESSOR_BASIC_INFO, &mut out, &mut count, &mut words)
            .unwrap_err();
        assert_eq!(
            err,
            ProcessorInfoError::ShortBuffer {
                needed: 20,
                provided: 19
            }
        );
        assert_eq!(err.kern_return(), KERN_INVALID_ARGUMENT);
        assert_eq!(out, [0xdead_beef; 19]);
        assert_eq!((count, words), (77, 88));
        // Exact-size buffer succeeds and sets both counts.
        let mut exact = [0u32; 20];
        core.host_processor_info_into(PROCESSOR_BASIC_INFO, &mut exact, &mut count, &mut words)
            .unwrap();
        assert_eq!((count, words), (4, 20));
        assert_eq!(exact[3], 0);
        assert_eq!(exact[8], 1);
    }

    #[test]
    fn load_counters_are_cumulative_and_monotonic() {
        let stat = Arc::new(Mutex::new("cpu0 100 1 50 800 0 0 0\n".to_string()));
        let stat2 = Arc::clone(&stat);
        let mut core = HostProcessorInfoCore::new(ProcessorInfoSources {
            processor_count: Box::new(|| 1),
            stat: Box::new(move || Some(stat2.lock().unwrap().clone())),
            cpuidle_idle_us: Box::new(|_| None),
            monotonic_us: Box::new(|| 0),
        });
        let first = core.host_processor_info(PROCESSOR_CPU_LOAD_INFO).unwrap();
        assert_eq!(first.info, vec![100, 50, 800, 1]);
        // Source goes backwards (reset / hotplug): no decrease.
        *stat.lock().unwrap() = "cpu0 10 0 5 80 0 0 0\n".to_string();
        let second = core.host_processor_info(PROCESSOR_CPU_LOAD_INFO).unwrap();
        assert_eq!(second.info, vec![100, 50, 800, 1]);
        // Source advances past the clamp: counters move again.
        *stat.lock().unwrap() = "cpu0 150 2 40 900 0 0 0\n".to_string();
        let third = core.host_processor_info(PROCESSOR_CPU_LOAD_INFO).unwrap();
        assert_eq!(third.info, vec![150, 50, 900, 2]);
    }

    #[test]
    fn mig_204_dispatch_and_processor_info_slot() {
        let mut core = make_core(2, None, vec![], 0);
        let result = core
            .dispatch_host_mig(HOST_PROCESSOR_INFO_MIG_REQUEST, PROCESSOR_BASIC_INFO)
            .unwrap();
        assert_eq!(result.info_count, 10);
        let err = core
            .dispatch_host_mig(203, PROCESSOR_BASIC_INFO)
            .unwrap_err();
        assert_eq!(err.kern_return(), KERN_INVALID_ARGUMENT);
        assert_eq!(
            core.processor_info(1, PROCESSOR_BASIC_INFO).unwrap(),
            vec![CPU_TYPE_ARM64, CPU_SUBTYPE_ARM64E, 1, 1, 0]
        );
        assert_eq!(
            core.processor_info(2, PROCESSOR_BASIC_INFO).unwrap_err(),
            ProcessorInfoError::InvalidSlot {
                slot: 2,
                processor_count: 2
            }
        );
    }

    #[test]
    fn processor_count_is_at_least_one() {
        let calls = Arc::new(AtomicUsize::new(0));
        let calls2 = Arc::clone(&calls);
        let mut core = HostProcessorInfoCore::new(ProcessorInfoSources {
            processor_count: Box::new(move || {
                calls2.fetch_add(1, Ordering::SeqCst);
                0
            }),
            stat: Box::new(|| None),
            cpuidle_idle_us: Box::new(|_| Some(0)),
            monotonic_us: Box::new(|| 1_000_000),
        });
        let result = core.host_processor_info(PROCESSOR_BASIC_INFO).unwrap();
        assert_eq!(result.processor_count, 1);
        assert_eq!(result.info_count, 5);
        assert!(host_processor_count() >= 1);
    }

    #[test]
    fn host_sources_produce_sane_load_info() {
        let mut core = HostProcessorInfoCore::default();
        let basic = core.host_processor_info(PROCESSOR_BASIC_INFO).unwrap();
        assert!(basic.processor_count >= 1);
        assert_eq!(
            basic.info_count,
            basic.processor_count * PROCESSOR_BASIC_INFO_COUNT as u32
        );
        let load = core.host_processor_info(PROCESSOR_CPU_LOAD_INFO).unwrap();
        assert_eq!(load.processor_count, basic.processor_count);
        assert_eq!(
            load.info_count,
            load.processor_count * PROCESSOR_CPU_LOAD_INFO_COUNT as u32
        );
        // Cumulative since boot: some idle or user time exists.
        assert!(load.info.iter().any(|&ticks| ticks > 0));
    }
}
