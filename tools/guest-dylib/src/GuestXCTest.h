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

@interface XCTCPUMetric : NSObject {
@public
    NSUInteger _sampleCount;
    BOOL _isSignpost;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)sampleCount;
- (void)setSampleCount:(NSUInteger)value;
- (BOOL)isSignpost;
- (void)setIsSignpost:(BOOL)value;
- (NSString *)description;
@end

@interface XCTContext : NSObject {
@public
    NSUInteger _activityCount;
    NSUInteger _attachmentCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)activityCount;
- (void)setActivityCount:(NSUInteger)value;
- (NSUInteger)attachmentCount;
- (void)setAttachmentCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface XCTExpectedFailure : NSObject {
@public
    NSUInteger _matchCount;
    BOOL _isStrict;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)matchCount;
- (void)setMatchCount:(NSUInteger)value;
- (BOOL)isStrict;
- (void)setIsStrict:(BOOL)value;
- (NSString *)description;
@end

@interface XCTHitchMetric : NSObject {
@public
    NSUInteger _hitchCount;
    double _hitchRatio;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)hitchCount;
- (void)setHitchCount:(NSUInteger)value;
- (double)hitchRatio;
- (void)setHitchRatio:(double)value;
- (NSString *)description;
@end

@interface XCTIssueReference : NSObject {
@public
    NSUInteger _referenceCount;
    BOOL _isCompact;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)referenceCount;
- (void)setReferenceCount:(NSUInteger)value;
- (BOOL)isCompact;
- (void)setIsCompact:(BOOL)value;
- (NSString *)description;
@end

@interface XCTMeasureOptions : NSObject {
@public
    NSInteger _iterationCount;
    NSUInteger _measureCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)iterationCount;
- (void)setIterationCount:(NSInteger)value;
- (NSUInteger)measureCount;
- (void)setMeasureCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface XCTMemoryMetric : NSObject {
@public
    NSUInteger _sampleCount;
    NSInteger _peakBytes;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)sampleCount;
- (void)setSampleCount:(NSUInteger)value;
- (NSInteger)peakBytes;
- (void)setPeakBytes:(NSInteger)value;
- (NSString *)description;
@end

@interface XCTOSSignpostMetric : NSObject {
@public
    NSUInteger _signpostCount;
    NSUInteger _subsystemCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)signpostCount;
- (void)setSignpostCount:(NSUInteger)value;
- (NSUInteger)subsystemCount;
- (void)setSubsystemCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface XCTPerformanceMeasurement : NSObject {
@public
    NSUInteger _measurementCount;
    double _average;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)measurementCount;
- (void)setMeasurementCount:(NSUInteger)value;
- (double)average;
- (void)setAverage:(double)value;
- (NSString *)description;
@end

@interface XCTPerformanceMeasurementTimestamp : NSObject {
@public
    NSInteger _sequence;
    double _seconds;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)sequence;
- (void)setSequence:(NSInteger)value;
- (double)seconds;
- (void)setSeconds:(double)value;
- (NSString *)description;
@end

@interface XCTSourceCodeContext : NSObject {
@public
    NSUInteger _callStackCount;
    NSUInteger _locationCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)callStackCount;
- (void)setCallStackCount:(NSUInteger)value;
- (NSUInteger)locationCount;
- (void)setLocationCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface XCTSourceCodeFrame : NSObject {
@public
    NSInteger _frameIndex;
    NSUInteger _symbolCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)frameIndex;
- (void)setFrameIndex:(NSInteger)value;
- (NSUInteger)symbolCount;
- (void)setSymbolCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface XCTSourceCodeLocation : NSObject {
@public
    NSInteger _lineNumber;
    NSUInteger _fileCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)lineNumber;
- (void)setLineNumber:(NSInteger)value;
- (NSUInteger)fileCount;
- (void)setFileCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface XCTSourceCodeSymbolInfo : NSObject {
@public
    NSUInteger _symbolCount;
    NSUInteger _imageCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)symbolCount;
- (void)setSymbolCount:(NSUInteger)value;
- (NSUInteger)imageCount;
- (void)setImageCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface XCTWaiter : NSObject {
@public
    NSUInteger _fulfilledCount;
    NSInteger _timeoutSeconds;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)fulfilledCount;
- (void)setFulfilledCount:(NSUInteger)value;
- (NSInteger)timeoutSeconds;
- (void)setTimeoutSeconds:(NSInteger)value;
- (NSString *)description;
@end

@interface XCTest : NSObject {
@public
    NSUInteger _testCaseCount;
    NSUInteger _runCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)testCaseCount;
- (void)setTestCaseCount:(NSUInteger)value;
- (NSUInteger)runCount;
- (void)setRunCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface XCTestExpectation : NSObject {
@public
    NSUInteger _expectedFulfillmentCount;
    BOOL _inverted;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)expectedFulfillmentCount;
- (void)setExpectedFulfillmentCount:(NSUInteger)value;
- (BOOL)isInverted;
- (void)setInverted:(BOOL)value;
- (NSString *)description;
@end

@interface XCTestObservationCenter : NSObject {
@public
    NSUInteger _observerCount;
    NSUInteger _sharedCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)observerCount;
- (void)setObserverCount:(NSUInteger)value;
- (NSUInteger)sharedCount;
- (void)setSharedCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface XCTestObserver : NSObject {
@public
    BOOL _observing;
    NSUInteger _eventCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)isObserving;
- (void)setObserving:(BOOL)value;
- (NSUInteger)eventCount;
- (void)setEventCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface XCTestProbe : NSObject {
@public
    BOOL _testing;
    NSUInteger _probeCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)isTesting;
- (void)setTesting:(BOOL)value;
- (NSUInteger)probeCount;
- (void)setProbeCount:(NSUInteger)value;
- (NSString *)description;
@end

@interface XCTStorageMetric : NSObject {
@public
    NSUInteger _sampleCount;
    NSInteger _peakBytes;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)sampleCount;
- (void)setSampleCount:(NSUInteger)value;
- (NSInteger)peakBytes;
- (void)setPeakBytes:(NSInteger)value;
- (NSString *)description;
@end

@interface XCTestRun : NSObject {
@public
    NSUInteger _executionCount;
    NSUInteger _failureCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)executionCount;
- (void)setExecutionCount:(NSUInteger)value;
- (NSUInteger)failureCount;
- (void)setFailureCount:(NSUInteger)value;
- (NSString *)description;
@end

#endif
