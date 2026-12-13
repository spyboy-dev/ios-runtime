//! Fast-core pinning for guest/emulation threads.
//!
//! Semantics from the i2D64 reference (RadekParek/i2D64,
//! MPL-2.0, behavior oracle only, no code copied; research
//! round 79): emulation threads pin to the fastest CPU
//! cluster and try to raise priority. Both are scheduling
//! hints only; failure changes nothing.
//!
//! This lives in android-bridge, not darwin-kernel: affinity
//! and nice values are host (Linux/Android) scheduling state
//! of the thread running guest code, not guest-visible
//! Darwin semantics. ADPF hints (unmerged verify branches)
//! tell the scheduler a thread is performance-sensitive;
//! they do not keep it off little cores, which is the gap
//! this closes.
//!
//! Contract: every failure is a typed no-op result. Nothing
//! here panics, blocks, or fails guest execution. Pinning is
//! skipped entirely when it cannot help: homogeneous
//! topology, a single CPU, or no cpufreq data.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

/// Default sysfs CPU root on Linux/Android.
pub const SYS_CPU_ROOT: &str = "/sys/devices/system/cpu";

/// A CPU counts as fast-cluster when its max frequency is
/// at least this percentage of the fastest CPU's. 85 keeps
/// the prime core plus the big cluster on common 4+3+1 and
/// 3+4+1 parts (e.g. 2.8/3.2 GHz = 87.5%) instead of
/// serializing every guest thread onto one prime core,
/// while still excluding the little cluster.
pub const FAST_CLUSTER_PERCENT: u64 = 85;

/// Nice value the priority raise aims for. Modest on
/// purpose; unprivileged Android app threads usually cannot
/// go below 0 at all, and that refusal is a typed no-op.
pub const DEFAULT_TARGET_NICE: i32 = -2;

/// One CPU's maximum frequency, when cpufreq exposes it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CpuFreq {
    pub cpu: usize,
    /// `cpuinfo_max_freq` (falling back to
    /// `scaling_max_freq`), in kHz as sysfs reports it.
    pub max_khz: Option<u64>,
}

/// Per-CPU max frequencies for one machine.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Topology {
    pub cpus: Vec<CpuFreq>,
}

impl Topology {
    /// Build from bare frequencies indexed by CPU id; the
    /// injection point for tests and synthetic topologies.
    pub fn from_max_khz(freqs: &[Option<u64>]) -> Self {
        Self {
            cpus: freqs
                .iter()
                .enumerate()
                .map(|(cpu, &max_khz)| CpuFreq { cpu, max_khz })
                .collect(),
        }
    }

    /// Read `<root>/cpu<N>/cpufreq/{cpuinfo,scaling}_max_freq`
    /// for every `cpu<N>` directory under `root`. Missing
    /// directories, unreadable files, and unparsable values
    /// yield `max_khz: None` for that CPU (or an empty
    /// topology when the root itself is unreadable); this
    /// never errors.
    pub fn read_from(root: &Path) -> Self {
        let mut cpus = Vec::new();
        if let Ok(entries) = std::fs::read_dir(root) {
            for entry in entries.flatten() {
                let name = entry.file_name();
                let Some(id) = name
                    .to_str()
                    .and_then(|n| n.strip_prefix("cpu"))
                    .and_then(|n| n.parse::<usize>().ok())
                else {
                    continue;
                };
                let cpufreq = entry.path().join("cpufreq");
                let max_khz = read_khz(&cpufreq.join("cpuinfo_max_freq"))
                    .or_else(|| read_khz(&cpufreq.join("scaling_max_freq")));
                cpus.push(CpuFreq { cpu: id, max_khz });
            }
        }
        cpus.sort_by_key(|c| c.cpu);
        Self { cpus }
    }

    /// The host topology, read once and cached: cpufreq
    /// ceilings do not change while the process runs.
    pub fn host() -> &'static Topology {
        static HOST: OnceLock<Topology> = OnceLock::new();
        HOST.get_or_init(|| Topology::read_from(Path::new(SYS_CPU_ROOT)))
    }
}

fn read_khz(path: &Path) -> Option<u64> {
    let text = std::fs::read_to_string(path).ok()?;
    let khz: u64 = text.trim().parse().ok()?;
    (khz > 0).then_some(khz)
}

