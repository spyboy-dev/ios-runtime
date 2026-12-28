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
