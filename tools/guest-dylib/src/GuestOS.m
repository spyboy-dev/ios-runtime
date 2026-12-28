#import "GuestOS.h"

@implementation OSLog
// Enabled and signposts-enabled held real. No log is emitted to the system.
- (id)init {
    self = [super init];
    if (self) { _enabled = 0; _signpostsEnabled = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)enabled { return _enabled; }
- (void)setEnabled:(BOOL)value {
    _enabled = value;
}
- (BOOL)signpostsEnabled { return _signpostsEnabled; }
- (void)setSignpostsEnabled:(BOOL)value {
    _signpostsEnabled = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<OSLog: enabled=%d>", _enabled];
}
@end

@implementation OS_object
// Retain count and disposed held real. No system object is retained or disposed.
- (id)init {
    self = [super init];
    if (self) { _retainCount = 1; _disposed = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)retainCount { return _retainCount; }
- (void)setRetainCount:(NSInteger)value {
    _retainCount = value;
}
- (BOOL)disposed { return _disposed; }
- (void)setDisposed:(BOOL)value {
    _disposed = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<OS_object: retainCount=%ld>", (long)_retainCount];
}
@end