/// Why pinning was skipped before any syscall.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NoOpReason {
    /// No CPUs in the topology at all.
    Empty,
    /// One CPU; there is nowhere else to land.
    SingleCpu,
    /// No CPU exposes a max frequency.
    NoData,
    /// Fewer than two CPUs expose a max frequency, so no
    /// cluster comparison is possible.
    InsufficientData { known: usize },
    /// Every CPU reports the same max frequency; pinning
    /// to "all of them" restricts nothing and helps nothing.
    Homogeneous { max_khz: u64 },
}

/// Result of choosing the fast cluster from a topology.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClusterSelection {
    FastCluster {
        cpus: Vec<usize>,
        max_khz: u64,
        /// Lowest frequency admitted, kHz (85% of max,
        /// rounded down).
        threshold_khz: u64,
    },
    NoOp(NoOpReason),
}

/// Pick the fastest cluster: CPUs whose max frequency is
/// at least [`FAST_CLUSTER_PERCENT`]% of the fastest.
/// CPUs without frequency data are excluded from the set
/// (unknown is not assumed fast); if the known CPUs show
/// no spread, the result is a no-op rather than a guess.
pub fn select_fast_cluster(topology: &Topology) -> ClusterSelection {
    if topology.cpus.is_empty() {
        return ClusterSelection::NoOp(NoOpReason::Empty);
    }
    if topology.cpus.len() == 1 {
        return ClusterSelection::NoOp(NoOpReason::SingleCpu);
    }
    let known: Vec<&CpuFreq> = topology
        .cpus
        .iter()
        .filter(|c| c.max_khz.is_some())
        .collect();
    if known.is_empty() {
        return ClusterSelection::NoOp(NoOpReason::NoData);
    }
    if known.len() < 2 {
        return ClusterSelection::NoOp(NoOpReason::InsufficientData { known: known.len() });
    }
    let max_khz = known.iter().filter_map(|c| c.max_khz).max().unwrap_or(0);
    let min_khz = known.iter().filter_map(|c| c.max_khz).min().unwrap_or(0);
    if min_khz == max_khz {
        return ClusterSelection::NoOp(NoOpReason::Homogeneous { max_khz });
    }
    let threshold_khz = max_khz * FAST_CLUSTER_PERCENT / 100;
    let cpus: Vec<usize> = known
        .iter()
        .filter(|c| c.max_khz.is_some_and(|f| f >= threshold_khz))
        .map(|c| c.cpu)
        .collect();
    // max_khz itself always passes the threshold, so cpus
    // is non-empty; guard anyway to keep the no-panic
    // contract obvious.
    if cpus.is_empty() {
        return ClusterSelection::NoOp(NoOpReason::NoData);
    }
    ClusterSelection::FastCluster {
        cpus,
        max_khz,
        threshold_khz,
    }
}

/// Outcome of one affinity attempt on the calling thread.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinOutcome {
    Pinned {
        cpus: Vec<usize>,
    },
    /// Selection said there is nothing worth pinning to.
    NoOp(NoOpReason),
    /// `sched_setaffinity` refused (e.g. cpuset limits);
    /// the thread keeps its previous mask.
    AffinityFailed {
        cpus: Vec<usize>,
        errno: Option<i32>,
    },
    /// A CPU id does not fit `cpu_set_t`; no syscall made.
    InvalidCpus {
        cpus: Vec<usize>,
    },
    /// No affinity syscall on this platform.
    UnsupportedPlatform {
        cpus: Vec<usize>,
    },
}

/// Outcome of one priority-raise attempt. Never an error
/// for the caller, whatever this says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PriorityOutcome {
    Raised {
        from: i32,
        to: i32,
    },
    /// Already at or above (numerically at or below) the
    /// target nice value; nothing attempted.
    AlreadyAtOrAbove {
        current: i32,
        target: i32,
    },
    /// `setpriority` refused, typically EACCES for an
    /// unprivileged thread asking to go below nice 0.
    Failed {
        target: i32,
        errno: Option<i32>,
    },
    UnsupportedPlatform,
}

/// Knobs for [`pin_current_thread_with`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PinOptions {
    pub raise_priority: bool,
    pub target_nice: i32,
}

impl Default for PinOptions {
    fn default() -> Self {
        Self {
            raise_priority: true,
            target_nice: DEFAULT_TARGET_NICE,
        }
    }
}

/// What one pinning call did, for logging/probes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinReport {
    pub selection: ClusterSelection,
    pub pin: PinOutcome,
    /// `None` when the options did not ask for a raise.
    pub priority: Option<PriorityOutcome>,
}

