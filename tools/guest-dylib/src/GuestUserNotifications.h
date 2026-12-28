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
@class NSNumber;
@class CLRegion;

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

@interface UNLocationNotificationTrigger : UNNotificationTrigger {
@public
    CLRegion *_region;
}
+ (UNLocationNotificationTrigger *)
    triggerWithRegion:(CLRegion *)region repeats:(BOOL)repeats;
- (id)initWithRegion:(CLRegion *)region repeats:(BOOL)repeats;
- (CLRegion *)region;
- (NSString *)description;
@end

@interface UNNotificationContent : NSObject {
@public
    NSString *_title;
    NSString *_subtitle;
    NSString *_body;
    NSNumber *_badge;
    NSString *_threadIdentifier;
    NSString *_categoryIdentifier;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)title;
- (NSString *)subtitle;
- (NSString *)body;
- (NSNumber *)badge;
- (NSString *)threadIdentifier;
- (NSString *)categoryIdentifier;
- (NSString *)description;
@end

@interface UNMutableNotificationContent : UNNotificationContent
- (void)setTitle:(NSString *)title;
- (void)setSubtitle:(NSString *)subtitle;
- (void)setBody:(NSString *)body;
- (void)setBadge:(NSNumber *)badge;
- (void)setThreadIdentifier:(NSString *)identifier;
- (void)setCategoryIdentifier:(NSString *)identifier;
@end

@class UNNotificationRequest;

@interface UNNotification : NSObject {
@public
    UNNotificationRequest *_request;
    NSDate *_date;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (UNNotificationRequest *)request;
- (NSDate *)date;
- (NSString *)description;
@end

@interface UNNotificationAction : NSObject {
@public
    NSString *_identifier;
    NSString *_title;
    NSUInteger _options;
}
+ (UNNotificationAction *)
    actionWithIdentifier:(NSString *)identifier
                   title:(NSString *)title
                 options:(NSUInteger)options;
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)identifier;
- (NSString *)title;
- (NSUInteger)options;
- (NSString *)description;
@end

@class NSURL;
@class NSDictionary;
@class NSError;

@interface UNNotificationActionIcon : NSObject {
@public
    NSString *_systemImageName;
    NSString *_templateImageName;
}
+ (UNNotificationActionIcon *)
    iconWithSystemImageName:(NSString *)name;
+ (UNNotificationActionIcon *)
    iconWithTemplateImageName:(NSString *)name;
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)systemImageName;
- (NSString *)templateImageName;
- (NSString *)description;
@end

@interface UNNotificationAttachment : NSObject {
@public
    NSString *_identifier;
    NSURL *_url;
}
+ (UNNotificationAttachment *)
    attachmentWithIdentifier:(NSString *)identifier
                         URL:(NSURL *)url
                     options:(NSDictionary *)options
                       error:(NSError **)error;
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)identifier;
- (NSURL *)URL;
- (NSString *)type;
- (NSString *)description;
@end

