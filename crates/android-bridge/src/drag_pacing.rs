//! Drag/fling frame pacing policy.
//!
//! Semantics from iDroid a4bb2f8 (#1600), oracle only
//! (GPL-3.0; this is own code): two frames presented in
//! one refresh followed by an empty refresh reads as a
//! stop. During a drag at matched high rates (guest at
//! or above 90 Hz, screen within 1 Hz of the guest) a
//! commit may wait one full refresh before presenting;
//! after a flick it may wait half a refresh. The
//! compositor FIFO stays off: commits keep coalescing
//! to the newest one in `frame_pacer`, this module only
//! decides how long the newest commit may be held.
//!
//! Drag latches once travel passes touch slop and stays
//! latched across a reversal back through the start
//! point. A fling needs the last MOVE within 40 ms of
//! UP (stopped-pointer timeout), speed at or above the
//! minimum, and travel past slop. Each MOVE renews the
//! pace window but keeps the previous frame ticket and
//! the listener's original deadline, so renewal cannot
//! push the wait past that deadline. Stop, or a new
//! pace, cancels the current wait; a late commit
//! carrying a stale ticket cannot unblock a newer
//! transaction; the last frame is never discarded —
//! cancelling or expiring a wait only releases the
//! held commit, it does not drop it.
//!
//! Policy only, clock-agnostic: callers pass monotonic
//! nanoseconds and pointer coordinates (points or
//! pixels, consistently with the configured slop and
//! minimum fling speed). Launcher touch wiring (feeding
//! real DOWN/MOVE/UP and the guest/screen rates in, and
//! calling `observe_refresh` per refresh) is owed;
//! `FramePacer` already consumes this policy in its
//! decision path once fed.

use std::collections::VecDeque;

/// Stopped-pointer timeout: the last MOVE must land
/// within this of UP for the release to count as a
/// fling. A finger that stopped before lifting does
/// not fling, however fast it was moving earlier.
pub const STOPPED_POINTER_TIMEOUT_NS: u64 = 40_000_000;
/// Matched-rate wait applies only at high guest rates.
pub const MATCHED_RATE_MIN_GUEST_MILLIHZ: u32 = 90_000;
/// Screen counts as matched within this of the guest.
pub const MATCHED_RATE_TOLERANCE_MILLIHZ: u32 = 1_000;
/// Default touch slop, in caller coordinate units.
pub const DEFAULT_TOUCH_SLOP: f32 = 10.0;
/// Default minimum fling speed, units per second.
pub const DEFAULT_MIN_FLING_SPEED: f32 = 50.0;
/// Velocity is measured over samples this recent
/// before the last MOVE, so an early fast segment
/// cannot carry a later slow release.
const VELOCITY_WINDOW_NS: u64 = 100_000_000;

/// Refresh period for a rate in millihertz, rounded to
/// the nearest nanosecond. Zero rate, zero period.
pub fn refresh_period_ns(millihz: u32) -> u64 {
    if millihz == 0 {
        return 0;
    }
    (1_000_000_000_000u64 + (millihz as u64) / 2) / millihz as u64
}

/// True when the matched-rate wait applies: guest at
/// or above 90 Hz and screen within 1 Hz of the guest.
/// Unmatched rates (a 144 Hz guest on a 120 Hz screen)
/// and low rates (60 Hz) never wait: holding a commit
/// there only adds latency the panel cannot repay.
pub fn rates_matched(guest_millihz: u32, screen_millihz: u32) -> bool {
    guest_millihz >= MATCHED_RATE_MIN_GUEST_MILLIHZ
        && guest_millihz.abs_diff(screen_millihz) <= MATCHED_RATE_TOLERANCE_MILLIHZ
}

/// How long a commit may wait during a drag: one full
/// screen refresh at matched high rates, else zero.
pub fn drag_wait_nanos(guest_millihz: u32, screen_millihz: u32) -> u64 {
    if rates_matched(guest_millihz, screen_millihz) {
        refresh_period_ns(screen_millihz)
    } else {
        0
    }
}

/// How long a commit may wait after a flick: half a
/// screen refresh at matched high rates, else zero.
pub fn flick_wait_nanos(guest_millihz: u32, screen_millihz: u32) -> u64 {
    drag_wait_nanos(guest_millihz, screen_millihz) / 2
}

/// Which pace a wait belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaceKind {
    Drag,
    Flick,
}

impl PaceKind {
    /// Wait for this pace at the given rates.
    pub fn wait_nanos(self, guest_millihz: u32, screen_millihz: u32) -> u64 {
        match self {
            PaceKind::Drag => drag_wait_nanos(guest_millihz, screen_millihz),
            PaceKind::Flick => flick_wait_nanos(guest_millihz, screen_millihz),
        }
    }
}

