#import "GuestVideoSubscriberAccount.h"

@implementation VSAccountApplicationProvider
// Localized display name and identifier held real as
// supplied; no provider account is contacted.
- (id)init {
    self = [super init];
    if (self) {
        _localizedDisplayName = @"";
        _identifier = @"";
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)initWithLocalizedDisplayName:(NSString *)name
                        identifier:(NSString *)identifier {
    self = [super init];
    if (self) {
        _localizedDisplayName = name;
        _identifier = identifier;
    }
    return self;
}
- (NSString *)localizedDisplayName {
    return _localizedDisplayName;
}
- (NSString *)identifier { return _identifier; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VSAccountApplicationProvider: identifier=%@ "
        @"name=%@>",
        _identifier, _localizedDisplayName];
}
@end

@implementation VSAccountManager
// Delegate and enqueued count held real. Access status
// answers not-determined and metadata requests answer
// no result: no sign-in or fetch is faked.
- (id)init {
    self = [super init];
    if (self) {
        _delegate = nil;
        _enqueuedRequests = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)delegate { _delegate = delegate; }
- (NSUInteger)enqueuedRequests { return _enqueuedRequests; }
- (void)checkAccessStatusWithOptions:(NSUInteger)options
    completionHandler:
        (void (^)(NSInteger status, id error))handler {
    (void)options;
    if (handler) handler(0, nil);
}
- (void)enqueueAccountMetadataRequest:(id)request
    completionHandler:
        (void (^)(id result, id error))handler {
    (void)request;
    _enqueuedRequests++;
    if (handler) handler(nil, nil);
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VSAccountManager: enqueued=%lu>",
        (unsigned long)_enqueuedRequests];
}
@end

