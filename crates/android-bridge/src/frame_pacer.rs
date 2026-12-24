//! Frame pacing: commit-triggered vsync with coalescing.
//!
//! Semantics from PortQuarry 0.5.17 stage 4 (oracle
//! notes: docs/reference/portquarry.md):
//!
//! - When a layer-tree commit arrives and the next
//!   scheduled vsync is more than 2 ms away, fire the
//!   guest vsync immediately instead of waiting for the
//!   grid; fire at most once per 8 ms. A free-running
//!   60 Hz timer adds ~8 ms average delay on its own.
//! - While the guest is behind, coalesce: drop stale
//!   intermediate commits and present the newest one
//!   rather than queueing every frame.
//! - Predicted touches are deliberately not used: an
//!   overshooting predicted position can reverse the
//!   velocity the guest measures at finger lift.
//!
//! The pacer is clock-agnostic: callers pass monotonic
//! nanoseconds, so the probe drives it on a synthetic
//! clock and the session drives it from the media epoch.
//!
//! Display-link fires number grid ticks (oracle:
//! docs/reference/reims-vgpu.md round 43). A fire asked
//! late, after the host held the refresh past one or
//! more grid ticks, is a single fire whose tick count
//! advances by every tick passed and whose stamp is the
//! latest grid tick, never the late wall time: a guest
//! deriving the period as stamp gap over count gap then
//! measures the mode's period even across a stall. A
//! commit-vsync early fire passes no new grid tick, so
//! it advances the count by zero and stamps wall time,
//! exactly as before; it is not a grid tick and must not
//! inflate the count the next grid fire is measured
//! against.
//!
//! Legacy mode reproduces the pre-slice pacing for
//! comparison: commits present FIFO at grid ticks,
//! stale frames included. It is selected with
//! `IOS_RUNTIME_COMMIT_VSYNC=0` or `set_mode`.
//!
//! Drag/fling pacing (semantics from iDroid a4bb2f8,
//! oracle notes in `drag_pacing`): while a drag is
//! latched at matched high rates a commit may wait one
//! full refresh, after a flick half a refresh; MOVEs
//! renew the pace window under its original ticket and
//! listener deadline, stop/new pace cancels the wait,
//! and the held (newest) commit is never discarded —
//! cancelling only releases it. Rates default to
//! 60 Hz, where the wait is zero and pacing is exactly
//! as before; `set_drag_rates` plus the `on_touch_*`
//! feeds arm it. Launcher touch wiring is owed.
//!
//! Slow-frame attribution (semantics from OneiOS ae81e8b,
//! oracle notes: docs/reference/oneios.md): flush
//! intervals over a 120 Hz reference budget are split at
//! the first in-window GPU submission so a slow frame can
//! be attributed to guest work before submission versus
//! GPU/present after it. See `SlowFrameTracker`.

use std::collections::VecDeque;

use crate::drag_pacing::{
    drag_wait_nanos, flick_wait_nanos, PaceGate, PaceKind, PaceWindow, ScrollPacing,
    ScrollState, StopDetector, UpOutcome,
};

/// Fire early only when the next grid vsync is farther
/// away than this.
pub const EARLY_FIRE_MIN_GAP_NS: u64 = 2_000_000;
/// Minimum spacing between vsync fires.
pub const MIN_FIRE_SPACING_NS: u64 = 8_000_000;
/// Default display period (60 Hz).
pub const DEFAULT_PERIOD_NS: u64 = 16_666_667;
/// Slow-frame reference budget: one 120 Hz interval
/// (8,333 us). This is a reference for attribution, not
/// the measured panel cadence: intentionally slower
/// content may exceed it without missing a refresh.
pub const SLOW_FRAME_BUDGET_NS: u64 = 8_333_000;
/// Flush intervals at or above this ceiling are stalls
/// (suspend, load, a burst of queued work draining), not
/// frame pacing, and are excluded from the slow sample.
pub const SLOW_FRAME_BURST_CEILING_NS: u64 = 100_000_000;

/// Bounded history kept for stats and probe asserts.
const HISTORY_CAP: usize = 1024;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PacerMode {
    /// Commit-triggered vsync + coalescing (current).
    CommitVsync,
    /// Grid-tick FIFO (pre-slice behavior, comparison).
    LegacyGrid,
}

impl PacerMode {
    /// Environment selection: `IOS_RUNTIME_COMMIT_VSYNC=0`
    /// keeps the legacy grid pacing.
    pub fn from_env() -> Self {
        match std::env::var("IOS_RUNTIME_COMMIT_VSYNC") {
            Ok(value) if value == "0" => PacerMode::LegacyGrid,
            _ => PacerMode::CommitVsync,
        }
    }
}

/// One guest layer-tree commit awaiting presentation.
#[derive(Clone, Copy, Debug)]
pub struct Commit {
    pub seq: u64,
    pub commit_ns: u64,
    /// Touch timestamp when the commit came from touch
    /// delivery; drives touch-to-frame accounting.
    pub touch_ns: Option<u64>,
}

/// What the presenter should do at a poll instant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Present now (a vsync fire).
    FireNow,
    /// Present at this grid time; poll again then.
    WaitUntil(u64),
    /// Nothing to present.
    Idle,
}

/// One display-link fire, as handed to the guest link
/// callbacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LinkFire {
    /// Grid ticks this fire accounts for: 1 on time, N
    /// after a stall spanning N ticks, 0 for a
    /// commit-vsync early fire that passed no new tick.
    pub tick_advance: u64,
    /// Timestamp for the guest callback, in pacer-clock
    /// nanoseconds: the grid tick when `on_grid`, wall
    /// time for an early (or legacy-mode) fire.
    pub stamp_ns: u64,
    /// Index of the latest grid tick at or before the
    /// fire instant (tick k falls at
    /// `anchor + k * period`).
    pub tick_index: u64,
    /// True when this fire is a grid tick (on-time or
    /// late); false for an early fire between ticks.
    pub on_grid: bool,
}

/// Per-present latency record.
#[derive(Clone, Copy, Debug)]
pub struct FrameLatency {
    pub seq: u64,
    pub commit_to_present_ns: u64,
    pub touch_to_frame_ns: Option<u64>,
}

/// How one over-budget flush interval splits around the
/// first GPU submission inside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlowFrameClass {
    /// At least half the interval elapsed before the
    /// first in-window submission: guest work (or waiting
    /// to submit) dominates. An exact half counts here.
    MostlyPreSubmit,
    /// More than half the interval elapsed between the
    /// first in-window submission and the flush:
    /// GPU/present work after submission dominates.
    MostlySubmitToFlush,
    /// No submission timestamp fell inside the interval,
    /// so the split is unknown. This is not evidence the
    /// guest submitted nothing at all; the submission may
    /// be unobserved or outside the window.
    NoInWindowSubmit,
}

impl SlowFrameClass {
    pub fn as_str(&self) -> &'static str {
        match self {
            SlowFrameClass::MostlyPreSubmit => "mostly-pre-submit",
            SlowFrameClass::MostlySubmitToFlush => "mostly-submit-to-flush",
            SlowFrameClass::NoInWindowSubmit => "no-in-window-submit",
        }
    }
}

/// One guest flush interval to attribute. All timestamps
/// are monotonic nanoseconds on the pacer's clock.
#[derive(Clone, Copy, Debug)]
pub struct FlushIntervalSample {
    /// Previous flush instant (interval start).
    pub start_ns: u64,
    /// This flush instant (interval end).
    pub end_ns: u64,
    /// First GPU submission observed for this interval,
    /// when the submit path reports one.
    pub first_submit_ns: Option<u64>,
    /// Observed render-fence retire instant, when one was
    /// seen. A fence inside the interval is a timing hint
    /// only: it is not proof the fence belongs to these
    /// pixels or measures GPU execution alone.
    pub fence_retire_ns: Option<u64>,
}

/// What recording one flush interval did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlowFrameOutcome {
    /// Interval at or under the budget: not a slow frame.
    UnderBudget,
    /// Interval at or above the burst ceiling: a stall,
    /// excluded from the slow sample.
    BurstExcluded,
    /// Over budget and under the ceiling: counted.
    Classified(SlowFrameClass),
    /// End at or before start: no interval to attribute.
    Invalid,
}

