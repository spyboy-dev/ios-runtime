//! Touch injection: Android touch events become UIResponder
//! touches on the hit-tested view.
//!
//! A down hit-tests the window's view tree and begins the touch
//! on the frontmost view. Moves go to the same view. An up ends
//! the touch and presses the button when the finger lifts on the
//! same view it went down on; lifting elsewhere cancels the tap,
//! as in UIKit.

use coreanimation::{DragStep, DragTracker};
use coregraphics::CGPoint;
use uikit::{UIKitError, UIKitRuntime, ViewId, WindowId};

/// Cycling identity allocator for injected touches.
///
/// Guest-visible touch identities (the UITouch handle written
/// at object addr+8, and the object slot keyed by it) cycle
/// through 1..=31 instead of climbing without bound. Some
/// guests key tap handling on a small identity and silently
/// ignore identities >= 64, so an unbounded counter makes
/// every tap after the 63rd dead; cycling keeps every tap in
/// the accepted range and bounds the UITouch object slots to
/// 31. A live identity is never handed out again: allocation
/// scans forward from the cycle cursor, skipping live ids.
///
/// Overflow, named honestly: if all 31 primary ids are live
/// at once (far past any real multitouch count), allocation
/// extends into a secondary 32..=63 cycle, still below the
/// >= 64 dead zone. Only with all 63 live does it extend to
/// 64 and beyond, preferring a distinct identity over
/// colliding with a live touch.
#[derive(Debug)]
pub struct TouchIdentityAllocator {
    /// Next primary candidate, always in 1..=31.
    cursor: u64,
    /// Next secondary candidate, always in 32..=63.
    overflow_cursor: u64,
    live: std::collections::HashSet<u64>,
}

impl Default for TouchIdentityAllocator {
    fn default() -> Self {
        Self::new()
    }
}

impl TouchIdentityAllocator {
    /// Primary identities cycle through 1..=PRIMARY_MAX.
    pub const PRIMARY_MAX: u64 = 31;
    /// Secondary (overflow) identities cycle through
    /// PRIMARY_MAX+1..=SECONDARY_MAX.
    pub const SECONDARY_MAX: u64 = 63;

    pub fn new() -> Self {
        Self {
            cursor: 1,
            overflow_cursor: Self::PRIMARY_MAX + 1,
            live: std::collections::HashSet::new(),
        }
    }

    /// Allocate an identity for a beginning touch. The id is
    /// live until `release`; no live id is ever returned.
    pub fn alloc(&mut self) -> u64 {
        for step in 0..Self::PRIMARY_MAX {
            let id = (self.cursor - 1 + step) % Self::PRIMARY_MAX + 1;
            if self.live.insert(id) {
                self.cursor = id % Self::PRIMARY_MAX + 1;
                return id;
            }
        }
        let secondary = Self::SECONDARY_MAX - Self::PRIMARY_MAX;
        for step in 0..secondary {
            let id = Self::PRIMARY_MAX
                + 1
                + (self.overflow_cursor - Self::PRIMARY_MAX - 1 + step) % secondary;
            if self.live.insert(id) {
                self.overflow_cursor = Self::PRIMARY_MAX + 1 + (id - Self::PRIMARY_MAX) % secondary;
                return id;
            }
        }
        let mut id = Self::SECONDARY_MAX + 1;
        while !self.live.insert(id) {
            id += 1;
        }
        id
    }

    /// End a touch's claim on its identity, making it
    /// reusable by a later cycle. Releasing an id that is
    /// not live is a no-op.
    pub fn release(&mut self, id: u64) {
        self.live.remove(&id);
    }

    pub fn is_live(&self, id: u64) -> bool {
        self.live.contains(&id)
    }

