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
