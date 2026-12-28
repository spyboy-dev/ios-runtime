#ifndef GUESTIAD_H
#define GUESTIAD_H
#import "GuestFoundation.h"

@interface ADClient : NSObject {
@public
    NSUInteger _segmentCount;
    BOOL _replaceExisting;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)segmentCount;
- (void)setSegmentCount:(NSUInteger)value;
- (BOOL)replaceExisting;
- (void)setReplaceExisting:(BOOL)value;
- (NSString *)description;
@end

#endif
