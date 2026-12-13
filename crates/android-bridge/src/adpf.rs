//! ADPF work-duration hints (Android Dynamic Performance
//! Framework, Android 13+) for the frame threads.
//!
//! After >50 ms idle the SoC governor drops CPU/GPU clocks
//! to the floor; the first swipe frames then pay the DVFS
//! ramp as 20-33 ms stalls. A hint session tells the
//! platform the target work duration per frame and the
//! actual duration of each frame, so clocks ramp ahead of
//! the work instead of behind it.
//!
//! `APerformanceHint_*` lives in `libandroid.so` and only
//! exists on Android 13+, so every symbol is resolved at
//! run time with `dlopen`/`dlsym`: the bridge library
//! still loads on Android 10, and on any host without the
//! API (x86_64 Linux tests included) resolution fails
//! clean and reporting is a no-op. `IOS_RUNTIME_ADPF=0`
//! disables hints and placement entirely.
//!
//! Eligible threads are the display-link/present thread
//! and the GPU service/submit/complete threads. Shader
//! compile workers are explicitly excluded: their work is
//! bursty, not frame-paced, and hinting it would hold
//! clocks up for background compilation. A multi-thread
//! session ranks candidates before any cap truncates the
//! set (`select_hint_threads`, `HintSession::create_ranked`):
//! frame/draw first, then submit/completion, then
//! service/display, then other host threads, workers last,
//! so a platform cap drops background work instead of the
//! frame thread. Eligible threads
//! are also pinned to the performance clusters (the
//! inherited affinity mask intersected with the perf mask,
//! so a cpuset restriction is never widened) at nice -8.

use std::ffi::c_void;
use std::sync::OnceLock;

/// Nice level for eligible frame threads.
pub const FRAME_THREAD_NICE: i32 = -8;
/// Requested rate assumed when the caller has none.
pub const DEFAULT_RATE_HZ: u32 = 120;

/// Which host thread is asking for hints/placement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThreadRole {
    /// Display-link callbacks + present (render_frame).
    DisplayLink,
    /// GPU command service thread.
    GpuService,
    /// GPU submit thread.
    GpuSubmit,
    /// GPU completion thread.
    GpuComplete,
    /// Shader compilation worker: never hinted or pinned.
    ShaderCompile,
    /// Anything else: never hinted or pinned.
    Other,
}

impl ThreadRole {
    pub fn eligible(self) -> bool {
        matches!(
            self,
            ThreadRole::DisplayLink
                | ThreadRole::GpuService
                | ThreadRole::GpuSubmit
                | ThreadRole::GpuComplete
        )
    }

    /// Ranking role for a multi-thread session. The
    /// display-link thread here also presents (render_frame),
    /// so it ranks as frame/draw, not as a pure display
    /// thread.
    pub fn hint_role(self) -> HintRole {
        match self {
            ThreadRole::DisplayLink => HintRole::FrameDraw,
            ThreadRole::GpuSubmit => HintRole::Submit,
            ThreadRole::GpuComplete => HintRole::Completion,
            ThreadRole::GpuService => HintRole::Service,
            ThreadRole::ShaderCompile => HintRole::Worker,
            ThreadRole::Other => HintRole::Other,
        }
    }
}

/// Role of a thread in a multi-thread hint session, for
/// ranking under a platform thread cap. When the platform
/// refuses the full set, truncation must drop background
/// work first: frame/draw, then submit/completion, then
/// service/display, then other host threads, workers last.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HintRole {
    /// Window/draw/present thread: the frame itself.
    FrameDraw,
    /// GPU submit thread.
    Submit,
    /// GPU completion thread.
    Completion,
    /// GPU/host service thread.
    Service,
    /// Pure display/vsync thread (does not draw).
    Display,
    /// Any other host thread.
    Other,
    /// Background worker (shader compile pool and kin).
    Worker,
}

impl HintRole {
    /// Rank tier, lower kept first. Submit/completion share
    /// a tier and service/display share a tier; order inside
    /// a tier is the caller's input order (stable).
    pub fn rank(self) -> u8 {
        match self {
            HintRole::FrameDraw => 0,
            HintRole::Submit | HintRole::Completion => 1,
            HintRole::Service | HintRole::Display => 2,
            HintRole::Other => 3,
            HintRole::Worker => 4,
        }
    }

    /// Roles a session may hint. Other/worker threads rank
    /// in selection (so drops report in order) but are
    /// never hinted: background work is not frame-paced.
    pub fn hintable(self) -> bool {
        self.rank() <= 2
    }
}

