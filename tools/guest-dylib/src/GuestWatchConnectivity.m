#import "GuestWatchConnectivity.h"

@implementation WCSession
// Activation state and reachable held real; activate returns NO, no watch is messaged.
- (id)init {
    self = [super init];
    if (self) { _activationState = 0; _isReachable = NO; _activateCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)activationState { return _activationState; }
- (void)setActivationState:(NSInteger)value {
    _activationState = value;
}
- (BOOL)isReachable { return _isReachable; }
- (void)setIsReachable:(BOOL)value {
    _isReachable = value;
}
- (NSUInteger)activateCount { return _activateCount; }
- (void)setActivateCount:(NSUInteger)value {
    _activateCount = value;
}
- (BOOL)activate {
    _activateCount++;
    return NO;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WCSession: activation_state=%ld>", (long)_activationState];
}
@end

@implementation WCSessionFile
// File size and metadata count held real. No file is transferred.
- (id)init {
    self = [super init];
    if (self) { _fileSize = 0; _metadataCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)fileSize { return _fileSize; }
- (void)setFileSize:(NSInteger)value {
    _fileSize = value;
}
- (NSUInteger)metadataCount { return _metadataCount; }
- (void)setMetadataCount:(NSUInteger)value {
    _metadataCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WCSessionFile: file_size=%ld>", (long)_fileSize];
}
@end

@implementation WCSessionFileTransfer
// Progress and cancel count held real. No file is transferred.
- (id)init {
    self = [super init];
    if (self) { _progress = 0; _cancelCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)progress { return _progress; }
- (void)setProgress:(double)value {
    _progress = value;
}
- (NSUInteger)cancelCount { return _cancelCount; }
- (void)setCancelCount:(NSUInteger)value {
    _cancelCount = value;
}
- (void)cancel {
    _cancelCount++;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WCSessionFileTransfer: progress=%f>", _progress];
}
@end

@implementation WCSessionUserInfoTransfer
// User info count and transferring held real. Nothing is sent.
- (id)init {
    self = [super init];
    if (self) { _userInfoCount = 0; _isTransferring = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)userInfoCount { return _userInfoCount; }
- (void)setUserInfoCount:(NSUInteger)value {
    _userInfoCount = value;
}
- (BOOL)isTransferring { return _isTransferring; }
- (void)setIsTransferring:(BOOL)value {
    _isTransferring = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<WCSessionUserInfoTransfer: user_info_count=%lu>", (unsigned long)_userInfoCount];
}
@end
