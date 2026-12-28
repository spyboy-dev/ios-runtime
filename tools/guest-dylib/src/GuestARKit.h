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

#endif