/// Scroll thresholds. Coordinates and speed use the
/// caller's units throughout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollConfig {
    pub touch_slop: f32,
    pub min_fling_speed: f32,
}

impl Default for ScrollConfig {
    fn default() -> Self {
        Self {
            touch_slop: DEFAULT_TOUCH_SLOP,
            min_fling_speed: DEFAULT_MIN_FLING_SPEED,
        }
    }
}

/// Pointer/scroll state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScrollState {
    Idle,
    /// Finger down, travel not yet past slop.
    Down,
    /// Drag latched (travel passed slop at some point).
    Dragging,
    /// Finger up with a fling; flick pacing until stop.
    Flinging,
}

/// Outcome of a pointer UP.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UpOutcome {
    pub was_dragging: bool,
    pub is_fling: bool,
    /// Speed at release, units per second, measured
    /// over the recent MOVE samples. Zero when there
    /// are not two usable samples.
    pub speed: f32,
    /// Farthest travel from DOWN, in caller units.
    pub max_travel: f32,
    /// UP minus last MOVE, when a MOVE was seen.
    pub since_last_move_ns: Option<u64>,
}

#[derive(Clone, Copy, Debug)]
struct Sample {
    ns: u64,
    x: f32,
    y: f32,
}

/// Down/move/up scroll state: slop latch, reversal
/// persistence, stopped-pointer fling rule.
#[derive(Clone, Debug)]
pub struct ScrollPacing {
    config: ScrollConfig,
    state: ScrollState,
    down_x: f32,
    down_y: f32,
    max_travel: f32,
    last_move_ns: Option<u64>,
    samples: VecDeque<Sample>,
}

impl Default for ScrollPacing {
    fn default() -> Self {
        Self::new(ScrollConfig::default())
    }
}

impl ScrollPacing {
    pub fn new(config: ScrollConfig) -> Self {
        Self {
            config,
            state: ScrollState::Idle,
            down_x: 0.0,
            down_y: 0.0,
            max_travel: 0.0,
            last_move_ns: None,
            samples: VecDeque::new(),
        }
    }

    pub fn state(&self) -> ScrollState {
        self.state
    }

    pub fn is_dragging(&self) -> bool {
        self.state == ScrollState::Dragging
    }

    pub fn is_flinging(&self) -> bool {
        self.state == ScrollState::Flinging
    }

    /// Pace currently in force, if any.
    pub fn pace_kind(&self) -> Option<PaceKind> {
        match self.state {
            ScrollState::Dragging => Some(PaceKind::Drag),
            ScrollState::Flinging => Some(PaceKind::Flick),
            ScrollState::Idle | ScrollState::Down => None,
        }
    }

    pub fn on_down(&mut self, x: f32, y: f32, now_ns: u64) {
        self.state = ScrollState::Down;
        self.down_x = x;
        self.down_y = y;
        self.max_travel = 0.0;
        self.last_move_ns = None;
        self.samples.clear();
        self.samples.push_back(Sample { ns: now_ns, x, y });
    }

    /// Record a MOVE. Returns true when dragging is
    /// latched after this move. The latch is one-way
    /// for the gesture: reversing back through (or
    /// past) the start point keeps it latched. MOVEs
    /// outside a gesture (no DOWN, or after a fling
    /// started) are ignored.
    pub fn on_move(&mut self, x: f32, y: f32, now_ns: u64) -> bool {
        if !matches!(self.state, ScrollState::Down | ScrollState::Dragging) {
            return self.is_dragging();
        }
        let travel = ((x - self.down_x).powi(2) + (y - self.down_y).powi(2)).sqrt();
        self.max_travel = self.max_travel.max(travel);
        if travel > self.config.touch_slop {
            self.state = ScrollState::Dragging;
        }
        self.last_move_ns = Some(now_ns);
        self.samples.push_back(Sample { ns: now_ns, x, y });
        while let Some(front) = self.samples.front() {
            if now_ns.saturating_sub(front.ns) > VELOCITY_WINDOW_NS && self.samples.len() > 1 {
                self.samples.pop_front();
            } else {
                break;
            }
        }
        self.is_dragging()
    }

    /// Release speed from the retained samples: oldest
    /// to newest displacement over elapsed time.
    fn release_speed(&self) -> f32 {
        let (Some(first), Some(last)) = (self.samples.front(), self.samples.back()) else {
            return 0.0;
        };
        if last.ns <= first.ns {
            return 0.0;
        }
        let dist = ((last.x - first.x).powi(2) + (last.y - first.y).powi(2)).sqrt();
        dist * 1_000_000_000.0 / (last.ns - first.ns) as f32
    }