/// The worst (longest) slow interval in a window, split
/// around its first in-window submission. A stage that
/// was not observed is `None` (unknown), never zero; a
/// measured stage may legitimately be zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorstSlowFrame {
    pub start_ns: u64,
    pub end_ns: u64,
    pub interval_ns: u64,
    pub class: SlowFrameClass,
    /// Start to first in-window submission.
    pub pre_submit_ns: Option<u64>,
    /// First in-window submission to flush.
    pub submit_to_flush_ns: Option<u64>,
    /// Fence retire offset from interval start, present
    /// only when the fence was observed inside the
    /// interval. Hint only; see `FlushIntervalSample`.
    pub fence_retire_offset_ns: Option<u64>,
}

/// Slow-frame counts for one reporting window.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SlowFrameReport {
    pub budget_ns: u64,
    pub burst_ceiling_ns: u64,
    /// Over-budget, under-ceiling intervals counted.
    pub slow_count: u64,
    pub mostly_pre_submit: u64,
    pub mostly_submit_to_flush: u64,
    /// Counted intervals with no in-window submission.
    pub unattributed: u64,
    /// Intervals excluded at or above the burst ceiling.
    pub burst_excluded: u64,
    pub worst: Option<WorstSlowFrame>,
}

impl SlowFrameReport {
    /// One-line log form. Unknown stages render as `-`,
    /// never as zero, so a missing submission or fence
    /// cannot be read as an instant stage.
    pub fn report_line(&self) -> String {
        fn us(value: Option<u64>) -> String {
            match value {
                Some(ns) => (ns / 1_000).to_string(),
                None => "-".to_string(),
            }
        }
        let worst = self.worst;
        format!(
            "frame-slow: budget_us={} slow={} pre={} after={} \
             unattributed={} burst_excluded={} worst_us={} \
             worst_pre_us={} worst_after_us={} \
             worst_fence_us={} class={}",
            self.budget_ns / 1_000,
            self.slow_count,
            self.mostly_pre_submit,
            self.mostly_submit_to_flush,
            self.unattributed,
            self.burst_excluded,
            us(worst.map(|w| w.interval_ns)),
            us(worst.and_then(|w| w.pre_submit_ns)),
            us(worst.and_then(|w| w.submit_to_flush_ns)),
            us(worst.and_then(|w| w.fence_retire_offset_ns)),
            worst.map(|w| w.class.as_str()).unwrap_or("-"),
        )
    }
}

/// Slow-frame attribution for one reporting window.
///
/// Feed every guest flush interval with
/// `record_flush_interval`; read `report` (or
/// `take_report`, which also resets) once per window.
/// Intervals over the budget and under the burst ceiling
/// are classified by where the first in-window submission
/// falls; the longest such interval is retained split
/// pre-submit vs submit-to-flush.
#[derive(Clone, Copy, Debug)]
pub struct SlowFrameTracker {
    budget_ns: u64,
    burst_ceiling_ns: u64,
    slow_count: u64,
    mostly_pre_submit: u64,
    mostly_submit_to_flush: u64,
    unattributed: u64,
    burst_excluded: u64,
    worst: Option<WorstSlowFrame>,
}

impl Default for SlowFrameTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl SlowFrameTracker {
    pub fn new() -> Self {
        Self::with_limits(SLOW_FRAME_BUDGET_NS, SLOW_FRAME_BURST_CEILING_NS)
    }

    /// Custom budget/ceiling (e.g. a panel-rate budget).
    /// A zero budget or a ceiling at or under the budget
    /// falls back to the defaults, so the slow band is
    /// never empty by misconfiguration.
    pub fn with_limits(budget_ns: u64, burst_ceiling_ns: u64) -> Self {
        let (budget_ns, burst_ceiling_ns) = if budget_ns == 0 || burst_ceiling_ns <= budget_ns {
            (SLOW_FRAME_BUDGET_NS, SLOW_FRAME_BURST_CEILING_NS)
        } else {
            (budget_ns, burst_ceiling_ns)
        };
        Self {
            budget_ns,
            burst_ceiling_ns,
            slow_count: 0,
            mostly_pre_submit: 0,
            mostly_submit_to_flush: 0,
            unattributed: 0,
            burst_excluded: 0,
            worst: None,
        }
    }

    pub fn budget_ns(&self) -> u64 {
        self.budget_ns
    }

    pub fn burst_ceiling_ns(&self) -> u64 {
        self.burst_ceiling_ns
    }

    /// Attribute one flush interval. Under-budget and
    /// burst-ceiling intervals are not counted as slow;
    /// the burst exclusion itself is counted so a window
    /// full of stalls is visible in the report.
    pub fn record_flush_interval(&mut self, sample: FlushIntervalSample) -> SlowFrameOutcome {
        if sample.end_ns <= sample.start_ns {
            return SlowFrameOutcome::Invalid;
        }
        let interval_ns = sample.end_ns - sample.start_ns;
        if interval_ns <= self.budget_ns {
            return SlowFrameOutcome::UnderBudget;
        }
        if interval_ns >= self.burst_ceiling_ns {
            self.burst_excluded += 1;
            return SlowFrameOutcome::BurstExcluded;
        }
        // Only a submission inside the window splits it;
        // one before the start or after the flush belongs
        // to another interval and leaves this unattributed.
        let in_window_submit = sample
            .first_submit_ns
            .filter(|submit| *submit >= sample.start_ns && *submit <= sample.end_ns);
        let (class, pre_submit_ns, submit_to_flush_ns) = match in_window_submit {
            Some(submit) => {
                let pre = submit - sample.start_ns;
                let after = sample.end_ns - submit;
                let class = if pre >= after {
                    SlowFrameClass::MostlyPreSubmit
                } else {
                    SlowFrameClass::MostlySubmitToFlush
                };
                (class, Some(pre), Some(after))
            }
            None => (SlowFrameClass::NoInWindowSubmit, None, None),
        };
        self.slow_count += 1;
        match class {
            SlowFrameClass::MostlyPreSubmit => self.mostly_pre_submit += 1,
            SlowFrameClass::MostlySubmitToFlush => self.mostly_submit_to_flush += 1,
            SlowFrameClass::NoInWindowSubmit => self.unattributed += 1,
        }
        // Retain the single worst interval; on a tie the
        // earlier one stays, so the report is stable.
        let is_worst = self
            .worst
            .map(|worst| interval_ns > worst.interval_ns)
            .unwrap_or(true);
        if is_worst {
            self.worst = Some(WorstSlowFrame {
                start_ns: sample.start_ns,
                end_ns: sample.end_ns,
                interval_ns,
                class,
                pre_submit_ns,
                submit_to_flush_ns,
                fence_retire_offset_ns: sample
                    .fence_retire_ns
                    .filter(|fence| *fence >= sample.start_ns && *fence <= sample.end_ns)
                    .map(|fence| fence - sample.start_ns),
            });
        }
        SlowFrameOutcome::Classified(class)
    }

    pub fn report(&self) -> SlowFrameReport {
        SlowFrameReport {
            budget_ns: self.budget_ns,
            burst_ceiling_ns: self.burst_ceiling_ns,
            slow_count: self.slow_count,
            mostly_pre_submit: self.mostly_pre_submit,
            mostly_submit_to_flush: self.mostly_submit_to_flush,
            unattributed: self.unattributed,
            burst_excluded: self.burst_excluded,
            worst: self.worst,
        }
    }

    /// Start a fresh reporting window. Budget and ceiling
    /// are configuration, not window state, and survive.
    pub fn reset_window(&mut self) {
        self.slow_count = 0;
        self.mostly_pre_submit = 0;
        self.mostly_submit_to_flush = 0;
        self.unattributed = 0;
        self.burst_excluded = 0;
        self.worst = None;
    }

    /// Report the current window and reset it.
    pub fn take_report(&mut self) -> SlowFrameReport {
        let report = self.report();
        self.reset_window();
        report
    }
}

