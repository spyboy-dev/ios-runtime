#ifndef GUESTWATCHCONNECTIVITY_H
#define GUESTWATCHCONNECTIVITY_H
#import "GuestFoundation.h"

@interface WCSession : NSObject {
@public
    NSInteger _activationState;
    BOOL _isReachable;
    NSUInteger _activateCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)activationState;
- (void)setActivationState:(NSInteger)value;
- (BOOL)isReachable;
- (void)setIsReachable:(BOOL)value;
- (NSUInteger)activateCount;
- (void)setActivateCount:(NSUInteger)value;
- (BOOL)activate;
- (NSString *)description;
@end

@interface WCSessionFile : NSObject {
@public
    NSInteger _fileSize;
    NSUInteger _metadataCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)fileSize;
- (void)setFileSize:(NSInteger)value;
- (NSUInteger)metadataCount;
- (void)setMetadataCount:(NSUInteger)value;
- (NSString *)description;
@end

#endif
