// Guest UserNotifications implementation. See
// GuestUserNotifications.h.
#import "GuestUserNotifications.h"

@implementation UNNotificationTrigger
// Repeats flag held real; no
// notification scheduled.
- (id)init {
    self = [super init];
    if (self) {
        _repeats = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)repeats {
    return _repeats;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNNotificationTrigger: repeats=%d>", (int)_repeats];
}
@end

@implementation UNCalendarNotificationTrigger
// Date-matching components and
// repeats held real; no next
// trigger date faked.
+ (UNCalendarNotificationTrigger *)
    triggerWithDateMatchingComponents:(NSDateComponents *)components
                              repeats:(BOOL)repeats {
    return [[UNCalendarNotificationTrigger alloc]
        initWithDateMatchingComponents:components repeats:repeats];
}
- (id)initWithDateMatchingComponents:(NSDateComponents *)components
                             repeats:(BOOL)repeats {
    self = [super init];
    if (self) {
        _dateComponents = components;
        _repeats = repeats;
    }
    return self;
}
- (NSDateComponents *)dateComponents {
    return _dateComponents;
}
- (NSDate *)nextTriggerDate {
    return nil;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNCalendarNotificationTrigger: repeats=%d>",
        (int)_repeats];
}
@end

@implementation UNLocationNotificationTrigger
// Region and repeats held real; no
// location monitoring started.
+ (UNLocationNotificationTrigger *)
    triggerWithRegion:(CLRegion *)region repeats:(BOOL)repeats {
    return [[UNLocationNotificationTrigger alloc]
        initWithRegion:region repeats:repeats];
}
- (id)initWithRegion:(CLRegion *)region repeats:(BOOL)repeats {
    self = [super init];
    if (self) {
        _region = region;
        _repeats = repeats;
    }
    return self;
}
- (CLRegion *)region {
    return _region;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNLocationNotificationTrigger: repeats=%d>",
        (int)_repeats];
}
@end