pub struct FramePacer {
    mode: PacerMode,
    period_ns: u64,
    anchor_ns: u64,
    last_fire_ns: Option<u64>,
    next_seq: u64,
    /// Newest unconsumed commit (CommitVsync mode).
    pending: Option<Commit>,
    /// FIFO of unconsumed commits (LegacyGrid mode).
    queue: VecDeque<Commit>,
    presented_seq: u64,
    presented_count: u64,
    dropped: u64,
    fires_ns: VecDeque<u64>,
    latencies: VecDeque<FrameLatency>,
    last_link_fire_ns: Option<u64>,
    link_fires_skipped: u64,
    /// Grid tick index the last on-grid link fire
    /// accounted for; the next on-grid fire advances by
    /// the index difference, carrying dropped ticks.
    last_link_tick_index: Option<u64>,
    /// Cumulative grid ticks accounted by link fires.
    link_tick_count: u64,
    slow_frames: SlowFrameTracker,
    scroll: ScrollPacing,
    pace_gate: PaceGate,
    stop_detector: StopDetector,
    guest_millihz: u32,
    screen_millihz: u32,
    /// Last touch-commit instant: bounds the post-touch
    /// present window (see `touch_window_active`).
    last_touch_ns: Option<u64>,
    /// Presents begun since the last touch commit. The
    /// post-touch window guarantees a minimum count, not
    /// just a wall-clock span (see `touch_window_active`).
    presents_since_touch: u64,
}

/// Minimum presents the post-touch window guarantees,
/// however slow each render is. Each touch-window frame
/// advances guest time by the real elapsed time since
/// the previous present, floored at 32 ms (see
/// `render_frame`), so even at the floor 18 presents
/// span 576 ms of guest time, past the 0.47 s SwiftUI
/// Button press animation, and the guest gets run loop
/// turns across the whole animation even when one
/// render takes hundreds of wall milliseconds.
pub const TOUCH_WINDOW_MIN_PRESENTS: u64 = 18;

impl FramePacer {
    pub fn new(mode: PacerMode, anchor_ns: u64) -> Self {
        Self {
            mode,
            period_ns: DEFAULT_PERIOD_NS,
            anchor_ns,
            last_fire_ns: None,
            next_seq: 0,
            pending: None,
            queue: VecDeque::new(),
            presented_seq: 0,
            presented_count: 0,
            dropped: 0,
            fires_ns: VecDeque::new(),
            latencies: VecDeque::new(),
            last_link_fire_ns: None,
            link_fires_skipped: 0,
            last_link_tick_index: None,
            link_tick_count: 0,
            slow_frames: SlowFrameTracker::new(),
            scroll: ScrollPacing::default(),
            pace_gate: PaceGate::new(),
            stop_detector: StopDetector::new(),
            guest_millihz: 60_000,
            screen_millihz: 60_000,
            last_touch_ns: None,
            presents_since_touch: 0,
        }
    }

    pub fn mode(&self) -> PacerMode {
        self.mode
    }

    /// Switch pacing mode and reset all pacing state:
    /// counters, fire history, and latencies describe the
    /// current mode only, so a comparison run starts clean
    /// (commits posted before the switch must not leak
    /// into the new mode's dropped count).
    pub fn set_mode(&mut self, mode: PacerMode) {
        self.mode = mode;
        self.pending = None;
        self.queue.clear();
        self.last_fire_ns = None;
        self.next_seq = 0;
        self.presented_seq = 0;
        self.presented_count = 0;
        self.dropped = 0;
        self.fires_ns.clear();
        self.latencies.clear();
        self.last_link_fire_ns = None;
        self.link_fires_skipped = 0;
        self.slow_frames.reset_window();
        self.last_link_tick_index = None;
        self.link_tick_count = 0;
        self.scroll.stop();
        self.pace_gate.stop();
        self.stop_detector.reset();
        self.last_touch_ns = None;
        self.presents_since_touch = 0;
    }

    pub fn period_ns(&self) -> u64 {
        self.period_ns
    }

    pub fn set_period_ns(&mut self, period_ns: u64) {
        if period_ns > 0 && period_ns != self.period_ns {
            self.period_ns = period_ns;
            // A new period redefines the grid, so the
            // last tick index is in the old grid's
            // numbering. The count stands (it numbers
            // ticks already delivered); the next on-grid
            // fire rebases on the new grid and advances
            // by one.
            self.last_link_tick_index = None;
        }
    }

    /// Record a guest commit. Returns its sequence number.
    /// In CommitVsync mode a commit that overwrites an
    /// unconsumed one counts as dropped (coalesced away);
    /// the newest commit always wins.
    pub fn post_commit(&mut self, now_ns: u64, touch_ns: Option<u64>) -> u64 {
        if touch_ns.is_some() {
            self.last_touch_ns = touch_ns;
            self.presents_since_touch = 0;
        }
        self.next_seq += 1;
        let commit = Commit {
            seq: self.next_seq,
            commit_ns: now_ns,
            touch_ns,
        };
        match self.mode {
            PacerMode::CommitVsync => {
                // A touch commit overwritten by the layer
                // mutations its own handler posted keeps
                // its touch origin on the surviving commit,
                // so touch-to-frame still measures from the
                // touch that caused the frame.
                let mut commit = commit;
                if commit.touch_ns.is_none() {
                    if let Some(old) = &self.pending {
                        commit.touch_ns = old.touch_ns;
                    }
                }
                if self.pending.replace(commit).is_some() {
                    self.dropped += 1;
                }
            }
            PacerMode::LegacyGrid => {
                self.queue.push_back(commit);
            }
        }
        commit.seq
    }

    /// True for one second after a touch commit. A touch
    /// starts guest animations (SwiftUI Button press
    /// opacity, 0.47 s) whose updates arrive through run
    /// loop turns, not layer commits or display links:
    /// with no pending commit and no active link the
    /// presenter went Idle after the touch frame and the
    /// animation froze mid-state (v0.241.0 tester:
    /// Increment label dropped from the display list,
    /// layout slot intact, never restored). On hardware
    /// the run loop keeps turning while such an
    /// animation runs; presenting on the grid for this
    /// bounded window gives the guest those turns. The
    /// window is one second, past the longest standard
    /// press animation, and polls outside it stay Idle.
    ///
    /// The wall-clock bound alone is not enough: on a
    /// slow translator one render takes hundreds of
    /// milliseconds, so the one-second window produced
    /// only two post-touch presents in the v0.244.0
    /// tester (four in v0.243.0, where the label
    /// survived), the press animation never got turns
    /// across its span, and the Increment label view
    /// removed at the first post-tap layout was never
    /// reinserted. The window therefore also stays
    /// active until `TOUCH_WINDOW_MIN_PRESENTS` presents
    /// have begun since the touch, however long they
    /// take in wall time; guest time advances per
    /// presented frame, so the animation still completes
    /// in guest time. Polls outside both bounds stay
    /// Idle.
    pub fn touch_window_active(&self, now_ns: u64) -> bool {
        self.last_touch_ns.is_some_and(|touch| {
            now_ns.saturating_sub(touch) < 1_000_000_000
                || self.presents_since_touch < TOUCH_WINDOW_MIN_PRESENTS
        })
    }

    fn has_pending(&self) -> bool {
        match self.mode {
            PacerMode::CommitVsync => self.pending.is_some(),
            PacerMode::LegacyGrid => !self.queue.is_empty(),
        }
    }

    /// Index of the latest grid tick at or before `t`
    /// (tick k falls at `anchor + k * period`). Times
    /// before the anchor report tick 0.
    pub fn grid_tick_index(&self, t: u64) -> u64 {
        t.saturating_sub(self.anchor_ns) / self.period_ns
    }

    /// Grid time of tick `index`.
    pub fn grid_tick_stamp_ns(&self, index: u64) -> u64 {
        self.anchor_ns
            .saturating_add(index.saturating_mul(self.period_ns))
    }

    /// Smallest grid time strictly after `t`.
    pub fn next_grid_after(&self, t: u64) -> u64 {
        if t < self.anchor_ns {
            return self.anchor_ns;
        }
        let elapsed = t - self.anchor_ns;
        self.anchor_ns + (elapsed / self.period_ns + 1) * self.period_ns
    }

    fn spacing_ok(&self, t: u64) -> bool {
        match self.last_fire_ns {
            None => true,
            Some(last) => t >= last.saturating_add(MIN_FIRE_SPACING_NS),
        }
    }

    /// Earliest grid time at or after `t` that also
    /// respects the 8 ms fire spacing.
    fn grid_at_or_after(&self, t: u64) -> u64 {
        let mut candidate = if t <= self.anchor_ns {
            self.anchor_ns
        } else {
            let elapsed = t - self.anchor_ns;
            let k = elapsed.div_ceil(self.period_ns);
            self.anchor_ns + k * self.period_ns
        };
        if let Some(last) = self.last_fire_ns {
            let earliest = last.saturating_add(MIN_FIRE_SPACING_NS);
            if candidate < earliest {
                candidate = self.next_grid_after(earliest.saturating_sub(1));
            }
        }
        candidate
    }