@implementation VSAccountManagerResult
// Cancellation held real; no account request is run
// or completed here.
- (id)init {
    self = [super init];
    if (self) { _cancelled = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (void)cancel { _cancelled = YES; }
- (BOOL)isCancelled { return _cancelled; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VSAccountManagerResult: cancelled=%d>",
        (int)_cancelled];
}
@end

@implementation VSAccountMetadata
// Provider identifier and response held real as
// supplied. No SAML answer, expiration date or
// verification data is invented: all stay nil.
- (id)init {
    self = [super init];
    if (self) {
        _accountProviderIdentifier = @"";
        _accountProviderResponse = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)accountProviderIdentifier {
    return _accountProviderIdentifier;
}
- (void)setAccountProviderIdentifier:(NSString *)identifier {
    _accountProviderIdentifier = identifier;
}
- (id)accountProviderResponse {
    return _accountProviderResponse;
}
- (void)setAccountProviderResponse:(id)response {
    _accountProviderResponse = response;
}
- (id)SAMLAttributeQueryResponse { return nil; }
- (id)authenticationExpirationDate { return nil; }
- (id)verificationData { return nil; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VSAccountMetadata: provider=%@>",
        _accountProviderIdentifier];
}
@end

@implementation VSAccountMetadataRequest
// Channel, title and option flags held real as set.
// The request is never sent and no authentication is
// presented here.
- (id)init {
    self = [super init];
    if (self) {
        _channelIdentifier = @"";
        _localizedVideoTitle = @"";
        _forceAuthentication = NO;
        _interruptionAllowed = NO;
        _includeAccountProviderIdentifier = NO;
        _includeAuthenticationExpirationDate = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)channelIdentifier {
    return _channelIdentifier;
}
- (void)setChannelIdentifier:(NSString *)identifier {
    _channelIdentifier = identifier;
}
- (NSString *)localizedVideoTitle {
    return _localizedVideoTitle;
}
- (void)setLocalizedVideoTitle:(NSString *)title {
    _localizedVideoTitle = title;
}
- (BOOL)forceAuthentication { return _forceAuthentication; }
- (void)setForceAuthentication:(BOOL)force {
    _forceAuthentication = force;
}
- (BOOL)interruptionAllowed { return _interruptionAllowed; }
- (void)setInterruptionAllowed:(BOOL)allowed {
    _interruptionAllowed = allowed;
}
- (BOOL)includeAccountProviderIdentifier {
    return _includeAccountProviderIdentifier;
}
- (void)setIncludeAccountProviderIdentifier:(BOOL)include {
    _includeAccountProviderIdentifier = include;
}
- (BOOL)includeAuthenticationExpirationDate {
    return _includeAuthenticationExpirationDate;
}
- (void)setIncludeAuthenticationExpirationDate:(BOOL)include {
    _includeAuthenticationExpirationDate = include;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VSAccountMetadataRequest: channel=%@>",
        _channelIdentifier];
}
@end

@implementation VSAccountProviderResponse
// Scheme, body and status held real as supplied; no
// provider response is fetched or authenticated here.
- (id)init {
    self = [super init];
    if (self) {
        _authenticationScheme = @"";
        _body = @"";
        _status = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)authenticationScheme {
    return _authenticationScheme;
}
- (void)setAuthenticationScheme:(NSString *)scheme {
    _authenticationScheme = scheme;
}
- (NSString *)body { return _body; }
- (void)setBody:(NSString *)body { _body = body; }
- (NSInteger)status { return _status; }
- (void)setStatus:(NSInteger)status { _status = status; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VSAccountProviderResponse: status=%ld>",
        (long)_status];
}
@end

@implementation VSAppleSubscription
// Customer ID and product codes held real as supplied;
// no subscription is purchased or verified here.
- (id)init {
    self = [super init];
    if (self) {
        _customerID = @"";
        _productCodes = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)initWithCustomerID:(NSString *)customerID
            productCodes:(NSArray *)productCodes {
    self = [super init];
    if (self) {
        _customerID = customerID;
        _productCodes = productCodes;
    }
    return self;
}
- (NSString *)customerID { return _customerID; }
- (NSArray *)productCodes { return _productCodes; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VSAppleSubscription: customer=%@>",
        _customerID];
}
@end

@implementation VSSubscription
// Billing identifier, access level, tiers and
// expiration held real as set; no entitlement is
// granted or checked here.
- (id)init {
    self = [super init];
    if (self) {
        _billingIdentifier = @"";
        _accessLevel = 0;
        _tierIdentifiers = nil;
        _expirationDate = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)billingIdentifier { return _billingIdentifier; }
- (void)setBillingIdentifier:(NSString *)identifier {
    _billingIdentifier = identifier;
}
- (NSInteger)accessLevel { return _accessLevel; }
- (void)setAccessLevel:(NSInteger)level {
    _accessLevel = level;
}
- (NSArray *)tierIdentifiers { return _tierIdentifiers; }
- (void)setTierIdentifiers:(NSArray *)tiers {
    _tierIdentifiers = tiers;
}
- (id)expirationDate { return _expirationDate; }
- (void)setExpirationDate:(id)date {
    _expirationDate = date;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VSSubscription: billing=%@ level=%ld>",
        _billingIdentifier, (long)_accessLevel];
}
@end

@implementation VSSubscriptionRegistrationCenter
// Current subscription held real as set; registering
// it grants no entitlement and contacts no service.
- (id)init {
    self = [super init];
    if (self) { _currentSubscription = nil; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
+ (id)defaultSubscriptionRegistrationCenter {
    static VSSubscriptionRegistrationCenter *center = nil;
    if (!center) {
        center = [[VSSubscriptionRegistrationCenter alloc]
            init];
    }
    return center;
}
- (id)currentSubscription { return _currentSubscription; }
- (void)setCurrentSubscription:(id)subscription {
    _currentSubscription = subscription;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VSSubscriptionRegistrationCenter: current=%@>",
        _currentSubscription ? @"set" : @"none"];
}
@end

@implementation VSUserAccount
// Identifiers, account type and flags held real as
// set; no account is signed in or trusted here.
- (id)init {
    self = [super init];
    if (self) {
        _identifier = @"";
        _accountProviderIdentifier = @"";
        _billingIdentifier = @"";
        _accountType = 0;
        _signedOut = NO;
        _requiresSystemTrust = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)identifier { return _identifier; }
- (void)setIdentifier:(NSString *)identifier {
    _identifier = identifier;
}
- (NSString *)accountProviderIdentifier {
    return _accountProviderIdentifier;
}
- (void)setAccountProviderIdentifier:(NSString *)identifier {
    _accountProviderIdentifier = identifier;
}
- (NSString *)billingIdentifier { return _billingIdentifier; }
- (void)setBillingIdentifier:(NSString *)identifier {
    _billingIdentifier = identifier;
}
- (NSInteger)accountType { return _accountType; }
- (void)setAccountType:(NSInteger)type {
    _accountType = type;
}
- (BOOL)isSignedOut { return _signedOut; }
- (void)setSignedOut:(BOOL)signedOut {
    _signedOut = signedOut;
}
- (BOOL)requiresSystemTrust { return _requiresSystemTrust; }
- (void)setRequiresSystemTrust:(BOOL)trust {
    _requiresSystemTrust = trust;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VSUserAccount: identifier=%@ type=%ld>",
        _identifier, (long)_accountType];
}
@end

@implementation VSUserAccountManager
// Query and update counts held real. Queries answer
// no accounts and updates change nothing: no account
// service is contacted or faked.
- (id)init {
    self = [super init];
    if (self) {
        _queryCount = 0;
        _updateCount = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
+ (id)sharedUserAccountManager {
    static VSUserAccountManager *manager = nil;
    if (!manager) {
        manager = [[VSUserAccountManager alloc] init];
    }
    return manager;
}
- (NSUInteger)queryCount { return _queryCount; }
- (NSUInteger)updateCount { return _updateCount; }
- (void)queryUserAccountsWithOptions:(id)options
    completion:(void (^)(id accounts, id error))completion {
    (void)options;
    _queryCount++;
    if (completion) completion(nil, nil);
}
- (void)updateUserAccount:(id)account
    completion:(void (^)(id error))completion {
    (void)account;
    _updateCount++;
    if (completion) completion(nil);
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VSUserAccountManager: queries=%lu updates=%lu>",
        (unsigned long)_queryCount,
        (unsigned long)_updateCount];
}
@end
