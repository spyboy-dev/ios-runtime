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
