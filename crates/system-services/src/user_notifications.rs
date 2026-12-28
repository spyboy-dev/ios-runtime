//! UserNotifications triggers (gate widening 391).
//!
//! `UNNotificationTrigger` holds the repeats flag real;
//! `UNCalendarNotificationTrigger` additionally holds the
//! date-matching components real. No notification is
//! scheduled and no next fire date is faked: without a
//! calendar engine wired to a clock, `next_trigger_date`
//! answers None honestly.

/// Date-matching fields for a calendar trigger. `None`
/// means the field does not constrain the match, matching
/// `NSDateComponents` undefined-component semantics.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DateMatchingComponents {
    pub year: Option<i64>,
    pub month: Option<i64>,
    pub day: Option<i64>,
    pub hour: Option<i64>,
    pub minute: Option<i64>,
    pub second: Option<i64>,
    pub weekday: Option<i64>,
}

/// A `UNNotificationTrigger`: repeats flag only.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UNNotificationTrigger {
    repeats: bool,
}

impl UNNotificationTrigger {
    pub fn new() -> Self {
        Self { repeats: false }
    }

    pub fn repeats(&self) -> bool {
        self.repeats
    }

    pub fn description(&self) -> String {
        format!("<UNNotificationTrigger: repeats={}>", self.repeats)
    }
}

/// A `UNCalendarNotificationTrigger`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UNCalendarNotificationTrigger {
    trigger: UNNotificationTrigger,
    date_components: DateMatchingComponents,
}

impl UNCalendarNotificationTrigger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_date_matching(
        components: DateMatchingComponents,
        repeats: bool,
    ) -> Self {
        Self {
            trigger: UNNotificationTrigger { repeats },
            date_components: components,
        }
    }

    pub fn repeats(&self) -> bool {
        self.trigger.repeats()
    }

    pub fn date_components(&self) -> DateMatchingComponents {
        self.date_components
    }

    /// No calendar engine is wired to a clock here, so no
    /// next fire date is invented.
    pub fn next_trigger_date(&self) -> Option<f64> {
        None
    }

    pub fn description(&self) -> String {
        format!(
            "<UNCalendarNotificationTrigger: repeats={} hour={:?} minute={:?}>",
            self.repeats(),
            self.date_components.hour,
            self.date_components.minute
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_notification_trigger_holds_real_values() {
        let base = UNNotificationTrigger::new();
        assert!(!base.repeats());
        assert!(base.description().contains("UNNotificationTrigger"));

        let components = DateMatchingComponents {
            hour: Some(9),
            minute: Some(30),
            ..Default::default()
        };
        let trigger =
            UNCalendarNotificationTrigger::with_date_matching(components, true);
        assert!(trigger.repeats());
        assert_eq!(trigger.date_components().hour, Some(9));
        assert_eq!(trigger.date_components().minute, Some(30));
        assert_eq!(trigger.date_components().year, None);
        assert_eq!(trigger.next_trigger_date(), None);
        assert!(trigger
            .description()
            .contains("UNCalendarNotificationTrigger"));

        let once = UNCalendarNotificationTrigger::with_date_matching(
            DateMatchingComponents::default(),
            false,
        );
        assert!(!once.repeats());
        assert_eq!(once.date_components(), DateMatchingComponents::default());
    }
}
