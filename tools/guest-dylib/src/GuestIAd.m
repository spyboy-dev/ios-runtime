#import "GuestIAd.h"

@implementation ADClient
// Segment count and replace-existing held real. No ad attribution is fetched.
- (id)init {
    self = [super init];
    if (self) { _segmentCount = 0; _replaceExisting = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)segmentCount { return _segmentCount; }
- (void)setSegmentCount:(NSUInteger)value {
    _segmentCount = value;
}
- (BOOL)replaceExisting { return _replaceExisting; }
- (void)setReplaceExisting:(BOOL)value {
    _replaceExisting = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ADClient: segmentCount=%lu>", (unsigned long)_segmentCount];
}
@end
