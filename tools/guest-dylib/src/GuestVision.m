#import "GuestVision.h"

@implementation VNCircle
// Center and diameter held real as supplied;
// containment is plain circle geometry.
- (id)init {
    self = [super init];
    if (self) {
        _centerX = 0;
        _centerY = 0;
        _diameter = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)initWithCenterX:(double)x
              centerY:(double)y
             diameter:(double)diameter {
    self = [super init];
    if (self) {
        _centerX = x;
        _centerY = y;
        _diameter = diameter;
    }
    return self;
}
- (double)centerX { return _centerX; }
- (double)centerY { return _centerY; }
- (double)diameter { return _diameter; }
- (BOOL)containsPointX:(double)x y:(double)y {
    double dx = x - _centerX;
    double dy = y - _centerY;
    double radius = _diameter / 2.0;
    return dx * dx + dy * dy <= radius * radius;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNCircle: diameter=%f>", _diameter];
}
@end