/// Pin the calling thread to `cpus` via `sched_setaffinity`
/// (Linux/Android). Typed result on every path.
pub fn pin_current_thread_to(cpus: &[usize]) -> PinOutcome {
    if cpus.is_empty() {
        return PinOutcome::InvalidCpus {
            cpus: cpus.to_vec(),
        };
    }
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        // SAFETY: cpu_set_t is plain data; CPU_ZERO/CPU_SET
        // write within it after the bounds check, and
        // sched_setaffinity reads size_of::<cpu_set_t>()
        // bytes from the live local.
        unsafe {
            let mut set: libc::cpu_set_t = std::mem::zeroed();
            libc::CPU_ZERO(&mut set);
            for &cpu in cpus {
                if cpu >= libc::CPU_SETSIZE as usize {
                    return PinOutcome::InvalidCpus {
                        cpus: cpus.to_vec(),
                    };
                }
                libc::CPU_SET(cpu, &mut set);
            }
            let rc = libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &set);
            if rc == 0 {
                PinOutcome::Pinned {
                    cpus: cpus.to_vec(),
                }
            } else {
                PinOutcome::AffinityFailed {
                    cpus: cpus.to_vec(),
                    errno: std::io::Error::last_os_error().raw_os_error(),
                }
            }
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    {
        PinOutcome::UnsupportedPlatform {
            cpus: cpus.to_vec(),
        }
    }
}

/// Try to raise the calling thread's priority to
/// `target_nice`. Reads the current value first so an
/// already-raised thread is left alone. Never fails the
/// caller; refusal is [`PriorityOutcome::Failed`].
pub fn try_raise_priority(target_nice: i32) -> PriorityOutcome {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        // getpriority can legitimately return -1, so errno
        // must be cleared first to tell value from error.
        // SAFETY: plain libc calls with scalar arguments;
        // errno_ptr names this thread's errno cell.
        unsafe {
            *errno_ptr() = 0;
            let current = libc::getpriority(libc::PRIO_PROCESS, 0);
            if current == -1 && *errno_ptr() != 0 {
                // Cannot read current value; still attempt
                // the raise below rather than giving up.
            } else if current <= target_nice {
                return PriorityOutcome::AlreadyAtOrAbove {
                    current,
                    target: target_nice,
                };
            }
            if libc::setpriority(libc::PRIO_PROCESS, 0, target_nice) == 0 {
                PriorityOutcome::Raised {
                    from: current,
                    to: target_nice,
                }
            } else {
                PriorityOutcome::Failed {
                    target: target_nice,
                    errno: std::io::Error::last_os_error().raw_os_error(),
                }
            }
        }
    }
    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    {
        let _ = target_nice;
        PriorityOutcome::UnsupportedPlatform
    }
}

/// This thread's errno cell: glibc/musl name it
/// `__errno_location`, bionic names it `__errno`.
#[cfg(any(target_os = "linux", target_os = "android"))]
unsafe fn errno_ptr() -> *mut i32 {
    #[cfg(target_os = "android")]
    // SAFETY: caller upholds the unsafe contract.
    unsafe {
        libc::__errno()
    }
    #[cfg(not(target_os = "android"))]
    // SAFETY: caller upholds the unsafe contract.
    unsafe {
        libc::__errno_location()
    }
}

/// Full pinning pass against an explicit topology: select,
/// pin, optionally raise priority. The injection seam for
/// tests; production uses [`pin_current_thread`].
pub fn pin_current_thread_with(topology: &Topology, options: PinOptions) -> PinReport {
    let selection = select_fast_cluster(topology);
    let pin = match &selection {
        ClusterSelection::FastCluster { cpus, .. } => pin_current_thread_to(cpus),
        ClusterSelection::NoOp(reason) => PinOutcome::NoOp(*reason),
    };
    let priority = options
        .raise_priority
        .then(|| try_raise_priority(options.target_nice));
    PinReport {
        selection,
        pin,
        priority,
    }
}

/// Pin the calling (guest/emulation) thread to the host's
/// fast cluster and try to raise its priority. Call at
/// guest thread start; repeat calls are harmless (same
/// mask, priority already raised). The result is for
/// logging only — guest execution proceeds regardless.
pub fn pin_current_thread() -> PinReport {
    pin_current_thread_with(Topology::host(), PinOptions::default())
}

/// Sysfs root as a path, for callers building variants.
pub fn sys_cpu_root() -> PathBuf {
    PathBuf::from(SYS_CPU_ROOT)
}
