//! Keep-screen-on policy behind `UIApplication.idleTimerDisabled`.
//!
//! The guest flag alone does not hold the host screen on. The
//! request the launcher applies as Android
//! `FLAG_KEEP_SCREEN_ON` is the conjunction of three facts:
//! the guest disabled the idle timer, the guest is in the
//! foreground, and the guest session has not exited.
//! Backgrounding or exiting clears the request regardless of
//! the guest flag; the flag itself is guest state and survives
//! a background/foreground round trip, so returning to the
//! foreground re-requests keep-screen-on without the guest
//! setting it again. Every transition is idempotent: repeated
//! sets, repeated backgrounding, and repeated exits change
//! nothing after the first.
//!
//! This is the state core only. The bridge exposes the
//! resulting request to the launcher, which owns the window
//! flag; see `ios_runtime_keep_screen_on` in android-bridge
//! and `MainActivity`'s flag policy.

/// Idle-timer state for one guest application session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdleTimerState {
    /// Guest `idleTimerDisabled` value.
    disabled: bool,
    /// The guest is foreground (active or inactive, not
    /// background). A fresh session starts foreground: the
    /// launcher only polls while its runner shows the guest.
    foreground: bool,
    /// The guest session ended. Terminal for this state: a
    /// new session gets a fresh `IdleTimerState`.
    exited: bool,
}

impl Default for IdleTimerState {
    fn default() -> Self {
        Self::new()
    }
}

impl IdleTimerState {
    pub fn new() -> Self {
        Self {
            disabled: false,
            foreground: true,
            exited: false,
        }
    }

    /// Guest `idleTimerDisabled` value, as
    /// `isIdleTimerDisabled` reports it. Backgrounding and
    /// exiting do not rewrite the guest's flag.
    pub fn is_disabled(&self) -> bool {
        self.disabled
    }

    /// Record a guest `setIdleTimerDisabled:` write.
    /// Idempotent: writing the current value is a no-op.
    pub fn set_disabled(&mut self, disabled: bool) {
        self.disabled = disabled;
    }

    /// Record the guest entering or leaving the background.
    /// Entering the background clears the keep-screen-on
    /// request regardless of the guest flag; returning to
    /// the foreground restores it if the flag is still set.
    /// Idempotent.
    pub fn set_foreground(&mut self, foreground: bool) {
        self.foreground = foreground;
    }

    pub fn is_foreground(&self) -> bool {
        self.foreground
    }

    /// Record guest exit. Clears the request regardless of
    /// the guest flag and cannot be undone on this state.
    /// Idempotent.
    pub fn exit(&mut self) {
        self.exited = true;
    }

    pub fn has_exited(&self) -> bool {
        self.exited
    }

    /// Whether the host screen must stay on for this guest:
    /// idle timer disabled, foreground, and not exited.
    pub fn keep_screen_on(&self) -> bool {
        self.disabled && self.foreground && !self.exited
    }
}

#[cfg(test)]
mod tests {
    use super::IdleTimerState;

    #[test]
    fn fresh_session_does_not_keep_screen_on() {
        let state = IdleTimerState::new();
        assert!(!state.is_disabled());
        assert!(!state.keep_screen_on());
    }

    #[test]
    fn disabling_idle_timer_requests_keep_screen_on() {
        let mut state = IdleTimerState::new();
        state.set_disabled(true);
        assert!(state.is_disabled());
        assert!(state.keep_screen_on());
    }

    #[test]
    fn reenabling_idle_timer_clears_request() {
        let mut state = IdleTimerState::new();
        state.set_disabled(true);
        state.set_disabled(false);
        assert!(!state.is_disabled());
        assert!(!state.keep_screen_on());
    }

    #[test]
    fn repeated_sets_are_idempotent() {
        let mut state = IdleTimerState::new();
        state.set_disabled(true);
        state.set_disabled(true);
        assert!(state.keep_screen_on());
        state.set_disabled(false);
        state.set_disabled(false);
        assert!(!state.keep_screen_on());
    }

