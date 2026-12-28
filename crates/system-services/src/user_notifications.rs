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


/// A `UNNotificationAttributedMessageContext`: the send
/// message intent and attributed content held real as
/// supplied labels. No message is sent and no intent is
/// donated or executed.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UNNotificationAttributedMessageContext {
    send_message_intent: Option<String>,
    attributed_content: Option<String>,
}

impl UNNotificationAttributedMessageContext {
    pub fn new() -> Self { Self::default() }

    pub fn with_send_message_intent_and_attributed_content(
        send_message_intent: Option<&str>,
        attributed_content: Option<&str>,
    ) -> Self {
        Self {
            send_message_intent: send_message_intent.map(str::to_string),
            attributed_content: attributed_content.map(str::to_string),
        }
    }

    pub fn send_message_intent(&self) -> Option<&str> {
        self.send_message_intent.as_deref()
    }
    pub fn attributed_content(&self) -> Option<&str> {
        self.attributed_content.as_deref()
    }

    pub fn description(&self) -> String {
        format!(
            "<UNNotificationAttributedMessageContext: intent={:?} content={:?}>",
            self.send_message_intent, self.attributed_content
        )
    }
}

/// A `UNNotificationCategory`: identifier, action and
/// intent identifiers, placeholders and options held real.
/// No category is registered and no notification is shown.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UNNotificationCategory {
    identifier: String,
    action_identifiers: Vec<String>,
    intent_identifiers: Vec<String>,
    hidden_previews_body_placeholder: Option<String>,
    category_summary_format: Option<String>,
    options: u64,
}

impl UNNotificationCategory {
    pub fn new() -> Self { Self::default() }

    pub fn with_identifier_actions_intents_placeholder_summary_options(
        identifier: &str,
        action_identifiers: Vec<String>,
        intent_identifiers: Vec<String>,
        hidden_previews_body_placeholder: Option<&str>,
        category_summary_format: Option<&str>,
        options: u64,
    ) -> Self {
        Self {
            identifier: identifier.to_string(),
            action_identifiers,
            intent_identifiers,
            hidden_previews_body_placeholder:
                hidden_previews_body_placeholder.map(str::to_string),
            category_summary_format:
                category_summary_format.map(str::to_string),
            options,
        }
    }

    pub fn identifier(&self) -> &str { &self.identifier }
    pub fn action_identifiers(&self) -> &[String] {
        &self.action_identifiers
    }
    pub fn intent_identifiers(&self) -> &[String] {
        &self.intent_identifiers
    }
    pub fn hidden_previews_body_placeholder(&self) -> Option<&str> {
        self.hidden_previews_body_placeholder.as_deref()
    }
    pub fn category_summary_format(&self) -> Option<&str> {
        self.category_summary_format.as_deref()
    }
    pub fn options(&self) -> u64 { self.options }

    pub fn description(&self) -> String {
        format!(
            "<UNNotificationCategory: identifier={} actions={} options={}>",
            self.identifier, self.action_identifiers.len(), self.options
        )
    }
}


/// A `UNNotificationRequest`: identifier, content snapshot
/// and trigger repeats flag held real when present. No
/// request is scheduled or delivered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UNNotificationRequest {
    identifier: String,
    content: Option<UNNotificationContent>,
    trigger_repeats: Option<bool>,
}

impl UNNotificationRequest {
    pub fn new() -> Self { Self::default() }

    pub fn with_identifier_content_trigger(
        identifier: &str,
        content: Option<UNNotificationContent>,
        trigger_repeats: Option<bool>,
    ) -> Self {
        Self {
            identifier: identifier.to_string(),
            content,
            trigger_repeats,
        }
    }

    pub fn identifier(&self) -> &str { &self.identifier }
    pub fn content(&self) -> Option<&UNNotificationContent> {
        self.content.as_ref()
    }
    pub fn trigger_repeats(&self) -> Option<bool> {
        self.trigger_repeats
    }

    pub fn description(&self) -> String {
        format!(
            "<UNNotificationRequest: identifier={} trigger_repeats={:?}>",
            self.identifier, self.trigger_repeats
        )
    }
}

/// A `UNNotificationResponse`: the notification's request
/// identifier and the action identifier held real when
/// present. A fresh value has neither, no target scene is
/// invented, and no response is delivered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UNNotificationResponse {
    notification_request_identifier: Option<String>,
    action_identifier: Option<String>,
}

