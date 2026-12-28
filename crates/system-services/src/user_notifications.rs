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

/// A `UNLocationNotificationTrigger`: region identifier and
/// repeats held real. No location monitoring is started and
/// no entry/exit event is faked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UNLocationNotificationTrigger {
    trigger: UNNotificationTrigger,
    region_identifier: String,
}

impl UNLocationNotificationTrigger {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_region(region_identifier: &str, repeats: bool) -> Self {
        Self {
            trigger: UNNotificationTrigger { repeats },
            region_identifier: region_identifier.to_string(),
        }
    }

    pub fn repeats(&self) -> bool {
        self.trigger.repeats()
    }

    pub fn region_identifier(&self) -> &str {
        &self.region_identifier
    }

    pub fn description(&self) -> String {
        format!(
            "<UNLocationNotificationTrigger: repeats={} region={}>",
            self.repeats(),
            self.region_identifier
        )
    }
}

/// A `UNNotificationContent`: title/subtitle/body/badge held
/// real, read-only once built. Nothing is delivered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UNNotificationContent {
    title: String,
    subtitle: String,
    body: String,
    badge: Option<i64>,
    thread_identifier: String,
    category_identifier: String,
}

impl UNNotificationContent {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(&self) -> &str { &self.title }
    pub fn subtitle(&self) -> &str { &self.subtitle }
    pub fn body(&self) -> &str { &self.body }
    pub fn badge(&self) -> Option<i64> { self.badge }
    pub fn thread_identifier(&self) -> &str { &self.thread_identifier }
    pub fn category_identifier(&self) -> &str { &self.category_identifier }

    pub fn description(&self) -> String {
        format!("<UNNotificationContent: title={}>", self.title)
    }
}

/// A `UNMutableNotificationContent`: same fields, settable.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UNMutableNotificationContent {
    content: UNNotificationContent,
}

impl UNMutableNotificationContent {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn title(&self) -> &str { self.content.title() }
    pub fn set_title(&mut self, title: &str) {
        self.content.title = title.to_string();
    }
    pub fn subtitle(&self) -> &str { self.content.subtitle() }
    pub fn set_subtitle(&mut self, subtitle: &str) {
        self.content.subtitle = subtitle.to_string();
    }
    pub fn body(&self) -> &str { self.content.body() }
    pub fn set_body(&mut self, body: &str) {
        self.content.body = body.to_string();
    }
    pub fn badge(&self) -> Option<i64> { self.content.badge() }
    pub fn set_badge(&mut self, badge: Option<i64>) {
        self.content.badge = badge;
    }
    pub fn thread_identifier(&self) -> &str {
        self.content.thread_identifier()
    }
    pub fn set_thread_identifier(&mut self, identifier: &str) {
        self.content.thread_identifier = identifier.to_string();
    }
    pub fn category_identifier(&self) -> &str {
        self.content.category_identifier()
    }
    pub fn set_category_identifier(&mut self, identifier: &str) {
        self.content.category_identifier = identifier.to_string();
    }

    /// Immutable snapshot, as `copy` yields on Apple platforms.
    pub fn snapshot(&self) -> UNNotificationContent {
        self.content.clone()
    }

    pub fn description(&self) -> String {
        format!(
            "<UNMutableNotificationContent: title={}>",
            self.content.title
        )
    }
}

/// A `UNNotification`: the delivered notification's request
/// identifier and delivery date held real when present.
/// Nothing is delivered here: a fresh value has neither,
/// and no request or date is invented.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct UNNotification {
    request_identifier: Option<String>,
    date_epoch: Option<f64>,
}

impl UNNotification {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_request_and_date(
        request_identifier: Option<&str>,
        date_epoch: Option<f64>,
    ) -> Self {
        Self {
            request_identifier: request_identifier.map(str::to_string),
            date_epoch,
        }
    }

    pub fn request_identifier(&self) -> Option<&str> {
        self.request_identifier.as_deref()
    }

    pub fn date_epoch(&self) -> Option<f64> {
        self.date_epoch
    }

    pub fn description(&self) -> String {
        format!(
            "<UNNotification: request={:?} date={:?}>",
            self.request_identifier, self.date_epoch
        )
    }
}

/// A `UNNotificationAction`: identifier, title and options
/// bitmask held real. No action is presented or invoked.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UNNotificationAction {
    identifier: String,
    title: String,
    options: u64,
}

impl UNNotificationAction {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_identifier_title_options(
        identifier: &str,
        title: &str,
        options: u64,
    ) -> Self {
        Self {
            identifier: identifier.to_string(),
            title: title.to_string(),
            options,
        }
    }

    pub fn identifier(&self) -> &str { &self.identifier }
    pub fn title(&self) -> &str { &self.title }
    pub fn options(&self) -> u64 { self.options }

    pub fn description(&self) -> String {
        format!(
            "<UNNotificationAction: identifier={} title={} options={}>",
            self.identifier, self.title, self.options
        )
    }
}

