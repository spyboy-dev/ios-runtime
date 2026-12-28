#ifndef GUESTVISIONKIT_H
#define GUESTVISIONKIT_H
#import "GuestFoundation.h"

@interface VNDocumentCameraScan : NSObject {
@public
    NSUInteger _pageCount;
    BOOL _isComplete;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)pageCount;
- (void)setPageCount:(NSUInteger)value;
- (BOOL)isComplete;
- (void)setIsComplete:(BOOL)value;
- (NSString *)description;
@end

#endif
