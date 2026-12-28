#ifndef GUESTARKIT_H
#define GUESTARKIT_H
#import "GuestFoundation.h"

@interface ARAnchor : NSObject {
@public
    NSString *_name;
    NSString *_identifier;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)name;
- (void)setName:(NSString *)value;
- (NSString *)identifier;
- (void)setIdentifier:(NSString *)value;
- (NSString *)description;
@end

@interface ARBody2D : NSObject {
@public
    NSInteger _skeletonJointCount;
    BOOL _tracked;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)skeletonJointCount;
- (void)setSkeletonJointCount:(NSInteger)value;
- (BOOL)tracked;
- (void)setTracked:(BOOL)value;
- (NSString *)description;
@end

@interface ARCamera : NSObject {
@public
    NSInteger _trackingState;
    NSInteger _trackingStateReason;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)trackingState;
- (void)setTrackingState:(NSInteger)value;
- (NSInteger)trackingStateReason;
- (void)setTrackingStateReason:(NSInteger)value;
- (NSString *)description;
@end

@interface ARCollaborationData : NSObject {
@public
    NSInteger _priority;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)priority;
- (void)setPriority:(NSInteger)value;
- (NSString *)description;
@end

#endif
