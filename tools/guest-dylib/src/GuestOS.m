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