@implementation UNNotificationContent
// Fields held real; nothing delivered.
- (id)init {
    self = [super init];
    if (self) {
        _title = @"";
        _subtitle = @"";
        _body = @"";
        _badge = nil;
        _threadIdentifier = @"";
        _categoryIdentifier = @"";
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)title { return _title; }
- (NSString *)subtitle { return _subtitle; }
- (NSString *)body { return _body; }
- (NSNumber *)badge { return _badge; }
- (NSString *)threadIdentifier { return _threadIdentifier; }
- (NSString *)categoryIdentifier { return _categoryIdentifier; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNNotificationContent: title=%@>", _title];
}
@end

@implementation UNMutableNotificationContent
- (void)setTitle:(NSString *)title { _title = title; }
- (void)setSubtitle:(NSString *)subtitle { _subtitle = subtitle; }
- (void)setBody:(NSString *)body { _body = body; }
- (void)setBadge:(NSNumber *)badge { _badge = badge; }
- (void)setThreadIdentifier:(NSString *)identifier {
    _threadIdentifier = identifier;
}
- (void)setCategoryIdentifier:(NSString *)identifier {
    _categoryIdentifier = identifier;
}
@end

@implementation UNNotification
// Request and date held real when present; a fresh
// value has neither and nothing is delivered.
- (id)init {
    self = [super init];
    if (self) {
        _request = nil;
        _date = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (UNNotificationRequest *)request { return _request; }
- (NSDate *)date { return _date; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNNotification: request=%@ date=%@>",
        _request, _date];
}
@end

@implementation UNNotificationAction
// Identifier, title and options held real; no action
// is presented or invoked.
+ (UNNotificationAction *)
    actionWithIdentifier:(NSString *)identifier
                   title:(NSString *)title
                 options:(NSUInteger)options {
    UNNotificationAction *action =
        [[UNNotificationAction alloc] init];
    action->_identifier = identifier;
    action->_title = title;
    action->_options = options;
    return action;
}
- (id)init {
    self = [super init];
    if (self) {
        _identifier = @"";
        _title = @"";
        _options = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)identifier { return _identifier; }
- (NSString *)title { return _title; }
- (NSUInteger)options { return _options; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNNotificationAction: identifier=%@ title=%@ options=%lu>",
        _identifier, _title, (unsigned long)_options];
}
@end

@implementation UNNotificationActionIcon
// Image names held real; no image loaded or rendered.
+ (UNNotificationActionIcon *)
    iconWithSystemImageName:(NSString *)name {
    UNNotificationActionIcon *icon =
        [[UNNotificationActionIcon alloc] init];
    icon->_systemImageName = name;
    return icon;
}
+ (UNNotificationActionIcon *)
    iconWithTemplateImageName:(NSString *)name {
    UNNotificationActionIcon *icon =
        [[UNNotificationActionIcon alloc] init];
    icon->_templateImageName = name;
    return icon;
}
- (id)init {
    self = [super init];
    if (self) {
        _systemImageName = nil;
        _templateImageName = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)systemImageName { return _systemImageName; }
- (NSString *)templateImageName { return _templateImageName; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNNotificationActionIcon: system=%@ template=%@>",
        _systemImageName, _templateImageName];
}
@end

@implementation UNNotificationAttachment
// Identifier and URL held real; the file is not read
// and no type is invented.
+ (UNNotificationAttachment *)
    attachmentWithIdentifier:(NSString *)identifier
                         URL:(NSURL *)url
                     options:(NSDictionary *)options
                       error:(NSError **)error {
    (void)options;
    if (error) *error = nil;
    UNNotificationAttachment *attachment =
        [[UNNotificationAttachment alloc] init];
    attachment->_identifier = identifier;
    attachment->_url = url;
    return attachment;
}
- (id)init {
    self = [super init];
    if (self) {
        _identifier = @"";
        _url = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)identifier { return _identifier; }
- (NSURL *)URL { return _url; }
- (NSString *)type { return nil; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNNotificationAttachment: identifier=%@ url=%@>",
        _identifier, _url];
}
@end

@implementation UNNotificationAttributedMessageContext
// Intent and attributed content held real as supplied;
// no message is sent and no intent is executed.
- (id)init {
    self = [super init];
    if (self) {
        _sendMessageIntent = nil;
        _attributedContent = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)initWithSendMessageIntent:(id)intent
              attributedContent:(id)content {
    self = [super init];
    if (self) {
        _sendMessageIntent = intent;
        _attributedContent = content;
    }
    return self;
}
- (id)sendMessageIntent { return _sendMessageIntent; }
- (id)attributedContent { return _attributedContent; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNNotificationAttributedMessageContext: intent=%@ content=%@>",
        _sendMessageIntent, _attributedContent];
}
@end

@implementation UNNotificationCategory
// Identifier, actions, intent identifiers, placeholders
// and options held real; nothing is registered or shown.
+ (UNNotificationCategory *)
    categoryWithIdentifier:(NSString *)identifier
                   actions:(NSArray *)actions
         intentIdentifiers:(NSArray *)intentIdentifiers
                   options:(NSUInteger)options {
    return [[UNNotificationCategory alloc]
        initWithIdentifier:identifier actions:actions
        intentIdentifiers:intentIdentifiers options:options];
}
+ (UNNotificationCategory *)
    categoryWithIdentifier:(NSString *)identifier
                   actions:(NSArray *)actions
         intentIdentifiers:(NSArray *)intentIdentifiers
hiddenPreviewsBodyPlaceholder:(NSString *)placeholder
                   options:(NSUInteger)options {
    return [[UNNotificationCategory alloc]
        initWithIdentifier:identifier actions:actions
        intentIdentifiers:intentIdentifiers
        hiddenPreviewsBodyPlaceholder:placeholder options:options];
}
+ (UNNotificationCategory *)
    categoryWithIdentifier:(NSString *)identifier
                   actions:(NSArray *)actions
         intentIdentifiers:(NSArray *)intentIdentifiers
hiddenPreviewsBodyPlaceholder:(NSString *)placeholder
     categorySummaryFormat:(NSString *)summaryFormat
                   options:(NSUInteger)options {
    return [[UNNotificationCategory alloc]
        initWithIdentifier:identifier actions:actions
        intentIdentifiers:intentIdentifiers
        hiddenPreviewsBodyPlaceholder:placeholder
        categorySummaryFormat:summaryFormat options:options];
}
- (id)init {
    self = [super init];
    if (self) {
        _identifier = @"";
        _actions = nil;
        _intentIdentifiers = nil;
        _hiddenPreviewsBodyPlaceholder = nil;
        _categorySummaryFormat = nil;
        _options = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)initWithIdentifier:(NSString *)identifier
                 actions:(NSArray *)actions
       intentIdentifiers:(NSArray *)intentIdentifiers
                 options:(NSUInteger)options {
    return [self initWithIdentifier:identifier actions:actions
        intentIdentifiers:intentIdentifiers
        hiddenPreviewsBodyPlaceholder:nil
        categorySummaryFormat:nil options:options];
}
- (id)initWithIdentifier:(NSString *)identifier
                 actions:(NSArray *)actions
       intentIdentifiers:(NSArray *)intentIdentifiers
hiddenPreviewsBodyPlaceholder:(NSString *)placeholder
                 options:(NSUInteger)options {
    return [self initWithIdentifier:identifier actions:actions
        intentIdentifiers:intentIdentifiers
        hiddenPreviewsBodyPlaceholder:placeholder
        categorySummaryFormat:nil options:options];
}
- (id)initWithIdentifier:(NSString *)identifier
                 actions:(NSArray *)actions
       intentIdentifiers:(NSArray *)intentIdentifiers
hiddenPreviewsBodyPlaceholder:(NSString *)placeholder
   categorySummaryFormat:(NSString *)summaryFormat
                 options:(NSUInteger)options {
    self = [super init];
    if (self) {
        _identifier = identifier;
        _actions = actions;
        _intentIdentifiers = intentIdentifiers;
        _hiddenPreviewsBodyPlaceholder = placeholder;
        _categorySummaryFormat = summaryFormat;
        _options = options;
    }
    return self;
}
- (NSString *)identifier { return _identifier; }
- (NSArray *)actions { return _actions; }
- (NSArray *)intentIdentifiers { return _intentIdentifiers; }
- (NSString *)hiddenPreviewsBodyPlaceholder {
    return _hiddenPreviewsBodyPlaceholder;
}
- (NSString *)categorySummaryFormat {
    return _categorySummaryFormat;
}
- (NSUInteger)options { return _options; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNNotificationCategory: identifier=%@ options=%lu>",
        _identifier, (unsigned long)_options];
}
@end

@implementation UNNotificationRequest
// Identifier, content and trigger held real as supplied;
// no request is scheduled or delivered.
+ (UNNotificationRequest *)
    requestWithIdentifier:(NSString *)identifier
                  content:(UNNotificationContent *)content
                  trigger:(UNNotificationTrigger *)trigger {
    return [[UNNotificationRequest alloc]
        initWithIdentifier:identifier content:content
        trigger:trigger];
}
- (id)init {
    self = [super init];
    if (self) {
        _identifier = @"";
        _content = nil;
        _trigger = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)initWithIdentifier:(NSString *)identifier
                 content:(UNNotificationContent *)content
                 trigger:(UNNotificationTrigger *)trigger {
    self = [super init];
    if (self) {
        _identifier = identifier;
        _content = content;
        _trigger = trigger;
    }
    return self;
}
- (NSString *)identifier { return _identifier; }
- (UNNotificationContent *)content { return _content; }
- (UNNotificationTrigger *)trigger { return _trigger; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNNotificationRequest: identifier=%@ content=%@ trigger=%@>",
        _identifier, _content, _trigger];
}
@end

@implementation UNNotificationResponse
// A response is created by the system on delivery; a
// fresh value honestly has no notification, action or
// target scene, and none is invented.
- (id)init {
    self = [super init];
    if (self) {
        _notification = nil;
        _actionIdentifier = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (UNNotification *)notification { return _notification; }
- (NSString *)actionIdentifier { return _actionIdentifier; }
- (id)targetScene { return nil; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNNotificationResponse: notification=%@ action=%@>",
        _notification, _actionIdentifier];
}
@end


@implementation UNNotificationServiceExtension
// Last request and expiry held real; the supplied
// content is handed to the handler unchanged. No
// extension process runs, nothing is delivered.
- (id)init {
    self = [super init];
    if (self) {
        _lastRequest = nil;
        _timeExpired = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (void)didReceiveNotificationRequest:
        (UNNotificationRequest *)request
    withContentHandler:
        (UNNotificationContentHandler)contentHandler {
    _lastRequest = request;
    if (contentHandler && request) {
        contentHandler([request content]);
    }
}
- (void)serviceExtensionTimeWillExpire {
    _timeExpired = YES;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNNotificationServiceExtension: last=%@ expired=%d>",
        _lastRequest, (int)_timeExpired];
}
@end

@implementation UNNotificationSettings
// Fresh values are the zero enums (notDetermined /
// notSupported / none); no system settings are read
// and no authorization is requested or faked.
- (id)init {
    self = [super init];
    if (self) {
        _authorizationStatus = 0;
        _alertSetting = 0;
        _alertStyle = 0;
        _badgeSetting = 0;
        _soundSetting = 0;
        _lockScreenSetting = 0;
        _notificationCenterSetting = 0;
        _carPlaySetting = 0;
        _criticalAlertSetting = 0;
        _announcementSetting = 0;
        _timeSensitiveSetting = 0;
        _scheduledDeliverySetting = 0;
        _directMessagesSetting = 0;
        _showPreviewsSetting = 0;
        _providesAppNotificationSettings = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)authorizationStatus {
    return _authorizationStatus;
}
- (NSInteger)alertSetting { return _alertSetting; }
- (NSInteger)alertStyle { return _alertStyle; }
- (NSInteger)badgeSetting { return _badgeSetting; }
- (NSInteger)soundSetting { return _soundSetting; }
- (NSInteger)lockScreenSetting {
    return _lockScreenSetting;
}
- (NSInteger)notificationCenterSetting {
    return _notificationCenterSetting;
}
- (NSInteger)carPlaySetting { return _carPlaySetting; }
- (NSInteger)criticalAlertSetting {
    return _criticalAlertSetting;
}
- (NSInteger)announcementSetting {
    return _announcementSetting;
}
- (NSInteger)timeSensitiveSetting {
    return _timeSensitiveSetting;
}
- (NSInteger)scheduledDeliverySetting {
    return _scheduledDeliverySetting;
}
- (NSInteger)directMessagesSetting {
    return _directMessagesSetting;
}
- (NSInteger)showPreviewsSetting {
    return _showPreviewsSetting;
}
- (BOOL)providesAppNotificationSettings {
    return _providesAppNotificationSettings;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNNotificationSettings: authorization=%ld alert=%ld style=%ld>",
        (long)_authorizationStatus, (long)_alertSetting,
        (long)_alertStyle];
}
@end


@implementation UNNotificationSound
// Name, critical flag and volume held real as supplied,
// volume clamped to 0..1; no sound is played.
+ (UNNotificationSound *)defaultSound {
    return [[UNNotificationSound alloc] init];
}
+ (UNNotificationSound *)soundNamed:(NSString *)name {
    UNNotificationSound *sound =
        [[UNNotificationSound alloc] init];
    sound->_name = name;
    return sound;
}
+ (UNNotificationSound *)criticalSoundNamed:(NSString *)name {
    return [UNNotificationSound criticalSoundNamed:name
        withAudioVolume:1.0];
}
+ (UNNotificationSound *)criticalSoundNamed:(NSString *)name
    withAudioVolume:(double)volume {
    UNNotificationSound *sound =
        [UNNotificationSound soundNamed:name];
    sound->_critical = YES;
    if (volume < 0) volume = 0;
    if (volume > 1) volume = 1;
    sound->_audioVolume = volume;
    return sound;
}
+ (UNNotificationSound *)defaultCriticalSound {
    return [UNNotificationSound criticalSoundNamed:nil];
}
+ (UNNotificationSound *)
    defaultCriticalSoundWithAudioVolume:(double)volume {
    return [UNNotificationSound criticalSoundNamed:nil
        withAudioVolume:volume];
}
- (id)init {
    self = [super init];
    if (self) {
        _name = nil;
        _critical = NO;
        _audioVolume = 1.0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)name { return _name; }
- (BOOL)critical { return _critical; }
- (double)audioVolume { return _audioVolume; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNNotificationSound: name=%@ critical=%d volume=%f>",
        _name, (int)_critical, _audioVolume];
}
@end

@implementation UNPushNotificationTrigger
// A push trigger never repeats; no push is received
// and no notification is scheduled.
- (id)init {
    self = [super init];
    if (self) {
        _repeats = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNPushNotificationTrigger: repeats=%d>",
        (int)_repeats];
}
@end

@implementation UNTextInputNotificationAction
// Identifier, title, options, icon, text-input button
// title and placeholder held real as supplied; no action
// is presented and no text input is shown or collected.
+ (UNTextInputNotificationAction *)
    actionWithIdentifier:(NSString *)identifier
                   title:(NSString *)title
                 options:(NSUInteger)options
    textInputButtonTitle:(NSString *)textInputButtonTitle
textInputPlaceholder:(NSString *)textInputPlaceholder {
    return [[UNTextInputNotificationAction alloc]
        initWithIdentifier:identifier title:title
        options:options
        textInputButtonTitle:textInputButtonTitle
        textInputPlaceholder:textInputPlaceholder];
}
+ (UNTextInputNotificationAction *)
    actionWithIdentifier:(NSString *)identifier
                   title:(NSString *)title
                 options:(NSUInteger)options
                    icon:(id)icon
    textInputButtonTitle:(NSString *)textInputButtonTitle
textInputPlaceholder:(NSString *)textInputPlaceholder {
    return [[UNTextInputNotificationAction alloc]
        initWithIdentifier:identifier title:title
        options:options icon:icon
        textInputButtonTitle:textInputButtonTitle
        textInputPlaceholder:textInputPlaceholder];
}
- (id)init {
    self = [super init];
    if (self) {
        _textInputButtonTitle = nil;
        _textInputPlaceholder = nil;
        _icon = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)initWithIdentifier:(NSString *)identifier
                   title:(NSString *)title
                 options:(NSUInteger)options
    textInputButtonTitle:(NSString *)textInputButtonTitle
textInputPlaceholder:(NSString *)textInputPlaceholder {
    return [self initWithIdentifier:identifier title:title
        options:options icon:nil
        textInputButtonTitle:textInputButtonTitle
        textInputPlaceholder:textInputPlaceholder];
}
- (id)initWithIdentifier:(NSString *)identifier
                   title:(NSString *)title
                 options:(NSUInteger)options
                    icon:(id)icon
    textInputButtonTitle:(NSString *)textInputButtonTitle
textInputPlaceholder:(NSString *)textInputPlaceholder {
    self = [super init];
    if (self) {
        _identifier = identifier;
        _title = title;
        _options = options;
        _icon = icon;
        _textInputButtonTitle = textInputButtonTitle;
        _textInputPlaceholder = textInputPlaceholder;
    }
    return self;
}
- (NSString *)textInputButtonTitle {
    return _textInputButtonTitle;
}
- (NSString *)textInputPlaceholder {
    return _textInputPlaceholder;
}
- (id)icon { return _icon; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNTextInputNotificationAction: identifier=%@ "
        @"button=%@ placeholder=%@>",
        _identifier, _textInputButtonTitle,
        _textInputPlaceholder];
}
@end

@implementation UNTextInputNotificationResponse
// A response is created by the system on delivery; a
// fresh value honestly has no notification, action,
// target scene or user text, and none is invented.
- (id)init {
    self = [super init];
    if (self) {
        _userText = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)userText { return _userText; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNTextInputNotificationResponse: action=%@ "
        @"userText=%@>",
        _actionIdentifier, _userText];
}
@end

@implementation UNTimeIntervalNotificationTrigger
// Interval and repeats held real as supplied; no
// notification is scheduled and no next trigger date
// is faked.
+ (UNTimeIntervalNotificationTrigger *)
    triggerWithTimeInterval:(double)timeInterval
                    repeats:(BOOL)repeats {
    return [[UNTimeIntervalNotificationTrigger alloc]
        initWithTimeInterval:timeInterval repeats:repeats];
}
- (id)init {
    self = [super init];
    if (self) {
        _timeInterval = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)initWithTimeInterval:(double)timeInterval
                   repeats:(BOOL)repeats {
    self = [super init];
    if (self) {
        _timeInterval = timeInterval;
        _repeats = repeats;
    }
    return self;
}
- (double)timeInterval { return _timeInterval; }
- (NSDate *)nextTriggerDate { return nil; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNTimeIntervalNotificationTrigger: "
        @"interval=%f repeats=%d>",
        _timeInterval, (int)_repeats];
}
@end

@implementation UNUserNotificationCenter
// Delegate, categories and badge count held real as
// supplied. Nothing is scheduled, delivered or
// authorized; pending and delivered stay honestly
// empty and authorization answers not granted.
+ (UNUserNotificationCenter *)currentNotificationCenter {
    static UNUserNotificationCenter *center = nil;
    if (!center) {
        center = [[UNUserNotificationCenter alloc] init];
    }
    return center;
}
- (id)init {
    self = [super init];
    if (self) {
        _delegate = nil;
        _categories = nil;
        _badgeCount = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)delegate { _delegate = delegate; }
- (void)setNotificationCategories:(NSSet *)categories {
    _categories = categories;
}
- (NSSet *)notificationCategories { return _categories; }
- (BOOL)supportsContentExtensions { return NO; }
- (NSInteger)badgeCount { return _badgeCount; }
- (void)setBadgeCount:(NSInteger)count
    withCompletionHandler:(void (^)(id error))handler {
    _badgeCount = count;
    if (handler) handler(nil);
}
- (void)requestAuthorizationWithOptions:(NSUInteger)options
    completionHandler:
        (void (^)(BOOL granted, id error))handler {
    (void)options;
    if (handler) handler(NO, nil);
}
- (void)getNotificationSettingsWithCompletionHandler:
    (void (^)(UNNotificationSettings *settings))handler {
    if (handler) {
        handler([[UNNotificationSettings alloc] init]);
    }
}
- (void)getPendingNotificationRequestsWithCompletionHandler:
    (void (^)(NSArray *requests))handler {
    if (handler) handler([NSArray array]);
}
- (void)getDeliveredNotificationsWithCompletionHandler:
    (void (^)(NSArray *notifications))handler {
    if (handler) handler([NSArray array]);
}
- (void)getNotificationCategoriesWithCompletionHandler:
    (void (^)(NSSet *categories))handler {
    if (handler) handler(_categories);
}
- (void)removeAllPendingNotificationRequests {}
- (void)removeAllDeliveredNotifications {}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<UNUserNotificationCenter: badge=%ld>",
        (long)_badgeCount];
}
@end
