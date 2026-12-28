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
