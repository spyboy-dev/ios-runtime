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
