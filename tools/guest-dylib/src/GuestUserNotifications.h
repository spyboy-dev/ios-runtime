// GuestUserNotifications: the guest UserNotifications
// dylib. UNNotificationTrigger and
// UNCalendarNotificationTrigger implemented in guest
// code (GuestUserNotifications.m), shipping as a real
// arm64 Mach-O dylib in the guest system image at
// /System/Library/Frameworks/UserNotifications.framework,
// so guest apps bind their imports into guest code
// under its true framework origin, never UIKit.
//
// Repeats flag and date-matching components held real.
// No notification is scheduled and no next trigger
// date is faked.
#ifndef GUEST_USER_NOTIFICATIONS_H
#define GUEST_USER_NOTIFICATIONS_H

#import "GuestFoundation.h"

@class NSDate;
@class NSDateComponents;

@interface UNNotificationTrigger : NSObject {
@public
    BOOL _repeats;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)repeats;
- (NSString *)description;
@end

@interface UNCalendarNotificationTrigger : UNNotificationTrigger {
@public
    NSDateComponents *_dateComponents;
}
+ (UNCalendarNotificationTrigger *)
    triggerWithDateMatchingComponents:(NSDateComponents *)components
                              repeats:(BOOL)repeats;
- (id)initWithDateMatchingComponents:(NSDateComponents *)components
                             repeats:(BOOL)repeats;
- (NSDateComponents *)dateComponents;
- (NSDate *)nextTriggerDate;
- (NSString *)description;
@end

#endif