/// Classify a thread for ranking. An explicit role always
/// beats the name. Name matching is by role keyword token,
/// never by shared prefix: a window/draw thread whose name
/// shares a prefix with the shader compile pool (both
/// `vkfx-…`, say) must not group with the pool, or a cap
/// can truncate the frame thread away with the workers.
/// Name-only classification is a fallback; callers that
/// know the role pass it explicitly.
pub fn classify_thread_role(name: &str, explicit: Option<HintRole>) -> HintRole {
    if let Some(role) = explicit {
        return role;
    }
    // Tokens split on non-alphanumerics and camelCase humps.
    let mut tokens: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut prev_lower = false;
    for ch in name.chars() {
        if ch.is_ascii_alphanumeric() {
            if ch.is_ascii_uppercase() && prev_lower && !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            prev_lower = ch.is_ascii_lowercase() || ch.is_ascii_digit();
            cur.push(ch.to_ascii_lowercase());
        } else {
            if !cur.is_empty() {
                tokens.push(std::mem::take(&mut cur));
            }
            prev_lower = false;
        }
    }
    if !cur.is_empty() {
        tokens.push(cur);
    }
    let has = |kw: &str| tokens.iter().any(|t| t == kw);
    // Long keywords also match inside a glued token
    // (`shadercompile`, `gpUsubmit` after tokenizing).
    let contains = |kw: &str| tokens.iter().any(|t| t.contains(kw));
    // Frame keywords first: they are what the prefix trap
    // misfiles as worker work.
    if has("frame") || has("draw") || contains("window") || contains("present") {
        HintRole::FrameDraw
    } else if contains("submit") {
        HintRole::Submit
    } else if contains("complet") {
        HintRole::Completion
    } else if contains("service") {
        HintRole::Service
    } else if contains("display") || contains("vsync") || contains("compositor") {
        HintRole::Display
    } else if contains("worker")
        || contains("compile")
        || contains("compiler")
        || contains("shader")
        || has("pool")
        || contains("background")
    {
        HintRole::Worker
    } else if has("render") {
        // After worker: `render-worker-0` is a worker,
        // a bare `render` thread draws.
        HintRole::FrameDraw
    } else {
        HintRole::Other
    }
}

/// One thread offered for a multi-thread hint session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HintThreadCandidate {
    pub tid: i32,
    pub name: String,
    /// Explicit role; `None` classifies from `name`.
    pub role: Option<HintRole>,
}

impl HintThreadCandidate {
    pub fn new(tid: i32, name: impl Into<String>) -> Self {
        Self {
            tid,
            name: name.into(),
            role: None,
        }
    }

    pub fn with_role(tid: i32, name: impl Into<String>, role: HintRole) -> Self {
        Self {
            tid,
            name: name.into(),
            role: Some(role),
        }
    }
}

/// A candidate with its role resolved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RankedThread {
    pub tid: i32,
    pub name: String,
    pub role: HintRole,
}

/// Why a candidate is not in the session.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropReason {
    /// Ranked past the caller's cap.
    Cap,
    /// The platform refused a set this large; the set
    /// shrank past this thread before creation succeeded
    /// (or every size was refused).
    PlatformRefused,
    /// Other/worker role: ranked, never hinted.
    Excluded,
    /// Same tid as a higher-ranked candidate.
    Duplicate,
    /// tid <= 0.
    InvalidTid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DroppedThread {
    pub thread: RankedThread,
    pub reason: DropReason,
}

/// Outcome of capped selection: `kept` in rank order
/// (stable within a tier), `dropped` in rank order with
/// reasons (invalid tids last, in input order).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HintSelection {
    pub kept: Vec<RankedThread>,
    pub dropped: Vec<DroppedThread>,
}

impl HintSelection {
    /// Restore dropped-list rank order after merges that
    /// move threads between kept and dropped. Stable, so
    /// equal ranks keep their existing order; invalid tids
    /// stay last.
    fn sort_dropped(&mut self) {
        self.dropped
            .sort_by_key(|d| (d.reason == DropReason::InvalidTid, d.thread.role.rank()));
    }

    pub fn kept_tids(&self) -> Vec<i32> {
        self.kept.iter().map(|t| t.tid).collect()
    }

    pub fn dropped_tids(&self) -> Vec<i32> {
        self.dropped.iter().map(|d| d.thread.tid).collect()
    }
}