    /// Record an UP and judge the fling: latched drag,
    /// last MOVE within the stopped-pointer timeout,
    /// speed at or above the minimum, travel past slop.
    /// A fling enters `Flinging` (flick pacing until
    /// `stop`); anything else returns to idle.
    pub fn on_up(&mut self, _x: f32, _y: f32, now_ns: u64) -> UpOutcome {
        let was_dragging = self.is_dragging();
        let speed = self.release_speed();
        let since_last_move_ns = self.last_move_ns.map(|last| now_ns.saturating_sub(last));
        let is_fling = was_dragging
            && self.max_travel > self.config.touch_slop
            && since_last_move_ns
                .map(|since| since <= STOPPED_POINTER_TIMEOUT_NS)
                .unwrap_or(false)
            && speed >= self.config.min_fling_speed;
        self.state = if is_fling {
            ScrollState::Flinging
        } else {
            ScrollState::Idle
        };
        self.samples.clear();
        self.last_move_ns = None;
        UpOutcome {
            was_dragging,
            is_fling,
            speed,
            max_travel: self.max_travel,
            since_last_move_ns,
        }
    }

    /// Pointer cancelled: no fling, back to idle.
    pub fn on_cancel(&mut self) {
        self.state = ScrollState::Idle;
        self.samples.clear();
        self.last_move_ns = None;
    }

    /// End any flick (or gesture) pacing: the stop
    /// signal. Idempotent.
    pub fn stop(&mut self) {
        self.on_cancel();
    }
}

/// One armed pace wait. The ticket identifies the frame
/// transaction the wait belongs to; the listener
/// deadline is fixed when the wait is armed and
/// renewal never moves it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaceWindow {
    pub ticket: u64,
    pub kind: PaceKind,
    /// Original listener deadline; renewal keeps it.
    pub listener_deadline_ns: u64,
    /// Effective release instant: never past the
    /// listener deadline, never moves backwards.
    pub wait_until_ns: u64,
    pub renewals: u64,
    pub last_renew_ns: Option<u64>,
}

/// Pace-window bookkeeping: arm, renew, cancel, and
/// ticket-checked unblocking.
#[derive(Clone, Copy, Debug, Default)]
pub struct PaceGate {
    next_ticket: u64,
    window: Option<PaceWindow>,
}

impl PaceGate {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn window(&self) -> Option<PaceWindow> {
        self.window
    }

    /// Arm a new pace wait. A new pace cancels any
    /// current wait: the old ticket goes stale and its
    /// commits can no longer unblock anything. A zero
    /// wait arms nothing (and still cancels the old
    /// wait). Returns the new ticket, if armed.
    pub fn begin(&mut self, kind: PaceKind, now_ns: u64, wait_ns: u64) -> Option<u64> {
        self.window = None;
        if wait_ns == 0 {
            return None;
        }
        self.next_ticket += 1;
        let deadline = now_ns.saturating_add(wait_ns);
        self.window = Some(PaceWindow {
            ticket: self.next_ticket,
            kind,
            listener_deadline_ns: deadline,
            wait_until_ns: deadline,
            renewals: 0,
            last_renew_ns: None,
        });
        Some(self.next_ticket)
    }

    /// Renew the current wait (each MOVE during a
    /// drag). Keeps the previous frame ticket and the
    /// listener's original deadline; the effective
    /// release stays capped at that deadline, so a
    /// stream of MOVEs cannot starve the held frame.
    /// Returns false when no wait is armed (caller may
    /// `begin` instead).
    pub fn renew(&mut self, now_ns: u64, _wait_ns: u64) -> bool {
        match &mut self.window {
            Some(window) => {
                window.renewals += 1;
                window.last_renew_ns = Some(now_ns);
                // wait_until_ns already sits at the
                // deadline cap; renewal reaffirms the
                // window without extending past it.
                window.wait_until_ns = window.wait_until_ns.min(window.listener_deadline_ns);
                true
            }
            None => false,
        }
    }

    /// Stop: cancel the current wait, releasing any
    /// held frame for immediate presentation. Returns
    /// the cancelled ticket, if any. Never discards
    /// the held frame itself; that lives with the
    /// presenter.
    pub fn stop(&mut self) -> Option<u64> {
        self.window.take().map(|w| w.ticket)
    }