impl UNNotificationResponse {
    pub fn new() -> Self { Self::default() }

    pub fn with_notification_and_action(
        notification_request_identifier: Option<&str>,
        action_identifier: Option<&str>,
    ) -> Self {
        Self {
            notification_request_identifier:
                notification_request_identifier.map(str::to_string),
            action_identifier: action_identifier.map(str::to_string),
        }
    }

    pub fn notification_request_identifier(&self) -> Option<&str> {
        self.notification_request_identifier.as_deref()
    }
    pub fn action_identifier(&self) -> Option<&str> {
        self.action_identifier.as_deref()
    }
    pub fn target_scene(&self) -> Option<&str> { None }

    pub fn description(&self) -> String {
        format!(
            "<UNNotificationResponse: notification={:?} action={:?}>",
            self.notification_request_identifier,
            self.action_identifier
        )
    }
}


/// A `UNNotificationServiceExtension`: the last request
/// identifier it was handed and whether its time expired,
/// held real. No extension process is launched and no
/// notification is delivered or modified.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UNNotificationServiceExtension {
    last_request_identifier: Option<String>,
    time_expired: bool,
}

impl UNNotificationServiceExtension {
    pub fn new() -> Self { Self::default() }

    pub fn did_receive_notification_request(
        &mut self,
        request_identifier: Option<&str>,
    ) {
        self.last_request_identifier =
            request_identifier.map(str::to_string);
    }

    pub fn service_extension_time_will_expire(&mut self) {
        self.time_expired = true;
    }

    pub fn last_request_identifier(&self) -> Option<&str> {
        self.last_request_identifier.as_deref()
    }
    pub fn time_expired(&self) -> bool { self.time_expired }

    pub fn description(&self) -> String {
        format!(
            "<UNNotificationServiceExtension: last={:?} expired={}>",
            self.last_request_identifier, self.time_expired
        )
    }
}

/// A `UNNotificationSettings`: authorization and per-feature
/// setting enum values held real as supplied. Zero is
/// notDetermined / notSupported / none. No system settings
/// are read and no authorization is requested or faked.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UNNotificationSettings {
    authorization_status: i64,
    alert_setting: i64,
    alert_style: i64,
    badge_setting: i64,
    sound_setting: i64,
    lock_screen_setting: i64,
    notification_center_setting: i64,
    car_play_setting: i64,
    critical_alert_setting: i64,
    announcement_setting: i64,
    time_sensitive_setting: i64,
    scheduled_delivery_setting: i64,
    direct_messages_setting: i64,
    show_previews_setting: i64,
    provides_app_notification_settings: bool,
}

impl UNNotificationSettings {
    pub fn new() -> Self { Self::default() }

    #[allow(clippy::too_many_arguments)]
    pub fn with_values(
        authorization_status: i64,
        alert_setting: i64,
        alert_style: i64,
        badge_setting: i64,
        sound_setting: i64,
        lock_screen_setting: i64,
        notification_center_setting: i64,
        car_play_setting: i64,
        critical_alert_setting: i64,
        announcement_setting: i64,
        time_sensitive_setting: i64,
        scheduled_delivery_setting: i64,
        direct_messages_setting: i64,
        show_previews_setting: i64,
        provides_app_notification_settings: bool,
    ) -> Self {
        Self {
            authorization_status,
            alert_setting,
            alert_style,
            badge_setting,
            sound_setting,
            lock_screen_setting,
            notification_center_setting,
            car_play_setting,
            critical_alert_setting,
            announcement_setting,
            time_sensitive_setting,
            scheduled_delivery_setting,
            direct_messages_setting,
            show_previews_setting,
            provides_app_notification_settings,
        }
    }