    pub fn live_count(&self) -> usize {
        self.live.len()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TouchPhase {
    Down,
    Move,
    Up,
    Cancel,
}

#[derive(Debug, Default)]
pub struct TouchInjector {
    down_view: Option<ViewId>,
    /// Drag step state machine: a move counts as a drag
    /// step only while a touch is down (SwiftOpenUI
    /// PR #397). A move delivered without an active
    /// touch-down steps nothing.
    drag: DragTracker,
    last_drag_step: Option<DragStep>,
}

impl TouchInjector {
    pub const fn new() -> Self {
        Self {
            down_view: None,
            drag: DragTracker::new(),
            last_drag_step: None,
        }
    }

    /// Drag steps delivered in the current touch session.
    pub fn drag_steps(&self) -> usize {
        self.drag.steps()
    }

    /// The most recent drag step, if any.
    pub fn last_drag_step(&self) -> Option<DragStep> {
        self.last_drag_step
    }

    /// Inject one touch event at window coordinates `(x, y)`.
    /// Returns true when the event pressed a button.
    pub fn inject(
        &mut self,
        ui: &mut UIKitRuntime,
        window: WindowId,
        phase: TouchPhase,
        x: f32,
        y: f32,
    ) -> Result<bool, UIKitError> {
        match phase {
            TouchPhase::Down => {
                ui.root_view(window)?;
                // Hit-test the whole window hierarchy: a
                // presented sheet is a window subview sibling
                // of the root view, not inside it.
                let hit = ui.hit_test(ViewId(window.0), CGPoint::new(x, y));
                match hit {
                    Some(view) => {
                        ui.touches_began(view)?;
                        self.down_view = Some(view);
                        self.drag.on_down(CGPoint::new(x, y));
                        self.last_drag_step = None;
                    }
                    None => {
                        self.down_view = None;
                    }
                }
                Ok(false)
            }
            TouchPhase::Move => {
                // A move counts only with an active
                // touch-down: buttonless moves (no down in
                // flight, e.g. after a recognizer takeover)
                // produce no drag step and no touchesMoved.
                let step = self
                    .drag
                    .on_move(CGPoint::new(x, y), self.down_view.is_some());
                if step.is_some() {
                    self.last_drag_step = step;
                    if let Some(view) = self.down_view {
                        ui.touches_moved(view)?;
                    }
                }
                Ok(false)
            }
            TouchPhase::Cancel => {
                self.drag.on_cancel();
                if let Some(view) = self.down_view.take() {
                    ui.touches_cancelled(view)?;
                }
                Ok(false)
            }
            TouchPhase::Up => {
                self.drag.on_up();
                let down = self.down_view.take();
                match down {
                    Some(view) => {
                        ui.touches_ended(view)?;
                        ui.root_view(window)?;
                        let up_hit = ui.hit_test(ViewId(window.0), CGPoint::new(x, y));
                        if up_hit == Some(view) {
                            if let Some(button) = ui.buttons.get(&view) {
                                if button.enabled {
                                    ui.press_button(view)?;
                                    return Ok(true);
                                }
                            }
                        }
                        Ok(false)
                    }
                    None => Ok(false),
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use coregraphics::{CGColor, CGRect};

    fn setup() -> (UIKitRuntime, WindowId, ViewId) {
        let mut ui = UIKitRuntime::new();
        let root = ui
            .create_view("UIView", CGRect::new(0.0, 0.0, 200.0, 200.0))
            .unwrap();
        ui.view_mut(root).unwrap().background_color = Some(CGColor::white());
        let button = ui
            .create_button(CGRect::new(10.0, 50.0, 80.0, 30.0), "Tap")
            .unwrap();
        ui.add_subview(root, button).unwrap();
        let vc = ui.create_controller("MainViewController");
        ui.controllers.get_mut(&vc).unwrap().load_view(root);
        let window = ui.create_window();
        ui.make_key_and_visible(window, vc).unwrap();
        (ui, window, button)
    }

    #[test]
    fn touch_identities_cycle_1_to_31_over_200_taps() {
        let mut ids = TouchIdentityAllocator::new();
        for tap in 0..200u64 {
            let id = ids.alloc();
            assert!((1..=31).contains(&id), "tap {tap} got id {id}");
            assert_eq!(id, tap % 31 + 1, "tap {tap} broke the cycle");
            ids.release(id);
        }
        assert_eq!(ids.live_count(), 0);
    }

    #[test]
    fn concurrent_touches_get_distinct_ids() {
        let mut ids = TouchIdentityAllocator::new();
        let live: Vec<u64> = (0..31).map(|_| ids.alloc()).collect();
        let mut sorted = live.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (1..=31).collect::<Vec<_>>());
        assert_eq!(ids.live_count(), 31);
    }

    #[test]
    fn freed_id_is_the_one_reused_when_pool_is_full() {
        let mut ids = TouchIdentityAllocator::new();
        let live: Vec<u64> = (0..31).map(|_| ids.alloc()).collect();
        ids.release(17);
        assert!(!ids.is_live(17));
        assert_eq!(ids.alloc(), 17);
        assert!(live.iter().all(|id| ids.is_live(*id)));
    }

    #[test]
    fn overflow_extends_below_64_then_beyond_only_when_exhausted() {
        let mut ids = TouchIdentityAllocator::new();
        let live: Vec<u64> = (0..63).map(|_| ids.alloc()).collect();
        let mut sorted = live.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (1..=63).collect::<Vec<_>>());
        // All 63 live: distinct identity wins over collision.
        assert_eq!(ids.alloc(), 64);
        // A freed secondary id is reused before extending.
        ids.release(40);
        assert_eq!(ids.alloc(), 40);
        ids.release(64);
        ids.release(40);
        assert_eq!(ids.alloc(), 40);
    }

    #[test]
    fn releasing_unknown_id_is_a_no_op() {
        let mut ids = TouchIdentityAllocator::new();
        let id = ids.alloc();
        ids.release(999);
        ids.release(id);
        ids.release(id);
        assert_eq!(ids.live_count(), 0);
    }

    #[test]
    fn tap_on_button_presses_it() {
        let (mut ui, window, button) = setup();
        let mut touch = TouchInjector::new();
        assert!(!touch
            .inject(&mut ui, window, TouchPhase::Down, 50.0, 65.0)
            .unwrap());
        assert!(!touch
            .inject(&mut ui, window, TouchPhase::Move, 51.0, 65.0)
            .unwrap());
        assert!(touch
            .inject(&mut ui, window, TouchPhase::Up, 50.0, 65.0)
            .unwrap());
        assert_eq!(ui.buttons[&button].tap_count, 1);
        assert_eq!(
            ui.touch_log,
            vec![
                format!("touchesBegan:view {}", button.0),
                format!("touchesMoved:view {}", button.0),
                format!("touchesEnded:view {}", button.0),
            ]
        );
    }

    #[test]
    fn tap_outside_button_presses_nothing() {
        let (mut ui, window, button) = setup();
        let mut touch = TouchInjector::new();
        assert!(!touch
            .inject(&mut ui, window, TouchPhase::Down, 150.0, 150.0)
            .unwrap());
        assert!(!touch
            .inject(&mut ui, window, TouchPhase::Up, 150.0, 150.0)
            .unwrap());
        assert_eq!(ui.buttons[&button].tap_count, 0);
    }

    #[test]
    fn lifting_off_the_button_cancels_the_tap() {
        let (mut ui, window, button) = setup();
        let mut touch = TouchInjector::new();
        touch
            .inject(&mut ui, window, TouchPhase::Down, 50.0, 65.0)
            .unwrap();
        assert!(!touch
            .inject(&mut ui, window, TouchPhase::Up, 150.0, 150.0)
            .unwrap());
        assert_eq!(ui.buttons[&button].tap_count, 0);
    }

    #[test]
    fn tap_on_label_presses_nothing() {
        // The label sits at (10,10,100,30) above the button in
        // the launcher window; a tap there must not press.
        let (mut ui, window, button) = setup();
        let label = ui
            .create_label(CGRect::new(10.0, 10.0, 100.0, 30.0), "TestApp", 17.0)
            .unwrap();
        let root = ui.root_view(window).unwrap();
        ui.add_subview(root, label).unwrap();
        let mut touch = TouchInjector::new();
        touch
            .inject(&mut ui, window, TouchPhase::Down, 50.0, 25.0)
            .unwrap();
        assert!(!touch
            .inject(&mut ui, window, TouchPhase::Up, 50.0, 25.0)
            .unwrap());
        assert_eq!(ui.buttons[&button].tap_count, 0);
    }

    #[test]
    fn down_outside_up_inside_presses_nothing() {
        let (mut ui, window, button) = setup();
        let mut touch = TouchInjector::new();
        touch
            .inject(&mut ui, window, TouchPhase::Down, 150.0, 150.0)
            .unwrap();
        assert!(!touch
            .inject(&mut ui, window, TouchPhase::Up, 50.0, 65.0)
            .unwrap());
        assert_eq!(ui.buttons[&button].tap_count, 0);
    }

    #[test]
    fn cancel_presses_nothing() {
        let (mut ui, window, button) = setup();
        let mut touch = TouchInjector::new();
        touch
            .inject(&mut ui, window, TouchPhase::Down, 50.0, 65.0)
            .unwrap();
        assert!(!touch
            .inject(&mut ui, window, TouchPhase::Cancel, 50.0, 65.0)
            .unwrap());
        assert_eq!(ui.buttons[&button].tap_count, 0);
        assert_eq!(
            ui.touch_log.last().map(String::as_str),
            Some(format!("touchesCancelled:view {}", button.0).as_str())
        );
    }

    #[test]
    fn touch_on_unknown_window_errors() {
        let (mut ui, _window, _button) = setup();
        let mut touch = TouchInjector::new();
        assert!(touch
            .inject(&mut ui, WindowId(999), TouchPhase::Down, 50.0, 65.0)
            .is_err());
    }

    #[test]
    fn disabled_button_does_not_press() {
        let (mut ui, window, button) = setup();
        ui.buttons.get_mut(&button).unwrap().enabled = false;
        let mut touch = TouchInjector::new();
        touch
            .inject(&mut ui, window, TouchPhase::Down, 50.0, 65.0)
            .unwrap();
        assert!(!touch
            .inject(&mut ui, window, TouchPhase::Up, 50.0, 65.0)
            .unwrap());
        assert_eq!(ui.buttons[&button].tap_count, 0);
    }
}