    /// A commit for `ticket` arrived: unblock only
    /// when it carries the current ticket. A late
    /// commit from a cancelled or superseded
    /// transaction returns false and leaves the newer
    /// wait untouched.
    pub fn commit_unblocks(&mut self, ticket: u64) -> bool {
        match self.window {
            Some(window) if window.ticket == ticket => {
                self.window = None;
                true
            }
            _ => false,
        }
    }

    /// Release instant if a wait is still holding at
    /// `now_ns`. An expired window holds nothing; it
    /// stays recorded until presented/stopped so its
    /// ticket remains the current one.
    pub fn holding_until(&self, now_ns: u64) -> Option<u64> {
        self.window
            .filter(|w| now_ns < w.wait_until_ns)
            .map(|w| w.wait_until_ns)
    }

    pub fn is_holding(&self, now_ns: u64) -> bool {
        self.holding_until(now_ns).is_some()
    }
}

/// Stop detector: two frames in one refresh followed
/// by an empty refresh reads as a stop. Feed one call
/// per refresh with how many frames presented in it;
/// returns true on the empty refresh that completes
/// the pattern. Any other sequence (single frames,
/// empty refreshes without a preceding double, doubles
/// back to back) is not a stop.
#[derive(Clone, Copy, Debug, Default)]
pub struct StopDetector {
    previous_frames: Option<u64>,
}

impl StopDetector {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn observe_refresh(&mut self, frames_presented: u64) -> bool {
        let stop = self.previous_frames.map(|p| p >= 2).unwrap_or(false) && frames_presented == 0;
        self.previous_frames = Some(frames_presented);
        stop
    }

