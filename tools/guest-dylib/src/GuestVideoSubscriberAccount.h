// GuestVideoSubscriberAccount: the guest
// VideoSubscriberAccount dylib.
// VSAccountApplicationProvider and VSAccountManager
// implemented in guest code
// (GuestVideoSubscriberAccount.m), shipping as a real
// arm64 Mach-O dylib in the guest system image at
// /System/Library/Frameworks/VideoSubscriberAccount.framework,
// so guest apps bind their imports into guest code
// under its true framework origin, never UIKit.
//
// Display name, identifier, delegate and enqueued
// count held real. No sign-in is presented, no access
// is granted and no metadata is fetched.
#ifndef GUEST_VIDEO_SUBSCRIBER_ACCOUNT_H
#define GUEST_VIDEO_SUBSCRIBER_ACCOUNT_H

#import "GuestFoundation.h"

@interface VSAccountApplicationProvider : NSObject {
@public
    NSString *_localizedDisplayName;
    NSString *_identifier;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithLocalizedDisplayName:(NSString *)name
                        identifier:(NSString *)identifier;
- (NSString *)localizedDisplayName;
- (NSString *)identifier;
- (NSString *)description;
@end

@interface VSAccountManager : NSObject {
@public
    id _delegate;
    NSUInteger _enqueuedRequests;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)delegate;
- (void)setDelegate:(id)delegate;
- (NSUInteger)enqueuedRequests;
- (void)checkAccessStatusWithOptions:(NSUInteger)options
    completionHandler:
        (void (^)(NSInteger status, id error))handler;
- (void)enqueueAccountMetadataRequest:(id)request
    completionHandler:
        (void (^)(id result, id error))handler;
- (NSString *)description;
@end

#endif
