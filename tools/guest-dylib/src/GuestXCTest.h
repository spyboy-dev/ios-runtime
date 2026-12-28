#ifndef GUESTXCTEST_H
#define GUESTXCTEST_H
#import "GuestFoundation.h"

@interface XCTApplicationLaunchMetric : NSObject {
@public
    NSUInteger _launchCount;
    NSUInteger _animationWaitCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)launchCount;
- (void)setLaunchCount:(NSUInteger)value;
- (NSUInteger)animationWaitCount;
- (void)setAnimationWaitCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface XCTAttachment : NSObject {
@public
    NSInteger _lifetime;
    NSInteger _payloadSize;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)lifetime;
- (void)setLifetime:(NSInteger)value;
- (NSInteger)payloadSize;
- (void)setPayloadSize:(NSInteger)value;
- (NSString *)description;
@end

#endif