/// Rank candidates and keep the top `cap`. Ranking is
/// stable: equal tiers keep input order, so a caller that
/// lists its submit threads in priority order keeps that
/// order under truncation. Duplicate tids keep the
/// highest-ranked occurrence.
pub fn select_hint_threads(candidates: &[HintThreadCandidate], cap: usize) -> HintSelection {
    let mut ranked: Vec<RankedThread> = Vec::new();
    let mut invalid: Vec<DroppedThread> = Vec::new();
    for c in candidates {
        let thread = RankedThread {
            tid: c.tid,
            name: c.name.clone(),
            role: classify_thread_role(&c.name, c.role),
        };
        if c.tid <= 0 {
            invalid.push(DroppedThread {
                thread,
                reason: DropReason::InvalidTid,
            });
        } else {
            ranked.push(thread);
        }
    }
    ranked.sort_by_key(|t| t.role.rank());
    let mut selection = HintSelection::default();
    let mut seen: Vec<i32> = Vec::new();
    for thread in ranked {
        if seen.contains(&thread.tid) {
            selection.dropped.push(DroppedThread {
                thread,
                reason: DropReason::Duplicate,
            });
        } else if selection.kept.len() < cap {
            seen.push(thread.tid);
            selection.kept.push(thread);
        } else {
            seen.push(thread.tid);
            selection.dropped.push(DroppedThread {
                thread,
                reason: DropReason::Cap,
            });
        }
    }
    selection.dropped.extend(invalid);
    selection
}

/// Target work duration for a requested frame rate.
/// 0 Hz means "no requested rate" and takes the 120 Hz
/// default; rates clamp to 1..=240.
pub fn target_ns_for_rate(rate_hz: u32) -> i64 {
    let hz = if rate_hz == 0 {
        DEFAULT_RATE_HZ
    } else {
        rate_hz.clamp(1, 240)
    };
    ((1_000_000_000u64 + hz as u64 / 2) / hz as u64) as i64
}

/// Target from a pacer period; a zero period takes the
/// 120 Hz default target.
pub fn target_ns_for_period(period_ns: u64) -> i64 {
    if period_ns == 0 {
        target_ns_for_rate(0)
    } else {
        period_ns as i64
    }
}

/// Performance-cluster mask from per-CPU max frequencies
/// (kHz, index = CPU id): CPUs at the top frequency are
/// the performance cluster. All-equal frequencies (a
/// homogeneous part) yield the full mask. CPUs >= 64 are
/// outside the mask width and ignored.
pub fn perf_mask_from_max_freqs(max_freqs_khz: &[u64]) -> u64 {
    let top = max_freqs_khz.iter().copied().max().unwrap_or(0);
    if top == 0 {
        return 0;
    }
    let mut mask = 0u64;
    for (cpu, &freq) in max_freqs_khz.iter().enumerate().take(64) {
        if freq == top {
            mask |= 1u64 << cpu;
        }
    }
    mask
}

/// Pin target: inherited mask intersected with the perf
/// mask. `None` when either side is empty or the
/// intersection is empty (keep the inherited mask; never
/// widen a cpuset restriction).
pub fn intersect_perf(inherited: u64, perf: u64) -> Option<u64> {
    let mask = inherited & perf;
    (mask != 0).then_some(mask)
}

/// Placement decision for one thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placement {
    pub mask: u64,
    pub nice: i32,
}

/// Placement for `role`: eligible roles pin to the
/// intersected perf mask at nice -8; shader-compile
/// workers and other threads get no placement.
pub fn placement_plan(role: ThreadRole, inherited: u64, perf: u64) -> Option<Placement> {
    if !role.eligible() {
        return None;
    }
    intersect_perf(inherited, perf).map(|mask| Placement {
        mask,
        nice: FRAME_THREAD_NICE,
    })
}

pub fn adpf_enabled() -> bool {
    !matches!(std::env::var("IOS_RUNTIME_ADPF"), Ok(v) if v == "0")
}

type GetManager = unsafe extern "C" fn() -> *mut c_void;
type CreateSession = unsafe extern "C" fn(*mut c_void, *const i32, usize, i64) -> *mut c_void;
type UpdateTarget = unsafe extern "C" fn(*mut c_void, i64) -> i32;
type ReportActual = unsafe extern "C" fn(*mut c_void, i64) -> i32;
type CloseSession = unsafe extern "C" fn(*mut c_void);

