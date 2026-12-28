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

@interface VSAccountManagerResult : NSObject {
@public
    BOOL _cancelled;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (void)cancel;
- (BOOL)isCancelled;
- (NSString *)description;
@end
@interface VSAccountMetadata : NSObject {
@public
    NSString *_accountProviderIdentifier;
    id _accountProviderResponse;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)accountProviderIdentifier;
- (void)setAccountProviderIdentifier:(NSString *)identifier;
- (id)accountProviderResponse;
- (void)setAccountProviderResponse:(id)response;
- (id)SAMLAttributeQueryResponse;
- (id)authenticationExpirationDate;
- (id)verificationData;
- (NSString *)description;
@end
@interface VSAccountMetadataRequest : NSObject {
@public
    NSString *_channelIdentifier;
    NSString *_localizedVideoTitle;
    BOOL _forceAuthentication;
    BOOL _interruptionAllowed;
    BOOL _includeAccountProviderIdentifier;
    BOOL _includeAuthenticationExpirationDate;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)channelIdentifier;
- (void)setChannelIdentifier:(NSString *)identifier;
- (NSString *)localizedVideoTitle;
- (void)setLocalizedVideoTitle:(NSString *)title;
- (BOOL)forceAuthentication;
- (void)setForceAuthentication:(BOOL)force;
- (BOOL)interruptionAllowed;
- (void)setInterruptionAllowed:(BOOL)allowed;
- (BOOL)includeAccountProviderIdentifier;
- (void)setIncludeAccountProviderIdentifier:(BOOL)include;
- (BOOL)includeAuthenticationExpirationDate;
- (void)setIncludeAuthenticationExpirationDate:(BOOL)include;
- (NSString *)description;
@end
@interface VSAccountProviderResponse : NSObject {
@public
    NSString *_authenticationScheme;
    NSString *_body;
    NSInteger _status;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)authenticationScheme;
- (void)setAuthenticationScheme:(NSString *)scheme;
- (NSString *)body;
- (void)setBody:(NSString *)body;
- (NSInteger)status;
- (void)setStatus:(NSInteger)status;
- (NSString *)description;
@end
@interface VSAppleSubscription : NSObject {
@public
    NSString *_customerID;
    NSArray *_productCodes;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithCustomerID:(NSString *)customerID
            productCodes:(NSArray *)productCodes;
- (NSString *)customerID;
- (NSArray *)productCodes;
- (NSString *)description;
@end
@interface VSSubscription : NSObject {
@public
    NSString *_billingIdentifier;
    NSInteger _accessLevel;
    NSArray *_tierIdentifiers;
    id _expirationDate;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)billingIdentifier;
- (void)setBillingIdentifier:(NSString *)identifier;
- (NSInteger)accessLevel;
- (void)setAccessLevel:(NSInteger)level;
- (NSArray *)tierIdentifiers;
- (void)setTierIdentifiers:(NSArray *)tiers;
- (id)expirationDate;
- (void)setExpirationDate:(id)date;
- (NSString *)description;
@end
#endif