    /// Decide at poll time `now_ns`. `links_active` says
    /// an unpaused guest display link is registered: link
    /// callbacks are guest work driven by vsync itself,
    /// so a grid fire is due each period even with no
    /// commit pending.
    pub fn decide(&self, now_ns: u64, links_active: bool) -> Decision {
        match self.mode {
            PacerMode::LegacyGrid => self.decide_legacy(now_ns, links_active),
            PacerMode::CommitVsync => self.decide_commit_vsync(now_ns, links_active),
        }
    }

    /// Link-only fire decision: one present per grid
    /// tick, fired at the first poll at or after the
    /// tick. The v0.242.0 form waited for
    /// `next_grid_after(now)`, which is always in the
    /// future at poll time and recomputed further out
    /// at every vsync poll, so a link-only present
    /// never fired: the post-touch window
    /// (`touch_window_active`) produced no guest run
    /// loop turns, the SwiftUI Button press animation
    /// froze after the touch frame, and the Increment
    /// label view removed at the first post-tap layout
    /// was never reinserted (tester 51490002104:
    /// HOSTINGCALL layouts only at taps, none in the
    /// 3 s after). Fire for the latest tick at or
    /// before `now_ns` unless a present already fired
    /// at or after that tick.
    fn link_only_decision(&self, now_ns: u64) -> Decision {
        let tick = self.grid_tick_stamp_ns(self.grid_tick_index(now_ns));
        if tick > now_ns {
            return Decision::WaitUntil(tick);
        }
        if let Some(last) = self.last_fire_ns {
            if last >= tick {
                return Decision::WaitUntil(self.next_grid_after(now_ns));
            }
            if !self.spacing_ok(now_ns) {
                return Decision::WaitUntil(
                    last.saturating_add(MIN_FIRE_SPACING_NS),
                );
            }
        }
        Decision::FireNow
    }

    fn decide_legacy(&self, now_ns: u64, links_active: bool) -> Decision {
        if !self.has_pending() && !links_active {
            return Decision::Idle;
        }
        if self.queue.is_empty() {
            return self.link_only_decision(now_ns);
        }
        // Present at the first grid tick after the oldest
        // queued commit, at most one present per grid
        // period: a free-running timer fires once per
        // tick however deep the queue is.
        let mut due = match self.queue.front() {
            Some(oldest) => self.next_grid_after(oldest.commit_ns),
            None => self.next_grid_after(now_ns),
        };
        if let Some(last) = self.last_fire_ns {
            if due <= last {
                due = self.next_grid_after(last);
            }
        }
        if now_ns >= due {
            Decision::FireNow
        } else {
            Decision::WaitUntil(due)
        }
    }

    fn decide_commit_vsync(&self, now_ns: u64, links_active: bool) -> Decision {
        if !self.has_pending() && !links_active {
            return Decision::Idle;
        }
        let next_grid = self.next_grid_after(now_ns);
        if self.has_pending() {
            // Drag/flick pace hold: at matched high
            // rates the newest commit may wait out the
            // pace window (one refresh dragging, half
            // after a flick) instead of early-firing.
            // The commit stays pending, never discarded.
            if let Some(until) = self.pace_gate.holding_until(now_ns) {
                return Decision::WaitUntil(until);
            }
            // Early fire: the commit should not wait out
            // most of a refresh when spacing allows.
            if next_grid - now_ns > EARLY_FIRE_MIN_GAP_NS && self.spacing_ok(now_ns) {
                return Decision::FireNow;
            }
            // Otherwise present at the next grid tick that
            // respects spacing (the tick itself when the
            // commit lands within 2 ms of it).
            let at = self.grid_at_or_after(next_grid);
            if now_ns >= at {
                return Decision::FireNow;
            }
            return Decision::WaitUntil(at);
        }
        // Link-only: fire once per grid tick (see
        // `link_only_decision`).
        self.link_only_decision(now_ns)
    }

    /// Consume the commit to present at `now_ns` and
    /// record the fire. Returns the commit presented:
    /// the newest pending one (CommitVsync) or the oldest
    /// queued one (LegacyGrid). `None` when a link-only
    /// fire presents current state with no commit.
    ///
    /// `present_done_ns` is when the frame finishes
    /// rendering; latencies measure commit/touch to that
    /// instant.
    pub fn begin_present(&mut self, now_ns: u64, present_done_ns: u64) -> Option<Commit> {
        // Spacing is enforced by decide(); a direct
        // render_frame call is an explicit present by the
        // caller and records its fire as-is.
        self.last_fire_ns = Some(now_ns);
        if self.last_touch_ns.is_some() {
            self.presents_since_touch = self.presents_since_touch.saturating_add(1);
        }
        self.fires_ns.push_back(now_ns);
        if self.fires_ns.len() > HISTORY_CAP {
            self.fires_ns.pop_front();
        }
        let commit = match self.mode {
            PacerMode::CommitVsync => self.pending.take(),
            PacerMode::LegacyGrid => self.queue.pop_front(),
        };
        if let Some(commit) = commit {
            // Presenting satisfies any pace wait; the
            // next drag MOVE arms a fresh ticket.
            self.pace_gate.stop();
            self.presented_seq = commit.seq;
            self.presented_count += 1;
            self.latencies.push_back(FrameLatency {
                seq: commit.seq,
                commit_to_present_ns: present_done_ns.saturating_sub(commit.commit_ns),
                touch_to_frame_ns: commit
                    .touch_ns
                    .map(|touch| present_done_ns.saturating_sub(touch)),
            });
            if self.latencies.len() > HISTORY_CAP {
                self.latencies.pop_front();
            }
        }
        commit
    }

    /// Gate for guest display-link callbacks: links fire
    /// at most once per 8 ms, matching the vsync cap.
    /// Returns the fire to deliver at `now_ns`, or `None`
    /// when spacing suppresses it. Skipped fires are
    /// counted, not queued: the ticks they would have
    /// carried stay unaccounted until the next fire,
    /// whose advance includes them.
    ///
    /// The fire numbers grid ticks. When at least one
    /// new tick has passed since the last on-grid fire,
    /// this single fire advances by every tick passed
    /// (one on time, more after a stall) and stamps the
    /// latest grid tick, so stamp gap over count gap
    /// stays the mode's period. When no new tick has
    /// passed, this is a commit-vsync early fire: it
    /// advances by zero and stamps wall time, preserving
    /// the pre-existing early-fire behavior without
    /// inflating the tick count. The first fire of a
    /// grid (start, mode switch, period change) advances
    /// by one and stamps its grid tick.
    pub fn link_fire(&mut self, now_ns: u64) -> Option<LinkFire> {
        if self.mode == PacerMode::LegacyGrid {
            // Pre-slice behavior: every render ticks
            // links, stamped at wall time.
            self.last_link_fire_ns = Some(now_ns);
            self.link_tick_count += 1;
            return Some(LinkFire {
                tick_advance: 1,
                stamp_ns: now_ns,
                tick_index: self.grid_tick_index(now_ns),
                on_grid: false,
            });
        }
        let due = match self.last_link_fire_ns {
            None => true,
            Some(last) => now_ns >= last.saturating_add(MIN_FIRE_SPACING_NS),
        };
        if !due {
            self.link_fires_skipped += 1;
            return None;
        }
        self.last_link_fire_ns = Some(now_ns);
        let tick_index = self.grid_tick_index(now_ns);
        if now_ns < self.anchor_ns {
            // Before the grid starts there is no tick to
            // stamp; fire early at wall time and leave
            // the grid unbased.
            return Some(LinkFire {
                tick_advance: 0,
                stamp_ns: now_ns,
                tick_index,
                on_grid: false,
            });
        }
        match self.last_link_tick_index {
            None => {
                self.last_link_tick_index = Some(tick_index);
                self.link_tick_count += 1;
                Some(LinkFire {
                    tick_advance: 1,
                    stamp_ns: self.grid_tick_stamp_ns(tick_index),
                    tick_index,
                    on_grid: true,
                })
            }
            Some(last) if tick_index > last => {
                let advance = tick_index - last;
                self.last_link_tick_index = Some(tick_index);
                self.link_tick_count += advance;
                Some(LinkFire {
                    tick_advance: advance,
                    stamp_ns: self.grid_tick_stamp_ns(tick_index),
                    tick_index,
                    on_grid: true,
                })
            }
            // No new tick passed (early fire), or the
            // clock stepped back across a tick: stamp
            // wall time, advance nothing, and keep the
            // accounted tick where it stands.
            Some(_) => Some(LinkFire {
                tick_advance: 0,
                stamp_ns: now_ns,
                tick_index,
                on_grid: false,
            }),
        }
    }