struct Api {
    get_manager: GetManager,
    create_session: CreateSession,
    update_target: UpdateTarget,
    report_actual: ReportActual,
    close_session: CloseSession,
}

/// Resolve `APerformanceHint_*` from libandroid.so once.
/// `None` on Android < 13, on non-Android hosts, or when
/// any required symbol is missing: callers fall back to
/// no hints, never to a load failure.
fn api() -> Option<&'static Api> {
    static API: OnceLock<Option<Api>> = OnceLock::new();
    API.get_or_init(|| unsafe {
        let lib = libc::dlopen(c"libandroid.so".as_ptr(), libc::RTLD_NOW | libc::RTLD_LOCAL);
        if lib.is_null() {
            return None;
        }
        // The handle is deliberately leaked: the resolved
        // function pointers must stay valid for the process.
        macro_rules! sym {
            ($name:literal, $ty:ty) => {{
                let p = libc::dlsym(lib, concat!($name, "\0").as_ptr() as *const libc::c_char);
                if p.is_null() {
                    return None;
                }
                std::mem::transmute::<*mut c_void, $ty>(p)
            }};
        }
        Some(Api {
            get_manager: sym!("APerformanceHint_getManager", GetManager),
            create_session: sym!("APerformanceHint_createSession", CreateSession),
            update_target: sym!("APerformanceHint_updateTargetWorkDuration", UpdateTarget),
            report_actual: sym!("APerformanceHint_reportActualWorkDuration", ReportActual),
            close_session: sym!("APerformanceHint_closeSession", CloseSession),
        })
    })
    .as_ref()
}

/// Whether the ADPF API resolved on this host.
pub fn api_available() -> bool {
    api().is_some()
}

/// One hint session over a set of thread ids.
pub struct HintSession {
    session: *mut c_void,
    target_ns: i64,
}

// The session handle is only used through &mut self.
unsafe impl Send for HintSession {}

/// One creation attempt, distinguishing "no API here"
/// (retrying smaller cannot help) from "the platform
/// refused this set" (a smaller ranked set may succeed).
enum CreateAttempt<T> {
    Created(T),
    Unavailable,
    Refused,
}

fn try_create_tids(tids: &[i32], target_ns: i64) -> CreateAttempt<HintSession> {
    let Some(api) = api() else {
        return CreateAttempt::Unavailable;
    };
    let target_ns = target_ns.max(1);
    let session = unsafe {
        let manager = (api.get_manager)();
        if manager.is_null() {
            return CreateAttempt::Unavailable;
        }
        (api.create_session)(manager, tids.as_ptr(), tids.len(), target_ns)
    };
    if session.is_null() {
        CreateAttempt::Refused
    } else {
        CreateAttempt::Created(HintSession { session, target_ns })
    }
}

/// Drive creation over a ranked selection: attempt the
/// kept set, and on platform refusal drop the
/// lowest-ranked thread and retry, down to one thread.
/// The returned selection always describes the set that
/// was actually created (or, on failure, what was dropped
/// trying). Unavailable stops at once with the selection
/// untouched.
fn create_ranked_with<T>(
    mut selection: HintSelection,
    mut attempt: impl FnMut(&[i32]) -> CreateAttempt<T>,
) -> (Option<T>, HintSelection) {
    loop {
        if selection.kept.is_empty() {
            selection.sort_dropped();
            return (None, selection);
        }
        match attempt(&selection.kept_tids()) {
            CreateAttempt::Created(session) => {
                selection.sort_dropped();
                return (Some(session), selection);
            }
            CreateAttempt::Unavailable => {
                selection.sort_dropped();
                return (None, selection);
            }
            CreateAttempt::Refused => {
                let thread = selection.kept.pop().expect("kept checked non-empty");
                // Popped threads outrank every cap drop, so
                // they lead the dropped list to keep it in
                // rank order.
                selection.dropped.insert(
                    0,
                    DroppedThread {
                        thread,
                        reason: DropReason::PlatformRefused,
                    },
                );
            }
        }
    }
}

impl HintSession {
    /// Create a session for `tids` at `target_ns`. `None`
    /// when the API is absent, hints are disabled, the
    /// role is ineligible (shader-compile workers), or the
    /// platform refuses the session.
    pub fn create(role: ThreadRole, tids: &[i32], target_ns: i64) -> Option<Self> {
        if !role.eligible() || tids.is_empty() || !adpf_enabled() {
            return None;
        }
        match try_create_tids(tids, target_ns) {
            CreateAttempt::Created(session) => Some(session),
            CreateAttempt::Unavailable | CreateAttempt::Refused => None,
        }
    }