    pub fn authorization_status(&self) -> i64 {
        self.authorization_status
    }
    pub fn alert_setting(&self) -> i64 { self.alert_setting }
    pub fn alert_style(&self) -> i64 { self.alert_style }
    pub fn badge_setting(&self) -> i64 { self.badge_setting }
    pub fn sound_setting(&self) -> i64 { self.sound_setting }
    pub fn lock_screen_setting(&self) -> i64 {
        self.lock_screen_setting
    }
    pub fn notification_center_setting(&self) -> i64 {
        self.notification_center_setting
    }
    pub fn car_play_setting(&self) -> i64 {
        self.car_play_setting
    }
    pub fn critical_alert_setting(&self) -> i64 {
        self.critical_alert_setting
    }
    pub fn announcement_setting(&self) -> i64 {
        self.announcement_setting
    }
    pub fn time_sensitive_setting(&self) -> i64 {
        self.time_sensitive_setting
    }
    pub fn scheduled_delivery_setting(&self) -> i64 {
        self.scheduled_delivery_setting
    }
    pub fn direct_messages_setting(&self) -> i64 {
        self.direct_messages_setting
    }
    pub fn show_previews_setting(&self) -> i64 {
        self.show_previews_setting
    }
    pub fn provides_app_notification_settings(&self) -> bool {
        self.provides_app_notification_settings
    }

    pub fn description(&self) -> String {
        format!(
            "<UNNotificationSettings: authorization={} alert={} style={}>",
            self.authorization_status, self.alert_setting,
            self.alert_style
        )
    }
}


/// A `UNNotificationSound`: name, critical flag and audio
/// volume held real as supplied, volume clamped to
/// 0.0..=1.0. No sound is played.
#[derive(Debug, Clone, PartialEq)]
pub struct UNNotificationSound {
    name: Option<String>,
    critical: bool,
    audio_volume: f32,
}

impl Default for UNNotificationSound {
    fn default() -> Self {
        Self { name: None, critical: false, audio_volume: 1.0 }
    }
}

impl UNNotificationSound {
    pub fn new() -> Self { Self::default() }
    pub fn default_sound() -> Self { Self::default() }

    pub fn with_name(name: Option<&str>) -> Self {
        Self {
            name: name.map(str::to_string),
            ..Self::default()
        }
    }

    pub fn critical_with_name_and_volume(
        name: Option<&str>,
        audio_volume: f32,
    ) -> Self {
        Self {
            name: name.map(str::to_string),
            critical: true,
            audio_volume: audio_volume.clamp(0.0, 1.0),
        }
    }

    pub fn name(&self) -> Option<&str> { self.name.as_deref() }
    pub fn critical(&self) -> bool { self.critical }
    pub fn audio_volume(&self) -> f32 { self.audio_volume }

    pub fn description(&self) -> String {
        format!(
            "<UNNotificationSound: name={:?} critical={} volume={}>",
            self.name, self.critical, self.audio_volume
        )
    }
}

/// A `UNPushNotificationTrigger`: a trigger that never
/// repeats, fired by a push the system delivers. No push
/// is received and no notification is scheduled.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UNPushNotificationTrigger {
    trigger: UNNotificationTrigger,
}

impl UNPushNotificationTrigger {
    pub fn new() -> Self { Self::default() }
    pub fn repeats(&self) -> bool { self.trigger.repeats() }

    pub fn description(&self) -> String {
        format!(
            "<UNPushNotificationTrigger: repeats={}>",
            self.repeats()
        )
    }
}


/// A `UNTextInputNotificationAction`: identifier, title,
/// options, text-input button title and placeholder held
/// real as supplied. No action is presented and no text
/// input is shown or collected.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UNTextInputNotificationAction {
    action: UNNotificationAction,
    text_input_button_title: Option<String>,
    text_input_placeholder: Option<String>,
}

impl UNTextInputNotificationAction {
    pub fn new() -> Self { Self::default() }

    pub fn with_identifier_title_options_text_input(
        identifier: &str,
        title: &str,
        options: u64,
        text_input_button_title: Option<&str>,
        text_input_placeholder: Option<&str>,
    ) -> Self {
        Self {
            action: UNNotificationAction::with_identifier_title_options(
                identifier, title, options,
            ),
            text_input_button_title:
                text_input_button_title.map(str::to_string),
            text_input_placeholder:
                text_input_placeholder.map(str::to_string),
        }
    }

    pub fn identifier(&self) -> &str { self.action.identifier() }
    pub fn title(&self) -> &str { self.action.title() }
    pub fn options(&self) -> u64 { self.action.options() }
    pub fn text_input_button_title(&self) -> Option<&str> {
        self.text_input_button_title.as_deref()
    }
    pub fn text_input_placeholder(&self) -> Option<&str> {
        self.text_input_placeholder.as_deref()
    }