    /// Boolean form of [`FramePacer::link_fire`] for
    /// callers that only need the spacing gate.
    pub fn link_fire_due(&mut self, now_ns: u64) -> bool {
        self.link_fire(now_ns).is_some()
    }

    /// Cumulative grid ticks accounted by link fires.
    /// Stands while no fire is asked for (display asleep
    /// or quiesced); a later fire carries the ticks
    /// passed in the meantime in its advance.
    pub fn link_tick_count(&self) -> u64 {
        self.link_tick_count
    }

    pub fn commit_seq(&self) -> u64 {
        self.next_seq
    }

    pub fn presented_seq(&self) -> u64 {
        self.presented_seq
    }

    pub fn presented_count(&self) -> u64 {
        self.presented_count
    }

    pub fn dropped(&self) -> u64 {
        self.dropped
    }

    pub fn link_fires_skipped(&self) -> u64 {
        self.link_fires_skipped
    }

    pub fn fires_ns(&self) -> Vec<u64> {
        self.fires_ns.iter().copied().collect()
    }

    pub fn latencies(&self) -> Vec<FrameLatency> {
        self.latencies.iter().copied().collect()
    }

    pub fn median_commit_latency_ns(&self) -> Option<u64> {
        median(self.latencies.iter().map(|l| l.commit_to_present_ns))
    }

    pub fn p95_commit_latency_ns(&self) -> Option<u64> {
        p95(self.latencies.iter().map(|l| l.commit_to_present_ns))
    }

    pub fn median_touch_latency_ns(&self) -> Option<u64> {
        median(self.latencies.iter().filter_map(|l| l.touch_to_frame_ns))
    }

    /// Guest/screen rates for drag/fling pacing, in
    /// millihertz. The wait only applies at matched
    /// high rates (see `drag_pacing::drag_wait_nanos`);
    /// grid period stays `set_period_ns`'s business.
    pub fn set_drag_rates(&mut self, guest_millihz: u32, screen_millihz: u32) {
        self.guest_millihz = guest_millihz;
        self.screen_millihz = screen_millihz;
    }

    pub fn scroll_state(&self) -> ScrollState {
        self.scroll.state()
    }

    /// Armed pace window, if any (ticket, original
    /// listener deadline, effective release).
    pub fn pace_window(&self) -> Option<PaceWindow> {
        self.pace_gate.window()
    }

    /// Pointer DOWN: a new gesture cancels any flick
    /// pace wait left from the previous one.
    pub fn on_touch_down(&mut self, x: f32, y: f32, now_ns: u64) {
        self.pace_gate.stop();
        self.scroll.on_down(x, y, now_ns);
    }

    /// Pointer MOVE. Once drag latches past slop, arm
    /// the drag pace wait; further MOVEs renew it
    /// under the same ticket and original listener
    /// deadline. Returns whether dragging is latched.
    pub fn on_touch_move(&mut self, x: f32, y: f32, now_ns: u64) -> bool {
        let dragging = self.scroll.on_move(x, y, now_ns);
        if dragging {
            let wait = drag_wait_nanos(self.guest_millihz, self.screen_millihz);
            let armed_drag = self
                .pace_gate
                .window()
                .map(|w| w.kind == PaceKind::Drag)
                .unwrap_or(false);
            if armed_drag {
                self.pace_gate.renew(now_ns, wait);
            } else {
                self.pace_gate.begin(PaceKind::Drag, now_ns, wait);
            }
        }
        dragging
    }

    /// Pointer UP. A fling arms the half-refresh flick
    /// wait as a new pace (cancelling the drag wait);
    /// a non-fling release is a stop and cancels the
    /// wait, releasing the held last frame at once.
    pub fn on_touch_up(&mut self, x: f32, y: f32, now_ns: u64) -> UpOutcome {
        let outcome = self.scroll.on_up(x, y, now_ns);
        if outcome.is_fling {
            let wait = flick_wait_nanos(self.guest_millihz, self.screen_millihz);
            self.pace_gate.begin(PaceKind::Flick, now_ns, wait);
        } else {
            self.pace_gate.stop();
        }
        outcome
    }

    /// Pointer cancelled: stop, releasing any held
    /// frame. The frame itself is never discarded.
    pub fn on_touch_cancel(&mut self) {
        self.scroll.on_cancel();
        self.pace_gate.stop();
    }

    /// Stop signal (scroll ended): cancel the pace
    /// wait and any flick state, releasing the held
    /// last frame for immediate presentation.
    pub fn stop_pacing(&mut self) {
        self.scroll.stop();
        self.pace_gate.stop();
    }

    /// Feed one refresh's presented-frame count. Two
    /// frames in one refresh followed by an empty
    /// refresh reads as a stop: pacing stops and any
    /// held frame is released. Returns true on stop.
    pub fn observe_refresh(&mut self, frames_presented: u64) -> bool {
        let stop = self.stop_detector.observe_refresh(frames_presented);
        if stop {
            self.stop_pacing();
        }
        stop
    }

    /// A commit carrying `ticket` arrived. Only the
    /// current pace ticket unblocks its wait; a late
    /// commit from a superseded transaction cannot
    /// unblock the newer one.
    pub fn pace_commit_unblocks(&mut self, ticket: u64) -> bool {
        self.pace_gate.commit_unblocks(ticket)
    }

    /// Attribute one guest flush interval (previous flush
    /// to this flush) against the slow-frame budget.
    /// Attribution only: it never changes a pacing
    /// decision. See `SlowFrameTracker`.
    pub fn record_flush_interval(&mut self, sample: FlushIntervalSample) -> SlowFrameOutcome {
        self.slow_frames.record_flush_interval(sample)
    }

    pub fn slow_frame_report(&self) -> SlowFrameReport {
        self.slow_frames.report()
    }

    /// Report the current slow-frame window and reset it.
    pub fn take_slow_frame_report(&mut self) -> SlowFrameReport {
        self.slow_frames.take_report()
    }

    pub fn reset_slow_frame_window(&mut self) {
        self.slow_frames.reset_window();
    }
}

fn median(values: impl Iterator<Item = u64>) -> Option<u64> {
    let mut sorted: Vec<u64> = values.collect();
    if sorted.is_empty() {
        return None;
    }
    sorted.sort_unstable();
    Some(sorted[sorted.len() / 2])
}