    /// Create a session over ranked candidates under a
    /// thread cap: rank first, truncate last, so a cap
    /// (the caller's, or a smaller one the platform
    /// imposes by refusing larger sets) drops workers and
    /// other host threads before submit/completion and
    /// never drops the frame/draw thread while anything
    /// lower-ranked remains. Other/worker candidates are
    /// excluded from the session even when the cap has
    /// room (background work is not frame-paced). The
    /// returned selection reports exactly which threads
    /// the session holds and which were dropped, and why;
    /// it is returned even when no session could be
    /// created (API absent, hints disabled, all refused).
    pub fn create_ranked(
        candidates: &[HintThreadCandidate],
        cap: usize,
        target_ns: i64,
    ) -> (Option<Self>, HintSelection) {
        let mut selection = select_hint_threads(candidates, cap);
        // Move non-hintable kept threads to dropped, keeping
        // the dropped list in rank order. They rank below
        // every hintable role, so no hintable thread lost a
        // cap slot to them.
        let mut hintable = Vec::new();
        let mut excluded = Vec::new();
        for thread in selection.kept.drain(..) {
            if thread.role.hintable() {
                hintable.push(thread);
            } else {
                excluded.push(DroppedThread {
                    thread,
                    reason: DropReason::Excluded,
                });
            }
        }
        selection.kept = hintable;
        excluded.extend(selection.dropped.drain(..));
        selection.dropped = excluded;
        selection.sort_dropped();
        if !adpf_enabled() {
            return (None, selection);
        }
        create_ranked_with(selection, |tids| try_create_tids(tids, target_ns))
    }

    pub fn target_ns(&self) -> i64 {
        self.target_ns
    }

    /// Update the target when the requested rate changes.
    pub fn update_target(&mut self, target_ns: i64) {
        let target_ns = target_ns.max(1);
        if target_ns == self.target_ns {
            return;
        }
        if let Some(api) = api() {
            unsafe { (api.update_target)(self.session, target_ns) };
            self.target_ns = target_ns;
        }
    }

    /// Report one frame's actual work duration.
    pub fn report_actual(&mut self, actual_ns: i64) {
        if let Some(api) = api() {
            unsafe { (api.report_actual)(self.session, actual_ns.max(1)) };
        }
    }
}

impl Drop for HintSession {
    fn drop(&mut self) {
        if let Some(api) = api() {
            unsafe { (api.close_session)(self.session) };
        }
    }
}

/// Current thread's kernel tid.
fn current_tid() -> i32 {
    unsafe { libc::syscall(libc::SYS_gettid) as i32 }
}

/// Inherited affinity mask of the current thread
/// (CPUs >= 64 truncated). 0 when unreadable.
#[cfg(target_os = "android")]
fn inherited_mask() -> u64 {
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        if libc::sched_getaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &mut set) != 0 {
            return 0;
        }
        let mut mask = 0u64;
        for cpu in 0..64 {
            if libc::CPU_ISSET(cpu, &set) {
                mask |= 1u64 << cpu;
            }
        }
        mask
    }
}

/// Perf mask from cpufreq sysfs; 0 when unreadable.
#[cfg(target_os = "android")]
fn perf_mask() -> u64 {
    let mut freqs = Vec::new();
    for cpu in 0..64 {
        let path = format!("/sys/devices/system/cpu/cpu{cpu}/cpufreq/cpuinfo_max_freq");
        match std::fs::read_to_string(&path) {
            Ok(text) => freqs.push(text.trim().parse::<u64>().unwrap_or(0)),
            Err(_) => break,
        }
    }
    perf_mask_from_max_freqs(&freqs)
}

/// Apply placement to the current thread (Android only;
/// best-effort: affinity/nice refusals keep the inherited
/// placement). Returns the plan that was attempted.
#[cfg(target_os = "android")]
fn apply_placement(role: ThreadRole) -> Option<Placement> {
    if !adpf_enabled() {
        return None;
    }
    let plan = placement_plan(role, inherited_mask(), perf_mask())?;
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        for cpu in 0..64 {
            if plan.mask & (1u64 << cpu) != 0 {
                libc::CPU_SET(cpu, &mut set);
            }
        }
        libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &set);
        libc::setpriority(libc::PRIO_PROCESS, current_tid() as u32, plan.nice);
    }
    Some(plan)
}