    pub fn description(&self) -> String {
        format!(
            "<UNTextInputNotificationAction: identifier={} \
             button={:?} placeholder={:?}>",
            self.identifier(),
            self.text_input_button_title,
            self.text_input_placeholder
        )
    }
}

/// A `UNTextInputNotificationResponse`: the notification's
/// request identifier, action identifier and user-entered
/// text held real when present. A fresh value has none of
/// them, no target scene is invented, and no response is
/// delivered.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UNTextInputNotificationResponse {
    response: UNNotificationResponse,
    user_text: Option<String>,
}

impl UNTextInputNotificationResponse {
    pub fn new() -> Self { Self::default() }

    pub fn with_notification_action_user_text(
        notification_request_identifier: Option<&str>,
        action_identifier: Option<&str>,
        user_text: Option<&str>,
    ) -> Self {
        Self {
            response: UNNotificationResponse::with_notification_and_action(
                notification_request_identifier, action_identifier,
            ),
            user_text: user_text.map(str::to_string),
        }
    }

    pub fn notification_request_identifier(&self) -> Option<&str> {
        self.response.notification_request_identifier()
    }
    pub fn action_identifier(&self) -> Option<&str> {
        self.response.action_identifier()
    }
    pub fn target_scene(&self) -> Option<&str> { None }
    pub fn user_text(&self) -> Option<&str> {
        self.user_text.as_deref()
    }

    pub fn description(&self) -> String {
        format!(
            "<UNTextInputNotificationResponse: action={:?} \
             user_text={:?}>",
            self.action_identifier(), self.user_text
        )
    }
}

/// A `UNTimeIntervalNotificationTrigger`: interval and
/// repeats held real as supplied. No notification is
/// scheduled and no next trigger date is faked.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct UNTimeIntervalNotificationTrigger {
    trigger: UNNotificationTrigger,
    time_interval: f64,
}

impl UNTimeIntervalNotificationTrigger {
    pub fn new() -> Self { Self::default() }

    pub fn with_time_interval(time_interval: f64, repeats: bool) -> Self {
        Self {
            trigger: UNNotificationTrigger { repeats },
            time_interval,
        }
    }

    pub fn repeats(&self) -> bool { self.trigger.repeats() }
    pub fn time_interval(&self) -> f64 { self.time_interval }

    /// No clock or scheduler is wired here, so no next
    /// fire date is invented.
    pub fn next_trigger_date(&self) -> Option<f64> { None }

    pub fn description(&self) -> String {
        format!(
            "<UNTimeIntervalNotificationTrigger: \
             interval={} repeats={}>",
            self.time_interval,
            self.repeats()
        )
    }
}

/// A `UNUserNotificationCenter`: delegate presence,
/// category identifiers and badge count held real as
/// supplied. Nothing is scheduled, delivered or
/// authorized; pending and delivered stay honestly
/// empty and content extensions are not supported.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UNUserNotificationCenter {
    delegate_present: bool,
    category_identifiers: Vec<String>,
    badge_count: i64,
}

impl UNUserNotificationCenter {
    pub fn new() -> Self { Self::default() }
    pub fn current() -> Self { Self::default() }

    pub fn set_delegate_present(&mut self, present: bool) {
        self.delegate_present = present;
    }
    pub fn delegate_present(&self) -> bool { self.delegate_present }

    pub fn set_category_identifiers(&mut self, ids: &[&str]) {
        self.category_identifiers =
            ids.iter().map(|s| s.to_string()).collect();
    }
    pub fn category_identifiers(&self) -> &[String] {
        &self.category_identifiers
    }

    pub fn set_badge_count(&mut self, count: i64) {
        self.badge_count = count;
    }
    pub fn badge_count(&self) -> i64 { self.badge_count }

    pub fn supports_content_extensions(&self) -> bool { false }
    pub fn pending_count(&self) -> usize { 0 }
    pub fn delivered_count(&self) -> usize { 0 }
    pub fn authorization_granted(&self) -> bool { false }