/// A `UNNotificationActionIcon`: system image name or
/// template image name held real, the other absent. No
/// image is loaded or rendered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UNNotificationActionIcon {
    system_image_name: Option<String>,
    template_image_name: Option<String>,
}

impl UNNotificationActionIcon {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_system_image_name(name: &str) -> Self {
        Self {
            system_image_name: Some(name.to_string()),
            template_image_name: None,
        }
    }

    pub fn with_template_image_name(name: &str) -> Self {
        Self {
            system_image_name: None,
            template_image_name: Some(name.to_string()),
        }
    }

    pub fn system_image_name(&self) -> Option<&str> {
        self.system_image_name.as_deref()
    }

    pub fn template_image_name(&self) -> Option<&str> {
        self.template_image_name.as_deref()
    }

    pub fn description(&self) -> String {
        format!(
            "<UNNotificationActionIcon: system={:?} template={:?}>",
            self.system_image_name, self.template_image_name
        )
    }
}

/// A `UNNotificationAttachment`: identifier and URL held
/// real. The file is not read and no type is invented:
/// `attachment_type` answers None honestly.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UNNotificationAttachment {
    identifier: String,
    url: String,
}

impl UNNotificationAttachment {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_identifier_and_url(identifier: &str, url: &str) -> Self {
        Self {
            identifier: identifier.to_string(),
            url: url.to_string(),
        }
    }

    pub fn identifier(&self) -> &str { &self.identifier }
    pub fn url(&self) -> &str { &self.url }

    pub fn attachment_type(&self) -> Option<&str> {
        None
    }

    pub fn description(&self) -> String {
        format!(
            "<UNNotificationAttachment: identifier={} url={}>",
            self.identifier, self.url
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
    #[test]
    fn location_trigger_and_mutable_content_hold_real_values() {
        let trigger =
            UNLocationNotificationTrigger::with_region("home", true);
        assert!(trigger.repeats());
        assert_eq!(trigger.region_identifier(), "home");
        assert!(trigger
            .description()
            .contains("UNLocationNotificationTrigger"));
        let once = UNLocationNotificationTrigger::new();
        assert!(!once.repeats());
        assert_eq!(once.region_identifier(), "");

        let mut content = UNMutableNotificationContent::new();
        assert_eq!(content.title(), "");
        assert_eq!(content.badge(), None);
        content.set_title("Hi");
        content.set_subtitle("Sub");
        content.set_body("Body text");
        content.set_badge(Some(3));
        content.set_thread_identifier("thread-1");
        content.set_category_identifier("cat-1");
        assert_eq!(content.title(), "Hi");
        assert_eq!(content.subtitle(), "Sub");
        assert_eq!(content.body(), "Body text");
        assert_eq!(content.badge(), Some(3));
        assert_eq!(content.thread_identifier(), "thread-1");
        assert_eq!(content.category_identifier(), "cat-1");
        let snap = content.snapshot();
        assert_eq!(snap.title(), "Hi");
        assert_eq!(snap.badge(), Some(3));
        content.set_badge(None);
        assert_eq!(content.badge(), None);
        assert_eq!(snap.badge(), Some(3));
    }

    #[test]
    fn notification_and_action_hold_real_values() {
        let fresh = UNNotification::new();
        assert_eq!(fresh.request_identifier(), None);
        assert_eq!(fresh.date_epoch(), None);
        let delivered = UNNotification::with_request_and_date(
            Some("req-1"),
            Some(1_700_000_000.0),
        );
        assert_eq!(delivered.request_identifier(), Some("req-1"));
        assert_eq!(delivered.date_epoch(), Some(1_700_000_000.0));
        assert!(delivered.description().contains("UNNotification"));

        let action = UNNotificationAction::with_identifier_title_options(
            "reply", "Reply", 4,
        );
        assert_eq!(action.identifier(), "reply");
        assert_eq!(action.title(), "Reply");
        assert_eq!(action.options(), 4);
        let empty = UNNotificationAction::new();
        assert_eq!(empty.identifier(), "");
        assert_eq!(empty.options(), 0);
    }

    #[test]
    fn action_icon_and_attachment_hold_real_values() {
        let system = UNNotificationActionIcon::with_system_image_name("bell");
        assert_eq!(system.system_image_name(), Some("bell"));
        assert_eq!(system.template_image_name(), None);
        let template =
            UNNotificationActionIcon::with_template_image_name("icon.png");
        assert_eq!(template.system_image_name(), None);
        assert_eq!(template.template_image_name(), Some("icon.png"));
        let empty = UNNotificationActionIcon::new();
        assert_eq!(empty.system_image_name(), None);

        let attachment = UNNotificationAttachment::with_identifier_and_url(
            "att-1", "file:///tmp/photo.jpg",
        );
        assert_eq!(attachment.identifier(), "att-1");
        assert_eq!(attachment.url(), "file:///tmp/photo.jpg");
        assert_eq!(attachment.attachment_type(), None);
        assert!(attachment
            .description()
            .contains("UNNotificationAttachment"));
    }
}
