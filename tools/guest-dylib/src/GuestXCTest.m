#import "GuestXCTest.h"

@implementation XCTApplicationLaunchMetric
// Launch count and animation wait count held real. No app is launched or measured.
- (id)init {
    self = [super init];
    if (self) { _launchCount = 0; _animationWaitCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)launchCount { return _launchCount; }
- (void)setLaunchCount:(NSUInteger)value {
    _launchCount = value;
}
- (NSUInteger)animationWaitCount { return _animationWaitCount; }
- (void)setAnimationWaitCount:(NSUInteger)value {
    _animationWaitCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTApplicationLaunchMetric: launch_count=%lu>", (unsigned long)_launchCount];
}
@end

@implementation XCTAttachment
// Lifetime and payload size held real. No attachment data is stored.
- (id)init {
    self = [super init];
    if (self) { _lifetime = 0; _payloadSize = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)lifetime { return _lifetime; }
- (void)setLifetime:(NSInteger)value {
    _lifetime = value;
}
- (NSInteger)payloadSize { return _payloadSize; }
- (void)setPayloadSize:(NSInteger)value {
    _payloadSize = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTAttachment: lifetime=%ld>", (long)_lifetime];
}
@end

@implementation XCTCPUMetric
// Sample count and signpost flag held real. No CPU is sampled or measured.
- (id)init {
    self = [super init];
    if (self) { _sampleCount = 0; _isSignpost = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)sampleCount { return _sampleCount; }
- (void)setSampleCount:(NSUInteger)value {
    _sampleCount = value;
}
- (BOOL)isSignpost { return _isSignpost; }
- (void)setIsSignpost:(BOOL)value {
    _isSignpost = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTCPUMetric: sample_count=%lu>", (unsigned long)_sampleCount];
}
@end

@implementation XCTContext
// Activity count and attachment count held real. No test activity is run.
- (id)init {
    self = [super init];
    if (self) { _activityCount = 0; _attachmentCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)activityCount { return _activityCount; }
- (void)setActivityCount:(NSUInteger)value {
    _activityCount = value;
}
- (NSUInteger)attachmentCount { return _attachmentCount; }
- (void)setAttachmentCount:(NSUInteger)value {
    _attachmentCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTContext: activity_count=%lu>", (unsigned long)_activityCount];
}
@end
