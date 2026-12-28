#import "GuestVisionKit.h"

@implementation VNDocumentCameraScan
// Page count and complete flag held real. No document is scanned.
- (id)init {
    self = [super init];
    if (self) { _pageCount = 0; _isComplete = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)pageCount { return _pageCount; }
- (void)setPageCount:(NSUInteger)value {
    _pageCount = value;
}
- (BOOL)isComplete { return _isComplete; }
- (void)setIsComplete:(BOOL)value {
    _isComplete = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNDocumentCameraScan: page_count=%lu>", (unsigned long)_pageCount];
}
@end