    pub fn description(&self) -> String {
        format!(
            "<UNUserNotificationCenter: categories={} \
             badge={}>",
            self.category_identifiers.len(),
            self.badge_count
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

    #[test]
    fn attributed_message_context_and_category_hold_real_values() {
        let context =
            UNNotificationAttributedMessageContext::with_send_message_intent_and_attributed_content(
                Some("intent-1"), Some("content-1"),
            );
        assert_eq!(context.send_message_intent(), Some("intent-1"));
        assert_eq!(context.attributed_content(), Some("content-1"));
        assert!(context
            .description()
            .contains("UNNotificationAttributedMessageContext"));
        let empty = UNNotificationAttributedMessageContext::new();
        assert_eq!(empty.send_message_intent(), None);
        assert_eq!(empty.attributed_content(), None);

        let category =
            UNNotificationCategory::with_identifier_actions_intents_placeholder_summary_options(
                "cat-1",
                vec!["reply".to_string(), "like".to_string()],
                vec!["SendMessageIntent".to_string()],
                Some("Hidden"),
                Some("%u messages"),
                2,
            );
        assert_eq!(category.identifier(), "cat-1");
        assert_eq!(category.action_identifiers().len(), 2);
        assert_eq!(category.action_identifiers()[0], "reply");
        assert_eq!(category.intent_identifiers()[0], "SendMessageIntent");
        assert_eq!(category.hidden_previews_body_placeholder(), Some("Hidden"));
        assert_eq!(category.category_summary_format(), Some("%u messages"));
        assert_eq!(category.options(), 2);
        let empty = UNNotificationCategory::new();
        assert_eq!(empty.identifier(), "");
        assert!(empty.action_identifiers().is_empty());
        assert_eq!(empty.options(), 0);
    }

    #[test]
    fn notification_request_and_response_hold_real_values() {
        let mut mutable = UNMutableNotificationContent::new();
        mutable.set_title("Hi");
        let request = UNNotificationRequest::with_identifier_content_trigger(
            "req-1", Some(mutable.snapshot()), Some(true),
        );
        assert_eq!(request.identifier(), "req-1");
        assert_eq!(request.content().map(|c| c.title()), Some("Hi"));
        assert_eq!(request.trigger_repeats(), Some(true));
        assert!(request.description().contains("UNNotificationRequest"));
        let empty = UNNotificationRequest::new();
        assert_eq!(empty.identifier(), "");
        assert!(empty.content().is_none());
        assert_eq!(empty.trigger_repeats(), None);

        let response = UNNotificationResponse::with_notification_and_action(
            Some("req-1"), Some("reply"),
        );
        assert_eq!(response.notification_request_identifier(), Some("req-1"));
        assert_eq!(response.action_identifier(), Some("reply"));
        assert_eq!(response.target_scene(), None);
        assert!(response.description().contains("UNNotificationResponse"));
        let fresh = UNNotificationResponse::new();
        assert_eq!(fresh.notification_request_identifier(), None);
        assert_eq!(fresh.action_identifier(), None);
    }

    #[test]
    fn notification_service_extension_and_settings_hold_real_values() {
        let mut ext = UNNotificationServiceExtension::new();
        assert_eq!(ext.last_request_identifier(), None);
        assert!(!ext.time_expired());
        ext.did_receive_notification_request(Some("req-1"));
        assert_eq!(ext.last_request_identifier(), Some("req-1"));
        ext.service_extension_time_will_expire();
        assert!(ext.time_expired());
        assert!(ext
            .description()
            .contains("UNNotificationServiceExtension"));

        let settings = UNNotificationSettings::with_values(
            2, 2, 1, 2, 1, 2, 2, 0, 1, 0, 2, 1, 0, 1, true,
        );
        assert_eq!(settings.authorization_status(), 2);
        assert_eq!(settings.alert_setting(), 2);
        assert_eq!(settings.alert_style(), 1);
        assert_eq!(settings.badge_setting(), 2);
        assert_eq!(settings.sound_setting(), 1);
        assert_eq!(settings.lock_screen_setting(), 2);
        assert_eq!(settings.notification_center_setting(), 2);
        assert_eq!(settings.car_play_setting(), 0);
        assert_eq!(settings.critical_alert_setting(), 1);
        assert_eq!(settings.announcement_setting(), 0);
        assert_eq!(settings.time_sensitive_setting(), 2);
        assert_eq!(settings.scheduled_delivery_setting(), 1);
        assert_eq!(settings.direct_messages_setting(), 0);
        assert_eq!(settings.show_previews_setting(), 1);
        assert!(settings.provides_app_notification_settings());
        assert!(settings
            .description()
            .contains("UNNotificationSettings"));
        let fresh = UNNotificationSettings::new();
        assert_eq!(fresh.authorization_status(), 0);
        assert_eq!(fresh.alert_setting(), 0);
        assert!(!fresh.provides_app_notification_settings());
    }

    #[test]
    fn notification_sound_and_push_trigger_hold_real_values() {
        let named = UNNotificationSound::with_name(Some("ding.aiff"));
        assert_eq!(named.name(), Some("ding.aiff"));
        assert!(!named.critical());
        assert_eq!(named.audio_volume(), 1.0);
        let critical = UNNotificationSound::critical_with_name_and_volume(
            Some("alarm.aiff"), 0.5,
        );
        assert_eq!(critical.name(), Some("alarm.aiff"));
        assert!(critical.critical());
        assert_eq!(critical.audio_volume(), 0.5);
        let clamped = UNNotificationSound::critical_with_name_and_volume(
            None, 2.0,
        );
        assert_eq!(clamped.audio_volume(), 1.0);
        let fresh = UNNotificationSound::default_sound();
        assert_eq!(fresh.name(), None);
        assert!(!fresh.critical());
        assert!(fresh.description().contains("UNNotificationSound"));

        let push = UNPushNotificationTrigger::new();
        assert!(!push.repeats());
        assert!(push
            .description()
            .contains("UNPushNotificationTrigger"));
    }

    #[test]
    fn text_input_action_and_response_hold_real_values() {
        let action =
            UNTextInputNotificationAction::with_identifier_title_options_text_input(
                "reply", "Reply", 1, Some("Send"), Some("Type here"),
            );
        assert_eq!(action.identifier(), "reply");
        assert_eq!(action.title(), "Reply");
        assert_eq!(action.options(), 1);
        assert_eq!(action.text_input_button_title(), Some("Send"));
        assert_eq!(action.text_input_placeholder(), Some("Type here"));
        assert!(action
            .description()
            .contains("UNTextInputNotificationAction"));
        let fresh = UNTextInputNotificationAction::new();
        assert_eq!(fresh.identifier(), "");
        assert_eq!(fresh.text_input_button_title(), None);
        assert_eq!(fresh.text_input_placeholder(), None);

        let response =
            UNTextInputNotificationResponse::with_notification_action_user_text(
                Some("req-1"), Some("reply"), Some("hello"),
            );
        assert_eq!(
            response.notification_request_identifier(),
            Some("req-1")
        );
        assert_eq!(response.action_identifier(), Some("reply"));
        assert_eq!(response.user_text(), Some("hello"));
        assert_eq!(response.target_scene(), None);
        assert!(response
            .description()
            .contains("UNTextInputNotificationResponse"));
        let fresh = UNTextInputNotificationResponse::new();
        assert_eq!(fresh.notification_request_identifier(), None);
        assert_eq!(fresh.action_identifier(), None);
        assert_eq!(fresh.user_text(), None);
    }

    #[test]
    fn time_interval_trigger_and_user_center_hold_real_values() {
        let trigger =
            UNTimeIntervalNotificationTrigger::with_time_interval(90.0, true);
        assert_eq!(trigger.time_interval(), 90.0);
        assert!(trigger.repeats());
        assert_eq!(trigger.next_trigger_date(), None);
        assert!(trigger
            .description()
            .contains("UNTimeIntervalNotificationTrigger"));
        let fresh = UNTimeIntervalNotificationTrigger::new();
        assert_eq!(fresh.time_interval(), 0.0);
        assert!(!fresh.repeats());

        let mut center = UNUserNotificationCenter::current();
        assert!(!center.delegate_present());
        assert!(center.category_identifiers().is_empty());
        assert_eq!(center.badge_count(), 0);
        assert!(!center.supports_content_extensions());
        assert_eq!(center.pending_count(), 0);
        assert_eq!(center.delivered_count(), 0);
        assert!(!center.authorization_granted());
        center.set_delegate_present(true);
        center.set_category_identifiers(&["alarm", "reply"]);
        center.set_badge_count(3);
        assert!(center.delegate_present());
        assert_eq!(
            center.category_identifiers(),
            ["alarm".to_string(), "reply".to_string()]
        );
        assert_eq!(center.badge_count(), 3);
        assert!(center
            .description()
            .contains("UNUserNotificationCenter"));
    }
}
