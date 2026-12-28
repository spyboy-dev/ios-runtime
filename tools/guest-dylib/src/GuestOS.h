#ifndef GUESTOS_H
#define GUESTOS_H
#import "GuestFoundation.h"

@interface OSLog : NSObject {
@public
    BOOL _enabled;
    BOOL _signpostsEnabled;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)value;
- (BOOL)signpostsEnabled;
- (void)setSignpostsEnabled:(BOOL)value;
- (NSString *)description;
@end

@interface OS_object : NSObject {
@public
    NSInteger _retainCount;
    BOOL _disposed;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)retainCount;
- (void)setRetainCount:(NSInteger)value;
- (BOOL)disposed;
- (void)setDisposed:(BOOL)value;
- (NSString *)description;
@end

#endif