thread_local! {
    /// Present-thread session state: created lazily on the
    /// first reported frame, `None` inside once resolution
    /// or creation has failed (no per-frame retry).
    static PRESENT_SESSION: std::cell::RefCell<Option<Option<HintSession>>> =
        const { std::cell::RefCell::new(None) };
}

/// Report one presented frame's work duration from the
/// display-link/present thread. First call creates the
/// session (and applies perf-cluster placement on
/// Android); later calls update the target when the
/// pacer period changes and report the actual duration.
/// No-op where the API is absent.
pub fn report_present_work(actual_ns: u64, period_ns: u64) {
    if !adpf_enabled() {
        return;
    }
    PRESENT_SESSION.with(|slot| {
        let mut slot = slot.borrow_mut();
        if slot.is_none() {
            #[cfg(target_os = "android")]
            apply_placement(ThreadRole::DisplayLink);
            *slot = Some(HintSession::create(
                ThreadRole::DisplayLink,
                &[current_tid()],
                target_ns_for_period(period_ns),
            ));
        }
        if let Some(Some(session)) = slot.as_mut() {
            session.update_target(target_ns_for_period(period_ns));
            session.report_actual(actual_ns as i64);
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_math() {
        assert_eq!(target_ns_for_rate(120), 8_333_333);
        assert_eq!(target_ns_for_rate(60), 16_666_667);
        assert_eq!(target_ns_for_rate(90), 11_111_111);
        assert_eq!(target_ns_for_rate(0), 8_333_333); // 120 Hz default
        assert_eq!(target_ns_for_rate(1000), target_ns_for_rate(240));
        assert_eq!(target_ns_for_period(16_666_667), 16_666_667);
        assert_eq!(target_ns_for_period(0), 8_333_333);
    }

    #[test]
    fn mask_intersect() {
        // 4 little (cpu0-3) + 3 big (cpu4-6) + 1 prime (cpu7):
        // perf = prime only at top freq.
        let freqs = [1800, 1800, 1800, 1800, 2800, 2800, 2800, 3200];
        assert_eq!(perf_mask_from_max_freqs(&freqs), 0b1000_0000);
        // Big+prime share the top on some parts.
        let freqs = [1800, 1800, 1800, 1800, 3200, 3200, 3200, 3200];
        assert_eq!(perf_mask_from_max_freqs(&freqs), 0b1111_0000);
        assert_eq!(perf_mask_from_max_freqs(&[2000; 8]), 0xff);
        assert_eq!(perf_mask_from_max_freqs(&[]), 0);
        // Inherited cpuset is never widened.
        assert_eq!(intersect_perf(0b0000_1111, 0b1111_0000), None);
        assert_eq!(intersect_perf(0b1111_1111, 0b1111_0000), Some(0b1111_0000));
        assert_eq!(intersect_perf(0, 0xff), None);
        assert_eq!(intersect_perf(0xff, 0), None);
    }

    #[test]
    fn compile_workers_excluded() {
        for role in [
            ThreadRole::DisplayLink,
            ThreadRole::GpuService,
            ThreadRole::GpuSubmit,
            ThreadRole::GpuComplete,
        ] {
            assert!(role.eligible());
            assert_eq!(
                placement_plan(role, 0xff, 0xf0),
                Some(Placement {
                    mask: 0xf0,
                    nice: -8
                })
            );
        }
        for role in [ThreadRole::ShaderCompile, ThreadRole::Other] {
            assert!(!role.eligible());
            assert_eq!(placement_plan(role, 0xff, 0xf0), None);
            assert!(HintSession::create(role, &[1], target_ns_for_rate(120)).is_none());
        }
    }

    fn cand(tid: i32, name: &str) -> HintThreadCandidate {
        HintThreadCandidate::new(tid, name)
    }

    #[test]
    fn ranking_order_and_cap_of_five() {
        // Input deliberately worst-first: workers and other
        // host threads ahead of every frame thread.
        let candidates = [
            cand(10, "vkfx-shader-compile-0"),
            cand(11, "vkfx-shader-compile-1"),
            cand(12, "host-io"),
            cand(13, "display-vsync"),
            cand(14, "gpu-service"),
            cand(15, "gpu-complete"),
            cand(16, "gpu-submit"),
            cand(17, "vkfx-window-draw"),
        ];
        let sel = select_hint_threads(&candidates, 5);
        // Frame first; submit/completion tier keeps input
        // order (complete was listed first); then the
        // service/display tier, also input order.
        assert_eq!(sel.kept_tids(), vec![17, 15, 16, 13, 14]);
        assert_eq!(
            sel.kept.iter().map(|t| t.role).collect::<Vec<_>>(),
            vec![
                HintRole::FrameDraw,
                HintRole::Completion,
                HintRole::Submit,
                HintRole::Display,
                HintRole::Service,
            ]
        );
        // Dropped reported in rank order with reasons:
        // other host thread before the compile workers.
        assert_eq!(sel.dropped_tids(), vec![12, 10, 11]);
        assert!(sel.dropped.iter().all(|d| d.reason == DropReason::Cap));
        // No cap pressure: everything kept, workers last.
        let sel = select_hint_threads(&candidates, 99);
        assert_eq!(sel.kept_tids(), vec![17, 15, 16, 13, 14, 12, 10, 11]);
        assert!(sel.dropped.is_empty());
        // Cap of one keeps only the frame thread; cap of
        // zero keeps nothing and reports all of it.
        assert_eq!(select_hint_threads(&candidates, 1).kept_tids(), vec![17]);
        let sel = select_hint_threads(&candidates, 0);
        assert!(sel.kept.is_empty());
        assert_eq!(sel.dropped.len(), candidates.len());
    }

    #[test]
    fn name_prefix_trap_and_explicit_role() {
        // The window/draw thread shares the `vkfx-` prefix
        // with the compile pool and is listed after five
        // pool workers: prefix grouping would rank it with
        // the workers and a cap of five would drop it.
        let mut candidates: Vec<HintThreadCandidate> = (0..5)
            .map(|i| cand(20 + i, &format!("vkfx-compile-{i}")))
            .collect();
        candidates.push(cand(30, "vkfx-window"));
        candidates.push(cand(31, "vkfx-submit"));
        let sel = select_hint_threads(&candidates, 5);
        assert_eq!(sel.kept_tids(), vec![30, 31, 20, 21, 22]);
        assert_eq!(sel.kept[0].role, HintRole::FrameDraw);
        assert_eq!(sel.dropped_tids(), vec![23, 24]);

        // Explicit role beats the name in both directions.
        assert_eq!(
            classify_thread_role("vkfx-compile-9", Some(HintRole::FrameDraw)),
            HintRole::FrameDraw
        );
        assert_eq!(
            classify_thread_role("vkfx-window-draw", Some(HintRole::Worker)),
            HintRole::Worker
        );
        // Name-only classification across the roles.
        assert_eq!(classify_thread_role("present", None), HintRole::FrameDraw);
        assert_eq!(classify_thread_role("gpuSubmit", None), HintRole::Submit);
        assert_eq!(
            classify_thread_role("completion-queue", None),
            HintRole::Completion
        );
        assert_eq!(classify_thread_role("gpu-service", None), HintRole::Service);
        assert_eq!(
            classify_thread_role("display-link", None),
            HintRole::Display
        );
        assert_eq!(
            classify_thread_role("render-worker-0", None),
            HintRole::Worker
        );
        assert_eq!(classify_thread_role("render", None), HintRole::FrameDraw);
        assert_eq!(classify_thread_role("host-io", None), HintRole::Other);
        // ThreadRole mapping: our display-link thread draws.
        assert_eq!(ThreadRole::DisplayLink.hint_role(), HintRole::FrameDraw);
        assert_eq!(ThreadRole::ShaderCompile.hint_role(), HintRole::Worker);
    }

    #[test]
    fn stable_within_role_and_dropped_reasons() {
        // Three submit threads keep input order under a cap
        // that cuts inside the role.
        let candidates = [
            cand(41, "gpu-submit-a"),
            cand(42, "gpu-submit-b"),
            cand(43, "gpu-submit-c"),
            cand(44, "window-draw"),
            cand(44, "gpu-submit-duplicate"),
            cand(0, "window-draw"),
            cand(-3, "gpu-submit"),
        ];
        let sel = select_hint_threads(&candidates, 3);
        assert_eq!(sel.kept_tids(), vec![44, 41, 42]);
        assert_eq!(
            sel.dropped
                .iter()
                .map(|d| (d.thread.tid, d.reason))
                .collect::<Vec<_>>(),
            vec![
                (43, DropReason::Cap),
                (44, DropReason::Duplicate),
                (0, DropReason::InvalidTid),
                (-3, DropReason::InvalidTid),
            ]
        );
    }

    #[test]
    fn platform_refusal_shrinks_ranked_set() {
        // Fake platform with a cap of five: an eight-thread
        // ranked set is refused until it shrinks to five,
        // dropping lowest-ranked first.
        let candidates = [
            cand(50, "shader-compile-0"),
            cand(51, "host-io"),
            cand(52, "display"),
            cand(53, "gpu-service"),
            cand(54, "gpu-complete"),
            cand(55, "gpu-submit"),
            cand(56, "window-draw"),
            cand(57, "gpu-submit-b"),
        ];
        let selection = select_hint_threads(&candidates, 99);
        let mut attempts: Vec<Vec<i32>> = Vec::new();
        let (session, sel) = create_ranked_with(selection, |tids| {
            attempts.push(tids.to_vec());
            if tids.len() > 5 {
                CreateAttempt::Refused
            } else {
                CreateAttempt::Created(())
            }
        });
        assert!(session.is_some());
        // Ranked order attempted first; each refusal drops
        // exactly the lowest-ranked remaining thread.
        assert_eq!(attempts[0], vec![56, 54, 55, 57, 52, 53, 51, 50]);
        assert_eq!(attempts.len(), 4);
        assert_eq!(sel.kept_tids(), vec![56, 54, 55, 57, 52]);
        assert_eq!(
            sel.dropped
                .iter()
                .map(|d| (d.thread.tid, d.reason))
                .collect::<Vec<_>>(),
            vec![
                (53, DropReason::PlatformRefused),
                (51, DropReason::PlatformRefused),
                (50, DropReason::PlatformRefused),
            ]
        );
        drop(session);

        // Unavailable (no API) does not shrink: selection
        // comes back untouched after one attempt.
        let selection = select_hint_threads(&candidates, 99);
        let mut calls = 0;
        let (session, sel) = create_ranked_with::<()>(selection, |_| {
            calls += 1;
            CreateAttempt::Unavailable
        });
        assert!(session.is_none());
        assert_eq!(calls, 1);
        assert_eq!(sel.kept.len(), candidates.len());
        assert!(sel.dropped.is_empty());

        // Refusal at every size ends with nothing kept and
        // every thread reported PlatformRefused, rank order.
        let selection = select_hint_threads(&candidates[..3], 99);
        let (session, sel) = create_ranked_with::<()>(selection, |_| CreateAttempt::Refused);
        assert!(session.is_none());
        assert!(sel.kept.is_empty());
        assert_eq!(sel.dropped_tids(), vec![52, 51, 50]);
        assert!(sel
            .dropped
            .iter()
            .all(|d| d.reason == DropReason::PlatformRefused));
    }

    #[test]
    fn create_ranked_excludes_workers_and_reports() {
        // Even with cap room, other/worker candidates are
        // excluded from the session set and reported; on a
        // host without the API no session is created and
        // the selection still describes the ranked set.
        let candidates = [
            HintThreadCandidate::with_role(60, "vkfx-compile-0", HintRole::FrameDraw),
            cand(61, "gpu-submit"),
            cand(62, "shader-compile-1"),
            cand(63, "host-io"),
        ];
        let (session, sel) = HintSession::create_ranked(&candidates, 5, target_ns_for_rate(120));
        // On Android the platform may refuse the fake tids
        // and shrink the set further; the exclusion and
        // reporting assertions are host-side.
        #[cfg(not(target_os = "android"))]
        {
            assert!(session.is_none());
            assert_eq!(sel.kept_tids(), vec![60, 61]);
        }
        drop(session);
        #[cfg(not(target_os = "android"))]
        assert_eq!(
            sel.dropped
                .iter()
                .map(|d| (d.thread.tid, d.reason))
                .collect::<Vec<_>>(),
            vec![(63, DropReason::Excluded), (62, DropReason::Excluded)]
        );
        #[cfg(target_os = "android")]
        let _ = &sel;
    }

    #[test]
    fn absent_api_falls_back_clean() {
        // Hosts without libandroid.so (x86_64 Linux CI):
        // resolution fails clean and every entry point is a
        // no-op rather than a load error.
        #[cfg(not(target_os = "android"))]
        {
            assert!(!api_available());
            assert!(HintSession::create(
                ThreadRole::DisplayLink,
                &[current_tid()],
                target_ns_for_rate(120)
            )
            .is_none());
            report_present_work(5_000_000, 8_333_333);
        }
    }
}