@interface UNNotificationAttributedMessageContext : NSObject {
@public
    id _sendMessageIntent;
    id _attributedContent;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithSendMessageIntent:(id)intent
              attributedContent:(id)content;
- (id)sendMessageIntent;
- (id)attributedContent;
- (NSString *)description;
@end

@class NSArray;

@interface UNNotificationCategory : NSObject {
@public
    NSString *_identifier;
    NSArray *_actions;
    NSArray *_intentIdentifiers;
    NSString *_hiddenPreviewsBodyPlaceholder;
    NSString *_categorySummaryFormat;
    NSUInteger _options;
}
+ (UNNotificationCategory *)
    categoryWithIdentifier:(NSString *)identifier
                   actions:(NSArray *)actions
         intentIdentifiers:(NSArray *)intentIdentifiers
                   options:(NSUInteger)options;
+ (UNNotificationCategory *)
    categoryWithIdentifier:(NSString *)identifier
                   actions:(NSArray *)actions
         intentIdentifiers:(NSArray *)intentIdentifiers
hiddenPreviewsBodyPlaceholder:(NSString *)placeholder
                   options:(NSUInteger)options;
+ (UNNotificationCategory *)
    categoryWithIdentifier:(NSString *)identifier
                   actions:(NSArray *)actions
         intentIdentifiers:(NSArray *)intentIdentifiers
hiddenPreviewsBodyPlaceholder:(NSString *)placeholder
     categorySummaryFormat:(NSString *)summaryFormat
                   options:(NSUInteger)options;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithIdentifier:(NSString *)identifier
                 actions:(NSArray *)actions
       intentIdentifiers:(NSArray *)intentIdentifiers
                 options:(NSUInteger)options;
- (id)initWithIdentifier:(NSString *)identifier
                 actions:(NSArray *)actions
       intentIdentifiers:(NSArray *)intentIdentifiers
hiddenPreviewsBodyPlaceholder:(NSString *)placeholder
                 options:(NSUInteger)options;
- (id)initWithIdentifier:(NSString *)identifier
                 actions:(NSArray *)actions
       intentIdentifiers:(NSArray *)intentIdentifiers
hiddenPreviewsBodyPlaceholder:(NSString *)placeholder
   categorySummaryFormat:(NSString *)summaryFormat
                 options:(NSUInteger)options;
- (NSString *)identifier;
- (NSArray *)actions;
- (NSArray *)intentIdentifiers;
- (NSString *)hiddenPreviewsBodyPlaceholder;
- (NSString *)categorySummaryFormat;
- (NSUInteger)options;
- (NSString *)description;
@end

@interface UNNotificationRequest : NSObject {
@public
    NSString *_identifier;
    UNNotificationContent *_content;
    UNNotificationTrigger *_trigger;
}
+ (UNNotificationRequest *)
    requestWithIdentifier:(NSString *)identifier
                  content:(UNNotificationContent *)content
                  trigger:(UNNotificationTrigger *)trigger;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithIdentifier:(NSString *)identifier
                 content:(UNNotificationContent *)content
                 trigger:(UNNotificationTrigger *)trigger;
- (NSString *)identifier;
- (UNNotificationContent *)content;
- (UNNotificationTrigger *)trigger;
- (NSString *)description;
@end

@interface UNNotificationResponse : NSObject {
@public
    UNNotification *_notification;
    NSString *_actionIdentifier;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (UNNotification *)notification;
- (NSString *)actionIdentifier;
- (id)targetScene;
- (NSString *)description;
@end


typedef void (^UNNotificationContentHandler)(
    UNNotificationContent *content);

@interface UNNotificationServiceExtension : NSObject {
@public
    UNNotificationRequest *_lastRequest;
    BOOL _timeExpired;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (void)didReceiveNotificationRequest:
        (UNNotificationRequest *)request
    withContentHandler:
        (UNNotificationContentHandler)contentHandler;
- (void)serviceExtensionTimeWillExpire;
- (NSString *)description;
@end

@interface UNNotificationSettings : NSObject {
@public
    NSInteger _authorizationStatus;
    NSInteger _alertSetting;
    NSInteger _alertStyle;
    NSInteger _badgeSetting;
    NSInteger _soundSetting;
    NSInteger _lockScreenSetting;
    NSInteger _notificationCenterSetting;
    NSInteger _carPlaySetting;
    NSInteger _criticalAlertSetting;
    NSInteger _announcementSetting;
    NSInteger _timeSensitiveSetting;
    NSInteger _scheduledDeliverySetting;
    NSInteger _directMessagesSetting;
    NSInteger _showPreviewsSetting;
    BOOL _providesAppNotificationSettings;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)authorizationStatus;
- (NSInteger)alertSetting;
- (NSInteger)alertStyle;
- (NSInteger)badgeSetting;
- (NSInteger)soundSetting;
- (NSInteger)lockScreenSetting;
- (NSInteger)notificationCenterSetting;
- (NSInteger)carPlaySetting;
- (NSInteger)criticalAlertSetting;
- (NSInteger)announcementSetting;
- (NSInteger)timeSensitiveSetting;
- (NSInteger)scheduledDeliverySetting;
- (NSInteger)directMessagesSetting;
- (NSInteger)showPreviewsSetting;
- (BOOL)providesAppNotificationSettings;
- (NSString *)description;
@end


@interface UNNotificationSound : NSObject {
@public
    NSString *_name;
    BOOL _critical;
    double _audioVolume;
}
+ (UNNotificationSound *)defaultSound;
+ (UNNotificationSound *)soundNamed:(NSString *)name;
+ (UNNotificationSound *)criticalSoundNamed:(NSString *)name;
+ (UNNotificationSound *)criticalSoundNamed:(NSString *)name
    withAudioVolume:(double)volume;
+ (UNNotificationSound *)defaultCriticalSound;
+ (UNNotificationSound *)
    defaultCriticalSoundWithAudioVolume:(double)volume;
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)name;
- (BOOL)critical;
- (double)audioVolume;
- (NSString *)description;
@end

@interface UNPushNotificationTrigger : UNNotificationTrigger
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)description;
@end


@interface UNTextInputNotificationAction : UNNotificationAction {
@public
    NSString *_textInputButtonTitle;
    NSString *_textInputPlaceholder;
    id _icon;
}
+ (UNTextInputNotificationAction *)
    actionWithIdentifier:(NSString *)identifier
                   title:(NSString *)title
                 options:(NSUInteger)options
    textInputButtonTitle:(NSString *)textInputButtonTitle
textInputPlaceholder:(NSString *)textInputPlaceholder;
+ (UNTextInputNotificationAction *)
    actionWithIdentifier:(NSString *)identifier
                   title:(NSString *)title
                 options:(NSUInteger)options
                    icon:(id)icon
    textInputButtonTitle:(NSString *)textInputButtonTitle
textInputPlaceholder:(NSString *)textInputPlaceholder;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithIdentifier:(NSString *)identifier
                   title:(NSString *)title
                 options:(NSUInteger)options
    textInputButtonTitle:(NSString *)textInputButtonTitle
textInputPlaceholder:(NSString *)textInputPlaceholder;
- (id)initWithIdentifier:(NSString *)identifier
                   title:(NSString *)title
                 options:(NSUInteger)options
                    icon:(id)icon
    textInputButtonTitle:(NSString *)textInputButtonTitle
textInputPlaceholder:(NSString *)textInputPlaceholder;
- (NSString *)textInputButtonTitle;
- (NSString *)textInputPlaceholder;
- (id)icon;
- (NSString *)description;
@end

@interface UNTextInputNotificationResponse : UNNotificationResponse {
@public
    NSString *_userText;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)userText;
- (NSString *)description;
@end

@interface UNTimeIntervalNotificationTrigger
    : UNNotificationTrigger {
@public
    double _timeInterval;
}
+ (UNTimeIntervalNotificationTrigger *)
    triggerWithTimeInterval:(double)timeInterval
                    repeats:(BOOL)repeats;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithTimeInterval:(double)timeInterval
                   repeats:(BOOL)repeats;
- (double)timeInterval;
- (NSDate *)nextTriggerDate;
- (NSString *)description;
@end

@class NSSet;

@interface UNUserNotificationCenter : NSObject {
@public
    id _delegate;
    NSSet *_categories;
    NSInteger _badgeCount;
}
+ (UNUserNotificationCenter *)currentNotificationCenter;
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (void)setNotificationCategories:(NSSet *)categories;
- (NSSet *)notificationCategories;
- (BOOL)supportsContentExtensions;
- (NSInteger)badgeCount;
- (void)setBadgeCount:(NSInteger)count
    withCompletionHandler:(void (^)(id error))handler;
- (void)requestAuthorizationWithOptions:(NSUInteger)options
    completionHandler:
        (void (^)(BOOL granted, id error))handler;
- (void)getNotificationSettingsWithCompletionHandler:
    (void (^)(UNNotificationSettings *settings))handler;
- (void)getPendingNotificationRequestsWithCompletionHandler:
    (void (^)(NSArray *requests))handler;
- (void)getDeliveredNotificationsWithCompletionHandler:
    (void (^)(NSArray *notifications))handler;
- (void)getNotificationCategoriesWithCompletionHandler:
    (void (^)(NSSet *categories))handler;
- (void)removeAllPendingNotificationRequests;
- (void)removeAllDeliveredNotifications;
- (NSString *)description;
@end

#endif