    pub fn reset(&mut self) {
        self.previous_frames = None;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: u64 = 1_000_000;

    #[test]
    fn slop_latch_and_reversal() {
        let mut scroll = ScrollPacing::default();
        scroll.on_down(100.0, 100.0, 0);
        // Within slop (exactly at it included): no latch.
        assert!(!scroll.on_move(105.0, 100.0, MS));
        assert!(!scroll.on_move(110.0, 100.0, 2 * MS));
        assert_eq!(scroll.state(), ScrollState::Down);
        // Past slop: latched.
        assert!(scroll.on_move(111.0, 100.0, 3 * MS));
        // Reversal back through the start point, and
        // inside slop on the other side: stays latched.
        assert!(scroll.on_move(100.0, 100.0, 4 * MS));
        assert!(scroll.on_move(95.0, 100.0, 5 * MS));
        assert_eq!(scroll.state(), ScrollState::Dragging);
        assert_eq!(scroll.pace_kind(), Some(PaceKind::Drag));
    }

    #[test]
    fn fling_stopped_pointer_boundary() {
        // Fast drag, UP exactly 40 ms after last MOVE.
        let mut scroll = ScrollPacing::default();
        scroll.on_down(0.0, 0.0, 0);
        scroll.on_move(100.0, 0.0, 10 * MS);
        let up = scroll.on_up(100.0, 0.0, 50 * MS);
        assert_eq!(up.since_last_move_ns, Some(40 * MS));
        assert!(up.is_fling, "{up:?}");
        assert_eq!(scroll.state(), ScrollState::Flinging);

        // One nanosecond later: stopped pointer, no fling.
        let mut scroll = ScrollPacing::default();
        scroll.on_down(0.0, 0.0, 0);
        scroll.on_move(100.0, 0.0, 10 * MS);
        let up = scroll.on_up(100.0, 0.0, 50 * MS + 1);
        assert!(!up.is_fling, "{up:?}");
        assert_eq!(scroll.state(), ScrollState::Idle);
    }

    #[test]
    fn fling_needs_speed_and_travel() {
        // Latched but slow: 11 units over 90 ms of
        // samples is ~122/s... use a slower creep:
        // 11 units over the full 100 ms window edge.
        let mut scroll = ScrollPacing::new(ScrollConfig {
            touch_slop: 10.0,
            min_fling_speed: 500.0,
        });
        scroll.on_down(0.0, 0.0, 0);
        scroll.on_move(11.0, 0.0, 90 * MS);
        let up = scroll.on_up(11.0, 0.0, 95 * MS);
        assert!(up.was_dragging);
        assert!(!up.is_fling, "slow release: {up:?}");

        // Fast but never past slop: no fling.
        let mut scroll = ScrollPacing::default();
        scroll.on_down(0.0, 0.0, 0);
        scroll.on_move(9.0, 0.0, MS);
        let up = scroll.on_up(9.0, 0.0, 2 * MS);
        assert!(!up.was_dragging);
        assert!(!up.is_fling, "{up:?}");
    }

    #[test]
    fn matched_rate_wait_rule() {
        // 120/120: one full refresh.
        assert_eq!(drag_wait_nanos(120_000, 120_000), 8_333_333);
        assert_eq!(flick_wait_nanos(120_000, 120_000), 4_166_666);
        // Within 1 Hz at high rate still matched.
        assert_eq!(
            drag_wait_nanos(120_000, 119_500),
            refresh_period_ns(119_500)
        );
        assert!(rates_matched(90_000, 90_000));
        // 144 guest on 120 screen: unmatched, no wait.
        assert_eq!(drag_wait_nanos(144_000, 120_000), 0);
        assert_eq!(flick_wait_nanos(144_000, 120_000), 0);
        // 60 Hz matched but low: no wait.
        assert_eq!(drag_wait_nanos(60_000, 60_000), 0);
        // Just under the high-rate floor: no wait.
        assert_eq!(drag_wait_nanos(89_999, 89_999), 0);
        // Just outside tolerance: no wait.
        assert_eq!(drag_wait_nanos(120_000, 118_999), 0);
    }

    #[test]
    fn renewal_keeps_ticket_and_deadline() {
        let mut gate = PaceGate::new();
        let ticket = gate.begin(PaceKind::Drag, MS, 8_333_333).expect("armed");
        let armed = gate.window().expect("window");
        assert_eq!(armed.listener_deadline_ns, MS + 8_333_333);
        // MOVEs renew: same ticket, same deadline,
        // release never pushed past the deadline.
        assert!(gate.renew(5 * MS, 8_333_333));
        assert!(gate.renew(9 * MS, 8_333_333));
        let renewed = gate.window().expect("window");
        assert_eq!(renewed.ticket, ticket);
        assert_eq!(renewed.listener_deadline_ns, armed.listener_deadline_ns);
        assert_eq!(renewed.wait_until_ns, armed.wait_until_ns);
        assert_eq!(renewed.renewals, 2);
        assert_eq!(renewed.last_renew_ns, Some(9 * MS));
        assert_eq!(gate.holding_until(9 * MS), Some(MS + 8_333_333));
        // At the deadline the hold expires.
        assert_eq!(gate.holding_until(MS + 8_333_333), None);
    }

    #[test]
    fn stop_and_new_pace_cancel_wait() {
        let mut gate = PaceGate::new();
        let first = gate.begin(PaceKind::Drag, 0, 8 * MS).expect("armed");
        assert!(gate.is_holding(MS));
        // Stop cancels: nothing holds afterwards.
        assert_eq!(gate.stop(), Some(first));
        assert!(!gate.is_holding(MS));
        assert_eq!(gate.stop(), None);
        // New pace cancels the previous wait and mints
        // a fresh ticket/deadline.
        let second = gate.begin(PaceKind::Drag, 10 * MS, 8 * MS).expect("armed");
        let third = gate.begin(PaceKind::Flick, 12 * MS, 4 * MS).expect("armed");
        assert!(third > second);
        assert_eq!(gate.window().expect("window").kind, PaceKind::Flick);
        assert_eq!(gate.holding_until(13 * MS), Some(16 * MS));
        // A zero-wait pace arms nothing and cancels.
        assert_eq!(gate.begin(PaceKind::Drag, 13 * MS, 0), None);
        assert!(!gate.is_holding(13 * MS));
    }

    #[test]
    fn late_commit_cannot_unblock_newer() {
        let mut gate = PaceGate::new();
        let stale = gate.begin(PaceKind::Drag, 0, 8 * MS).expect("armed");
        let current = gate.begin(PaceKind::Drag, 2 * MS, 8 * MS).expect("armed");
        // Late commit for the superseded transaction:
        // newer wait untouched.
        assert!(!gate.commit_unblocks(stale));
        assert!(gate.is_holding(3 * MS));
        assert_eq!(gate.window().expect("window").ticket, current);
        // The current ticket unblocks.
        assert!(gate.commit_unblocks(current));
        assert!(!gate.is_holding(3 * MS));
    }

    #[test]
    fn double_frame_then_empty_refresh_is_stop() {
        let mut detector = StopDetector::new();
        assert!(!detector.observe_refresh(1));
        assert!(!detector.observe_refresh(0)); // single, then empty: no
        assert!(!detector.observe_refresh(2));
        assert!(detector.observe_refresh(0)); // double, then empty: stop
                                              // Pattern does not repeat off the empty refresh.
        assert!(!detector.observe_refresh(0));
        // Doubles back to back are not a stop.
        assert!(!detector.observe_refresh(3));
        assert!(!detector.observe_refresh(2));
        assert!(detector.observe_refresh(0));
    }
}
