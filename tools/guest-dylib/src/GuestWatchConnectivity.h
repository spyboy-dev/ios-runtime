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

@interface WCSessionFileTransfer : NSObject {
@public
    double _progress;
    NSUInteger _cancelCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)progress;
- (void)setProgress:(double)value;
- (NSUInteger)cancelCount;
- (void)setCancelCount:(NSUInteger)value;
- (void)cancel;
- (NSString *)description;
@end

@interface WCSessionUserInfoTransfer : NSObject {
@public
    NSUInteger _userInfoCount;
    BOOL _isTransferring;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)userInfoCount;
- (void)setUserInfoCount:(NSUInteger)value;
- (BOOL)isTransferring;
- (void)setIsTransferring:(BOOL)value;
- (NSString *)description;
@end

#endif
