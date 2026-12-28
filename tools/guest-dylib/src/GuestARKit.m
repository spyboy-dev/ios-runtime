#import "GuestARKit.h"

@implementation ARAnchor
// Name and identifier held real. No AR session runs, nothing tracked.
- (id)init {
    self = [super init];
    if (self) { _name = @""; _identifier = @""; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)name { return _name; }
- (void)setName:(NSString *)value {
    _name = value;
}
- (NSString *)identifier { return _identifier; }
- (void)setIdentifier:(NSString *)value {
    _identifier = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARAnchor: name=%@>", _name];
}
@end

@implementation ARBody2D
// Joint count and tracked held real. No body detected, no skeleton estimated.
- (id)init {
    self = [super init];
    if (self) { _skeletonJointCount = 0; _tracked = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)skeletonJointCount { return _skeletonJointCount; }
- (void)setSkeletonJointCount:(NSInteger)value {
    _skeletonJointCount = value;
}
- (BOOL)tracked { return _tracked; }
- (void)setTracked:(BOOL)value {
    _tracked = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARBody2D: skeletonJointCount=%ld>",
        (long)_skeletonJointCount];
}
@end