fn p95(values: impl Iterator<Item = u64>) -> Option<u64> {
    let mut sorted: Vec<u64> = values.collect();
    if sorted.is_empty() {
        return None;
    }
    sorted.sort_unstable();
    let idx = ((sorted.len() as f64 * 0.95) as usize).min(sorted.len() - 1);
    Some(sorted[idx])
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: u64 = 1_000_000;

    #[test]
    fn grid_math() {
        let pacer = FramePacer::new(PacerMode::CommitVsync, 0);
        assert_eq!(pacer.next_grid_after(0), PERIOD);
        assert_eq!(pacer.next_grid_after(PERIOD - 1), PERIOD);
        assert_eq!(pacer.next_grid_after(PERIOD), 2 * PERIOD);
    }

    const PERIOD: u64 = DEFAULT_PERIOD_NS;

    #[test]
    fn early_fire_rule() {
        let mut pacer = FramePacer::new(PacerMode::CommitVsync, 0);
        // Commit 5 ms after a tick: next tick is ~11.7 ms
        // away (> 2 ms), spacing clear: fire now.
        pacer.post_commit(5 * MS, None);
        assert_eq!(pacer.decide(5 * MS, false), Decision::FireNow);
        // Commit 1 ms before a tick: wait for the tick.
        let mut pacer = FramePacer::new(PacerMode::CommitVsync, 0);
        pacer.post_commit(PERIOD - MS, None);
        assert_eq!(
            pacer.decide(PERIOD - MS, false),
            Decision::WaitUntil(PERIOD)
        );
        assert_eq!(pacer.decide(PERIOD, false), Decision::FireNow);
    }

    #[test]
    fn spacing_blocks_early_fire() {
        let mut pacer = FramePacer::new(PacerMode::CommitVsync, 0);
        pacer.post_commit(5 * MS, None);
        assert_eq!(pacer.decide(5 * MS, false), Decision::FireNow);
        pacer.begin_present(5 * MS, 7 * MS);
        // New commit 3 ms after the fire: spacing (8 ms)
        // blocks the early fire; present at the grid tick.
        pacer.post_commit(8 * MS, None);
        assert_eq!(pacer.decide(8 * MS, false), Decision::WaitUntil(PERIOD));
        assert_eq!(pacer.decide(PERIOD, false), Decision::FireNow);
    }

    #[test]
    fn coalescing_newest_wins() {
        let mut pacer = FramePacer::new(PacerMode::CommitVsync, 0);
        for i in 0..10u64 {
            pacer.post_commit(1_000 * MS + i * 100_000, None);
        }
        let presented = pacer.begin_present(1_001 * MS, 1_003 * MS).expect("commit");
        assert_eq!(presented.seq, 10);
        assert_eq!(pacer.dropped(), 9);
        assert_eq!(pacer.presented_seq(), 10);
    }

    #[test]
    fn legacy_fifo() {
        let mut pacer = FramePacer::new(PacerMode::LegacyGrid, 0);
        pacer.post_commit(5 * MS, None);
        pacer.post_commit(6 * MS, None);
        assert_eq!(pacer.decide(6 * MS, false), Decision::WaitUntil(PERIOD));
        assert_eq!(pacer.decide(PERIOD, false), Decision::FireNow);
        let first = pacer
            .begin_present(PERIOD, PERIOD + 2 * MS)
            .expect("commit");
        assert_eq!(first.seq, 1);
        assert_eq!(pacer.dropped(), 0);
    }

    #[test]
    fn idle_without_work() {
        let pacer = FramePacer::new(PacerMode::CommitVsync, 0);
        assert_eq!(pacer.decide(100 * MS, false), Decision::Idle);
        // Links active, no present yet: the latest grid
        // tick is unfired, so fire now.
        assert_eq!(pacer.decide(100 * MS, true), Decision::FireNow);
    }

    #[test]
    fn mode_switch_resets_stats() {
        let mut pacer = FramePacer::new(PacerMode::CommitVsync, 0);
        pacer.post_commit(MS, None);
        pacer.post_commit(2 * MS, None);
        assert_eq!(pacer.dropped(), 1);
        pacer.set_mode(PacerMode::LegacyGrid);
        assert_eq!(pacer.dropped(), 0);
        assert_eq!(pacer.commit_seq(), 0);
        assert_eq!(pacer.presented_count(), 0);
        assert!(pacer.fires_ns().is_empty());
        pacer.post_commit(3 * MS, None);
        pacer.post_commit(4 * MS, None);
        assert_eq!(pacer.dropped(), 0);
        assert_eq!(pacer.commit_seq(), 2);
    }

    #[test]
    fn link_gate_spacing() {
        let mut pacer = FramePacer::new(PacerMode::CommitVsync, 0);
        assert!(pacer.link_fire_due(0));
        assert!(!pacer.link_fire_due(4 * MS));
        assert!(pacer.link_fire_due(8 * MS));
        assert_eq!(pacer.link_fires_skipped(), 1);
    }

    // Synthetic-clock slow-frame probe. All timestamps are
    // plain monotonic ns fed by hand; no wall clock.
    fn flush(
        start_ns: u64,
        end_ns: u64,
        first_submit_ns: Option<u64>,
        fence_retire_ns: Option<u64>,
    ) -> FlushIntervalSample {
        FlushIntervalSample {
            start_ns,
            end_ns,
            first_submit_ns,
            fence_retire_ns,
        }
    }

    #[test]
    fn slow_frame_classification() {
        let mut tracker = SlowFrameTracker::new();
        assert_eq!(tracker.budget_ns(), 8_333_000);
        // 20 ms interval, submit at 15 ms: mostly pre.
        assert_eq!(
            tracker.record_flush_interval(flush(0, 20 * MS, Some(15 * MS), Some(18 * MS))),
            SlowFrameOutcome::Classified(SlowFrameClass::MostlyPreSubmit)
        );
        // 20 ms interval, submit at 3 ms: mostly after.
        assert_eq!(
            tracker.record_flush_interval(flush(20 * MS, 40 * MS, Some(23 * MS), None)),
            SlowFrameOutcome::Classified(SlowFrameClass::MostlySubmitToFlush)
        );
        // 12 ms interval, no submit observed: unattributed.
        assert_eq!(
            tracker.record_flush_interval(flush(40 * MS, 52 * MS, None, None)),
            SlowFrameOutcome::Classified(SlowFrameClass::NoInWindowSubmit)
        );
        // Submit outside the window does not split it.
        assert_eq!(
            tracker.record_flush_interval(flush(52 * MS, 64 * MS, Some(50 * MS), None)),
            SlowFrameOutcome::Classified(SlowFrameClass::NoInWindowSubmit)
        );
        let report = tracker.report();
        assert_eq!(report.slow_count, 4);
        assert_eq!(report.mostly_pre_submit, 1);
        assert_eq!(report.mostly_submit_to_flush, 1);
        assert_eq!(report.unattributed, 2);
        assert_eq!(report.burst_excluded, 0);
    }

    #[test]
    fn slow_frame_under_budget_and_burst_excluded() {
        let mut tracker = SlowFrameTracker::new();
        // At the budget exactly: not over it, ignored.
        assert_eq!(
            tracker.record_flush_interval(flush(0, SLOW_FRAME_BUDGET_NS, Some(MS), None)),
            SlowFrameOutcome::UnderBudget
        );
        // 8 ms: under the 8,333 us budget, ignored even
        // with a late submit.
        assert_eq!(
            tracker.record_flush_interval(flush(0, 8 * MS, Some(7 * MS), None)),
            SlowFrameOutcome::UnderBudget
        );
        // At the burst ceiling: a stall, excluded.
        assert_eq!(
            tracker.record_flush_interval(flush(
                0,
                SLOW_FRAME_BURST_CEILING_NS,
                Some(90 * MS),
                None
            )),
            SlowFrameOutcome::BurstExcluded
        );
        // Well past the ceiling: excluded, never the worst.
        assert_eq!(
            tracker.record_flush_interval(flush(0, 900 * MS, None, None)),
            SlowFrameOutcome::BurstExcluded
        );
        // Degenerate interval: invalid, not counted.
        assert_eq!(
            tracker.record_flush_interval(flush(10 * MS, 10 * MS, None, None)),
            SlowFrameOutcome::Invalid
        );
        let report = tracker.report();
        assert_eq!(report.slow_count, 0);
        assert_eq!(report.burst_excluded, 2);
        assert_eq!(report.worst, None);
        assert!(report.report_line().contains("worst_us=-"));
    }

    #[test]
    fn slow_frame_worst_retained_with_split() {
        let mut tracker = SlowFrameTracker::new();
        tracker.record_flush_interval(flush(0, 12 * MS, Some(9 * MS), None));
        // Worst so far: 30 ms, split 10 pre / 20 after,
        // fence retired 25 ms into the interval.
        tracker.record_flush_interval(flush(100 * MS, 130 * MS, Some(110 * MS), Some(125 * MS)));
        // Shorter slow interval must not displace it.
        tracker.record_flush_interval(flush(200 * MS, 215 * MS, Some(214 * MS), None));
        // A burst stall must not displace it either.
        tracker.record_flush_interval(flush(300 * MS, 800 * MS, None, None));
        let worst = tracker.report().worst.expect("worst retained");
        assert_eq!(worst.interval_ns, 30 * MS);
        assert_eq!(worst.class, SlowFrameClass::MostlySubmitToFlush);
        assert_eq!(worst.pre_submit_ns, Some(10 * MS));
        assert_eq!(worst.submit_to_flush_ns, Some(20 * MS));
        assert_eq!(worst.fence_retire_offset_ns, Some(25 * MS));
        let line = tracker.report().report_line();
        assert!(line.contains("budget_us=8333"), "{line}");
        assert!(line.contains("worst_us=30000"), "{line}");
        assert!(line.contains("worst_pre_us=10000"), "{line}");
        assert!(line.contains("worst_after_us=20000"), "{line}");
        assert!(line.contains("worst_fence_us=25000"), "{line}");
        assert!(line.contains("class=mostly-submit-to-flush"), "{line}");
    }

    #[test]
    fn slow_frame_missing_stages_unknown_not_zero() {
        let mut tracker = SlowFrameTracker::new();
        // Worst interval has neither submit nor fence.
        tracker.record_flush_interval(flush(0, 25 * MS, None, None));
        let worst = tracker.report().worst.expect("worst");
        assert_eq!(worst.class, SlowFrameClass::NoInWindowSubmit);
        assert_eq!(worst.pre_submit_ns, None);
        assert_eq!(worst.submit_to_flush_ns, None);
        assert_eq!(worst.fence_retire_offset_ns, None);
        let line = tracker.report().report_line();
        assert!(line.contains("worst_pre_us=-"), "{line}");
        assert!(line.contains("worst_after_us=-"), "{line}");
        assert!(line.contains("worst_fence_us=-"), "{line}");
        assert!(!line.contains("worst_pre_us=0"), "{line}");
        // A submit exactly at interval start is a measured
        // zero pre-submit stage, distinct from unknown.
        let mut tracker = SlowFrameTracker::new();
        tracker.record_flush_interval(flush(50 * MS, 70 * MS, Some(50 * MS), None));
        let worst = tracker.report().worst.expect("worst");
        assert_eq!(worst.pre_submit_ns, Some(0));
        assert_eq!(worst.submit_to_flush_ns, Some(20 * MS));
        assert!(tracker.report().report_line().contains("worst_pre_us=0"));
    }

    #[test]
    fn slow_frame_fence_outside_interval_ignored() {
        let mut tracker = SlowFrameTracker::new();
        // Fence retired before the interval started.
        tracker.record_flush_interval(flush(100 * MS, 120 * MS, Some(105 * MS), Some(90 * MS)));
        let worst = tracker.report().worst.expect("worst");
        assert_eq!(worst.fence_retire_offset_ns, None);
        // Fence retired after the flush: also ignored, and
        // this longer interval becomes the worst.
        tracker.record_flush_interval(flush(200 * MS, 230 * MS, Some(210 * MS), Some(240 * MS)));
        let worst = tracker.report().worst.expect("worst");
        assert_eq!(worst.interval_ns, 30 * MS);
        assert_eq!(worst.fence_retire_offset_ns, None);
        assert!(tracker.report().report_line().contains("worst_fence_us=-"));
    }

    #[test]
    fn slow_frame_window_reset() {
        let mut tracker = SlowFrameTracker::new();
        tracker.record_flush_interval(flush(0, 20 * MS, Some(15 * MS), None));
        tracker.record_flush_interval(flush(0, 500 * MS, None, None));
        let report = tracker.take_report();
        assert_eq!(report.slow_count, 1);
        assert_eq!(report.burst_excluded, 1);
        assert!(report.worst.is_some());
        // Window is empty after taking the report; budget
        // and ceiling survive the reset.
        let empty = tracker.report();
        assert_eq!(empty.slow_count, 0);
        assert_eq!(empty.mostly_pre_submit, 0);
        assert_eq!(empty.burst_excluded, 0);
        assert_eq!(empty.worst, None);
        assert_eq!(empty.budget_ns, SLOW_FRAME_BUDGET_NS);
        assert_eq!(empty.burst_ceiling_ns, SLOW_FRAME_BURST_CEILING_NS);
        // New samples count into the fresh window only.
        tracker.record_flush_interval(flush(0, 10 * MS, None, None));
        assert_eq!(tracker.report().slow_count, 1);
        assert_eq!(tracker.report().unattributed, 1);
        tracker.reset_window();
        assert_eq!(tracker.report().slow_count, 0);
        assert_eq!(tracker.report().worst, None);
    }

    #[test]
    fn slow_frame_wired_into_pacer() {
        let mut pacer = FramePacer::new(PacerMode::CommitVsync, 0);
        assert_eq!(
            pacer.record_flush_interval(flush(0, 20 * MS, Some(16 * MS), None)),
            SlowFrameOutcome::Classified(SlowFrameClass::MostlyPreSubmit)
        );
        assert_eq!(pacer.slow_frame_report().slow_count, 1);
        // Pacing decisions are untouched by attribution.
        pacer.post_commit(5 * MS, None);
        assert_eq!(pacer.decide(5 * MS, false), Decision::FireNow);
        // Mode switch resets the window with the other stats.
        pacer.set_mode(PacerMode::LegacyGrid);
        assert_eq!(pacer.slow_frame_report().slow_count, 0);
        assert_eq!(pacer.slow_frame_report().worst, None);
        pacer.record_flush_interval(flush(0, 20 * MS, None, None));
        let report = pacer.take_slow_frame_report();
        assert_eq!(report.unattributed, 1);
        assert_eq!(pacer.slow_frame_report().slow_count, 0);
    }

    #[test]
    fn link_fire_numbers_grid_ticks() {
        let mut pacer = FramePacer::new(PacerMode::CommitVsync, 0);
        // First fire bases the grid: advance one, stamp
        // the tick at or before the ask.
        let fire = pacer.link_fire(PERIOD).expect("fire");
        assert_eq!(fire.tick_advance, 1);
        assert_eq!(fire.stamp_ns, PERIOD);
        assert!(fire.on_grid);
        // On time, one period later: advance one.
        let fire = pacer.link_fire(2 * PERIOD).expect("fire");
        assert_eq!(fire.tick_advance, 1);
        assert_eq!(fire.stamp_ns, 2 * PERIOD);
        // Asked 3.5 periods after the last stamp: one
        // fire, count moves by the 3 ticks passed,
        // stamped on the latest grid tick, not wall time.
        let asked = 2 * PERIOD + 3 * PERIOD + PERIOD / 2;
        let fire = pacer.link_fire(asked).expect("fire");
        assert_eq!(fire.tick_advance, 3);
        assert_eq!(fire.stamp_ns, 5 * PERIOD);
        assert!(fire.on_grid);
        assert_eq!(pacer.link_tick_count(), 5);
        // Period from stamp gap over count gap is the
        // mode's, stall included.
        assert_eq!((5 * PERIOD - 2 * PERIOD) / 3, PERIOD);
    }

    #[test]
    fn link_early_fire_advances_zero() {
        let mut pacer = FramePacer::new(PacerMode::CommitVsync, 0);
        let fire = pacer.link_fire(PERIOD).expect("fire");
        assert_eq!(fire.tick_advance, 1);
        // Commit-vsync early fire 8 ms later, before the
        // next tick: wall stamp, no tick accounted.
        let early_at = PERIOD + 8 * MS;
        let fire = pacer.link_fire(early_at).expect("fire");
        assert_eq!(fire.tick_advance, 0);
        assert_eq!(fire.stamp_ns, early_at);
        assert!(!fire.on_grid);
        assert_eq!(pacer.link_tick_count(), 1);
        // The next grid fire still advances by exactly
        // the one tick passed since the accounted tick.
        let fire = pacer.link_fire(2 * PERIOD).expect("fire");
        assert_eq!(fire.tick_advance, 1);
        assert_eq!(fire.stamp_ns, 2 * PERIOD);
        assert_eq!(pacer.link_tick_count(), 2);
    }

    #[test]
    fn link_fire_legacy_stamps_wall_time() {
        let mut pacer = FramePacer::new(PacerMode::LegacyGrid, 0);
        let fire = pacer.link_fire(5 * MS).expect("fire");
        assert_eq!(fire.tick_advance, 1);
        assert_eq!(fire.stamp_ns, 5 * MS);
        assert!(!fire.on_grid);
        // No spacing gate in legacy mode.
        assert!(pacer.link_fire(6 * MS).is_some());
    }

    #[test]
    fn link_period_change_rebases_grid() {
        let mut pacer = FramePacer::new(PacerMode::CommitVsync, 0);
        assert_eq!(pacer.link_fire(PERIOD).expect("fire").tick_advance, 1);
        pacer.set_period_ns(PERIOD / 2);
        // First fire on the new grid advances by one and
        // stamps a new-grid tick; the count stands.
        let at = PERIOD + PERIOD / 2;
        let fire = pacer.link_fire(at).expect("fire");
        assert_eq!(fire.tick_advance, 1);
        assert_eq!(fire.stamp_ns, 3 * (PERIOD / 2));
        assert_eq!(pacer.link_tick_count(), 2);
    }

    fn drag_pacer(guest_millihz: u32, screen_millihz: u32) -> FramePacer {
        let mut pacer = FramePacer::new(PacerMode::CommitVsync, 0);
        pacer.set_period_ns(crate::drag_pacing::refresh_period_ns(screen_millihz));
        pacer.set_drag_rates(guest_millihz, screen_millihz);
        pacer
    }

    #[test]
    fn drag_hold_matched_120_waits_one_refresh() {
        let mut pacer = drag_pacer(120_000, 120_000);
        pacer.on_touch_down(0.0, 0.0, 0);
        assert!(pacer.on_touch_move(100.0, 0.0, MS));
        pacer.post_commit(MS, Some(MS));
        assert_eq!(
            pacer.decide(MS, false),
            Decision::WaitUntil(MS + 8_333_333)
        );
        assert_eq!(
            pacer.decide(MS + 8_333_332, false),
            Decision::WaitUntil(MS + 8_333_333)
        );
        assert_eq!(pacer.decide(MS + 8_333_333, false), Decision::FireNow);
        let presented = pacer
            .begin_present(MS + 8_333_333, MS + 9 * MS)
            .expect("held frame presents");
        assert_eq!(presented.seq, 1);
    }

    #[test]
    fn drag_hold_unmatched_and_60hz_wait_zero() {
        let mut pacer = drag_pacer(144_000, 120_000);
        pacer.on_touch_down(0.0, 0.0, 0);
        assert!(pacer.on_touch_move(100.0, 0.0, MS));
        pacer.post_commit(MS, None);
        assert_eq!(pacer.decide(MS, false), Decision::FireNow);
        let mut pacer = drag_pacer(60_000, 60_000);
        pacer.on_touch_down(0.0, 0.0, 0);
        assert!(pacer.on_touch_move(100.0, 0.0, MS));
        pacer.post_commit(MS, None);
        assert_eq!(pacer.decide(MS, false), Decision::FireNow);
    }

    #[test]
    fn drag_renewal_keeps_ticket_deadline_and_last_frame() {
        let mut pacer = drag_pacer(120_000, 120_000);
        pacer.on_touch_down(0.0, 0.0, 0);
        pacer.on_touch_move(100.0, 0.0, MS);
        let armed = pacer.pace_window().expect("armed");
        pacer.post_commit(MS, None);
        pacer.on_touch_move(150.0, 0.0, 5 * MS);
        pacer.post_commit(5 * MS, None);
        pacer.on_touch_move(200.0, 0.0, 9 * MS);
        let last = pacer.post_commit(9 * MS, None);
        let renewed = pacer.pace_window().expect("window");
        assert_eq!(renewed.ticket, armed.ticket);
        assert_eq!(renewed.listener_deadline_ns, armed.listener_deadline_ns);
        assert_eq!(renewed.renewals, 2);
        assert_eq!(pacer.decide(9 * MS + 400_000, false), Decision::FireNow);
        let presented = pacer
            .begin_present(9 * MS + 400_000, 11 * MS)
            .expect("last frame");
        assert_eq!(presented.seq, last);
        assert_eq!(pacer.dropped(), 2);
    }

    #[test]
    fn stop_cancels_hold_and_releases_last_frame() {
        let mut pacer = drag_pacer(120_000, 120_000);
        pacer.on_touch_down(0.0, 0.0, 0);
        pacer.on_touch_move(100.0, 0.0, MS);
        let seq = pacer.post_commit(MS, None);
        assert_eq!(
            pacer.decide(MS, false),
            Decision::WaitUntil(MS + 8_333_333)
        );
        let up = pacer.on_touch_up(100.0, 0.0, 100 * MS);
        assert!(!up.is_fling);
        assert_eq!(pacer.decide(2 * MS, false), Decision::FireNow);
        let presented = pacer.begin_present(2 * MS, 3 * MS).expect("last frame");
        assert_eq!(presented.seq, seq);
    }

    #[test]
    fn flick_waits_half_refresh() {
        let mut pacer = drag_pacer(120_000, 120_000);
        pacer.on_touch_down(0.0, 0.0, 0);
        pacer.on_touch_move(100.0, 0.0, 10 * MS);
        let up = pacer.on_touch_up(100.0, 0.0, 20 * MS);
        assert!(up.is_fling, "{up:?}");
        assert_eq!(pacer.scroll_state(), ScrollState::Flinging);
        pacer.post_commit(20 * MS, None);
        assert_eq!(
            pacer.decide(20 * MS, false),
            Decision::WaitUntil(20 * MS + 4_166_666)
        );
        // Hold expired; the commit is within 2 ms of
        // the next grid tick, so it presents there.
        assert_eq!(
            pacer.decide(20 * MS + 4_166_666, false),
            Decision::WaitUntil(24_999_999)
        );
        assert_eq!(pacer.decide(24_999_999, false), Decision::FireNow);
        assert!(!pacer.observe_refresh(2));
        assert!(pacer.observe_refresh(0));
        assert_eq!(pacer.scroll_state(), ScrollState::Idle);
    }
    #[test]
    fn touch_window_bounds_post_touch_presents() {
        let mut pacer = FramePacer::new(PacerMode::CommitVsync, 0);
        assert!(!pacer.touch_window_active(0));
        pacer.post_commit(100 * MS, None);
        assert!(!pacer.touch_window_active(100 * MS));
        pacer.post_commit(200 * MS, Some(200 * MS));
        assert!(pacer.touch_window_active(200 * MS));
        assert!(pacer.touch_window_active(200 * MS + 999 * MS));
        // Past one second the window stays active until
        // the guaranteed post-touch presents have begun.
        assert!(pacer.touch_window_active(200 * MS + 1_000 * MS));
        for k in 0..TOUCH_WINDOW_MIN_PRESENTS {
            pacer.begin_present(200 * MS + (1_000 + k) * MS, 200 * MS + (1_000 + k) * MS);
        }
        assert!(!pacer.touch_window_active(200 * MS + 2_000 * MS));
    }

    #[test]
    fn slow_renders_still_get_post_touch_presents() {
        // v0.244.0 regression: each render took hundreds
        // of wall milliseconds, the one-second touch
        // window yielded only two post-touch presents,
        // and the SwiftUI Increment label removed at the
        // first post-tap layout was never reinserted.
        // Polls 400 ms apart (one slow render each) must
        // keep firing link-only until the guaranteed
        // present count is reached, then go Idle.
        for mode in [PacerMode::CommitVsync, PacerMode::LegacyGrid] {
            let mut pacer = FramePacer::new(mode, 0);
            pacer.post_commit(0, Some(0));
            // Consume the touch commit itself at the
            // first grid tick; the render then takes
            // 400 ms of wall time.
            assert_eq!(pacer.decide(PERIOD, true), Decision::FireNow, "mode {mode:?}");
            pacer.begin_present(PERIOD, PERIOD + 400 * MS);
            let mut presents = 1u64;
            let mut now = PERIOD + 400 * MS;
            while pacer.touch_window_active(now) {
                assert_eq!(
                    pacer.decide(now, true),
                    Decision::FireNow,
                    "mode {mode:?} present {presents} at {now} ns"
                );
                pacer.begin_present(now, now + 400 * MS);
                presents += 1;
                now += 400 * MS;
                assert!(presents <= TOUCH_WINDOW_MIN_PRESENTS + 1);
            }
            assert_eq!(presents, TOUCH_WINDOW_MIN_PRESENTS, "mode {mode:?}");
            assert!(now > 1_000 * MS, "window outlasted the wall bound");
            assert_eq!(pacer.decide(now, false), Decision::Idle, "mode {mode:?}");
        }
    }

    #[test]
    fn link_only_polls_fire_once_per_grid_tick() {
        // v0.242.0 regression: vsync polls offset from
        // the pacer grid never fired link-only, so the
        // post-touch window gave the guest no run loop
        // turns. Poll at a fixed offset inside each
        // period; every poll must fire exactly once.
        for mode in [PacerMode::CommitVsync, PacerMode::LegacyGrid] {
            let mut pacer = FramePacer::new(mode, 0);
            let offset = PERIOD / 3;
            for k in 1..=10u64 {
                let now = k * PERIOD + offset;
                assert_eq!(
                    pacer.decide(now, true),
                    Decision::FireNow,
                    "mode {mode:?} tick {k}"
                );
                pacer.begin_present(now, now);
                // Same tick again: already fired, wait.
                assert_eq!(
                    pacer.decide(now + MS, true),
                    Decision::WaitUntil(pacer.next_grid_after(now + MS)),
                    "mode {mode:?} tick {k} repeat"
                );
            }
            // No links, no commit: idle again.
            assert_eq!(pacer.decide(20 * PERIOD, false), Decision::Idle);
        }
    }
}