    #[test]
    fn background_clears_request_regardless_of_flag() {
        let mut state = IdleTimerState::new();
        state.set_disabled(true);
        state.set_foreground(false);
        assert!(!state.keep_screen_on());
        // The guest flag itself is untouched.
        assert!(state.is_disabled());
        // Repeated backgrounding changes nothing.
        state.set_foreground(false);
        assert!(!state.keep_screen_on());
    }

    #[test]
    fn foreground_return_restores_request_without_reset() {
        let mut state = IdleTimerState::new();
        state.set_disabled(true);
        state.set_foreground(false);
        state.set_foreground(true);
        assert!(state.keep_screen_on());
    }

    #[test]
    fn background_without_flag_stays_clear_in_foreground() {
        let mut state = IdleTimerState::new();
        state.set_foreground(false);
        state.set_foreground(true);
        assert!(!state.keep_screen_on());
    }

    #[test]
    fn set_while_backgrounded_applies_on_foreground() {
        let mut state = IdleTimerState::new();
        state.set_foreground(false);
        state.set_disabled(true);
        assert!(!state.keep_screen_on());
        state.set_foreground(true);
        assert!(state.keep_screen_on());
    }

    #[test]
    fn clear_while_backgrounded_stays_clear_in_foreground() {
        let mut state = IdleTimerState::new();
        state.set_disabled(true);
        state.set_foreground(false);
        state.set_disabled(false);
        state.set_foreground(true);
        assert!(!state.keep_screen_on());
    }

    #[test]
    fn exit_clears_request_regardless_of_flag() {
        let mut state = IdleTimerState::new();
        state.set_disabled(true);
        state.exit();
        assert!(!state.keep_screen_on());
        assert!(state.is_disabled());
        // Exit is terminal and idempotent: foreground
        // transitions and repeated exits do not revive it.
        state.set_foreground(false);
        state.set_foreground(true);
        state.exit();
        assert!(!state.keep_screen_on());
    }

    /// Guest dispatch drives the same state the bridge
    /// polls: `setIdleTimerDisabled:` on the shared
    /// application, background via application state.
    #[test]
    fn guest_dispatch_drives_keep_screen_on() {
        use crate::{DispatchArg, DispatchValue, UIKitRuntime};
        let mut rt = UIKitRuntime::new();
        let app = match rt
            .dispatch_class("UIApplication", "sharedApplication", &[])
            .unwrap()
        {
            DispatchValue::Object(handle) => handle,
            other => panic!("sharedApplication returned {other:?}"),
        };
        assert!(!rt.wave2.app.keep_screen_on());

        for _ in 0..2 {
            rt.dispatch_value(
                "UIApplication",
                "setIdleTimerDisabled:",
                app,
                &[DispatchArg::Bool(true)],
            )
            .unwrap();
        }
        assert_eq!(
            rt.dispatch_value("UIApplication", "isIdleTimerDisabled", app, &[])
                .unwrap(),
            DispatchValue::Int(1)
        );
        assert!(rt.wave2.app.keep_screen_on());

        // Background clears the request; the guest flag and
        // its getter stay set, foreground restores it.
        rt.wave2.app.set_application_state(2);
        assert!(!rt.wave2.app.keep_screen_on());
        assert_eq!(
            rt.dispatch_value("UIApplication", "isIdleTimerDisabled", app, &[])
                .unwrap(),
            DispatchValue::Int(1)
        );
        rt.wave2.app.set_application_state(0);
        assert!(rt.wave2.app.keep_screen_on());

        rt.dispatch_value(
            "UIApplication",
            "setIdleTimerDisabled:",
            app,
            &[DispatchArg::Bool(false)],
        )
        .unwrap();
        assert!(!rt.wave2.app.keep_screen_on());
    }

    #[test]
    fn full_matrix() {
        // (disabled, foreground, exited) -> keep_screen_on.
        for disabled in [false, true] {
            for foreground in [false, true] {
                for exited in [false, true] {
                    let mut state = IdleTimerState::new();
                    state.set_disabled(disabled);
                    state.set_foreground(foreground);
                    if exited {
                        state.exit();
                    }
                    assert_eq!(
                        state.keep_screen_on(),
                        disabled && foreground && !exited,
                        "disabled={disabled} foreground={foreground} exited={exited}"
                    );
                }
            }
        }
    }
}
