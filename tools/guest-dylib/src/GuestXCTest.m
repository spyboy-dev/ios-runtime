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

@implementation XCTExpectedFailure
// Match count and strict flag held real. No failure is matched or expected.
- (id)init {
    self = [super init];
    if (self) { _matchCount = 0; _isStrict = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)matchCount { return _matchCount; }
- (void)setMatchCount:(NSUInteger)value {
    _matchCount = value;
}
- (BOOL)isStrict { return _isStrict; }
- (void)setIsStrict:(BOOL)value {
    _isStrict = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTExpectedFailure: match_count=%lu>", (unsigned long)_matchCount];
}
@end

@implementation XCTHitchMetric
// Hitch count and hitch ratio held real. No hitch is measured.
- (id)init {
    self = [super init];
    if (self) { _hitchCount = 0; _hitchRatio = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)hitchCount { return _hitchCount; }
- (void)setHitchCount:(NSUInteger)value {
    _hitchCount = value;
}
- (double)hitchRatio { return _hitchRatio; }
- (void)setHitchRatio:(double)value {
    _hitchRatio = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTHitchMetric: hitch_count=%lu>", (unsigned long)_hitchCount];
}
@end

@implementation XCTIssueReference
// Reference count and compact flag held real. No issue is recorded.
- (id)init {
    self = [super init];
    if (self) { _referenceCount = 0; _isCompact = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)referenceCount { return _referenceCount; }
- (void)setReferenceCount:(NSUInteger)value {
    _referenceCount = value;
}
- (BOOL)isCompact { return _isCompact; }
- (void)setIsCompact:(BOOL)value {
    _isCompact = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTIssueReference: reference_count=%lu>", (unsigned long)_referenceCount];
}
@end

@implementation XCTMeasureOptions
// Iteration count and measure count held real. No measurement is run.
- (id)init {
    self = [super init];
    if (self) { _iterationCount = 0; _measureCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)iterationCount { return _iterationCount; }
- (void)setIterationCount:(NSInteger)value {
    _iterationCount = value;
}
- (NSUInteger)measureCount { return _measureCount; }
- (void)setMeasureCount:(NSUInteger)value {
    _measureCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTMeasureOptions: iteration_count=%ld>", (long)_iterationCount];
}
@end

@implementation XCTMemoryMetric
// Sample count and peak bytes held real. No memory is sampled or measured.
- (id)init {
    self = [super init];
    if (self) { _sampleCount = 0; _peakBytes = 0; }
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
- (NSInteger)peakBytes { return _peakBytes; }
- (void)setPeakBytes:(NSInteger)value {
    _peakBytes = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTMemoryMetric: sample_count=%lu>", (unsigned long)_sampleCount];
}
@end

@implementation XCTOSSignpostMetric
// Signpost count and subsystem count held real. No signpost is emitted or measured.
- (id)init {
    self = [super init];
    if (self) { _signpostCount = 0; _subsystemCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)signpostCount { return _signpostCount; }
- (void)setSignpostCount:(NSUInteger)value {
    _signpostCount = value;
}
- (NSUInteger)subsystemCount { return _subsystemCount; }
- (void)setSubsystemCount:(NSUInteger)value {
    _subsystemCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTOSSignpostMetric: signpost_count=%lu>", (unsigned long)_signpostCount];
}
@end

@implementation XCTPerformanceMeasurement
// Measurement count and average held real. No performance is measured.
- (id)init {
    self = [super init];
    if (self) { _measurementCount = 0; _average = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)measurementCount { return _measurementCount; }
- (void)setMeasurementCount:(NSUInteger)value {
    _measurementCount = value;
}
- (double)average { return _average; }
- (void)setAverage:(double)value {
    _average = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTPerformanceMeasurement: measurement_count=%lu>", (unsigned long)_measurementCount];
}
@end

@implementation XCTPerformanceMeasurementTimestamp
// Sequence and seconds held real. No timestamp is captured.
- (id)init {
    self = [super init];
    if (self) { _sequence = 0; _seconds = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)sequence { return _sequence; }
- (void)setSequence:(NSInteger)value {
    _sequence = value;
}
- (double)seconds { return _seconds; }
- (void)setSeconds:(double)value {
    _seconds = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTPerformanceMeasurementTimestamp: sequence=%ld>", (long)_sequence];
}
@end

@implementation XCTSourceCodeContext
// Call stack count and location count held real. No call stack is captured.
- (id)init {
    self = [super init];
    if (self) { _callStackCount = 0; _locationCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)callStackCount { return _callStackCount; }
- (void)setCallStackCount:(NSUInteger)value {
    _callStackCount = value;
}
- (NSUInteger)locationCount { return _locationCount; }
- (void)setLocationCount:(NSUInteger)value {
    _locationCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTSourceCodeContext: call_stack_count=%lu>", (unsigned long)_callStackCount];
}
@end

@implementation XCTSourceCodeFrame
// Frame index and symbol count held real. No frame is captured.
- (id)init {
    self = [super init];
    if (self) { _frameIndex = 0; _symbolCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)frameIndex { return _frameIndex; }
- (void)setFrameIndex:(NSInteger)value {
    _frameIndex = value;
}
- (NSUInteger)symbolCount { return _symbolCount; }
- (void)setSymbolCount:(NSUInteger)value {
    _symbolCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTSourceCodeFrame: frame_index=%ld>", (long)_frameIndex];
}
@end

@implementation XCTSourceCodeLocation
// Line number and file count held real. No source location is captured.
- (id)init {
    self = [super init];
    if (self) { _lineNumber = 0; _fileCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)lineNumber { return _lineNumber; }
- (void)setLineNumber:(NSInteger)value {
    _lineNumber = value;
}
- (NSUInteger)fileCount { return _fileCount; }
- (void)setFileCount:(NSUInteger)value {
    _fileCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTSourceCodeLocation: line_number=%ld>", (long)_lineNumber];
}
@end

@implementation XCTSourceCodeSymbolInfo
// Symbol count and image count held real. No symbol is resolved.
- (id)init {
    self = [super init];
    if (self) { _symbolCount = 0; _imageCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)symbolCount { return _symbolCount; }
- (void)setSymbolCount:(NSUInteger)value {
    _symbolCount = value;
}
- (NSUInteger)imageCount { return _imageCount; }
- (void)setImageCount:(NSUInteger)value {
    _imageCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTSourceCodeSymbolInfo: symbol_count=%lu>", (unsigned long)_symbolCount];
}
@end

@implementation XCTWaiter
// Fulfilled count and timeout seconds held real. No expectation is waited on.
- (id)init {
    self = [super init];
    if (self) { _fulfilledCount = 0; _timeoutSeconds = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)fulfilledCount { return _fulfilledCount; }
- (void)setFulfilledCount:(NSUInteger)value {
    _fulfilledCount = value;
}
- (NSInteger)timeoutSeconds { return _timeoutSeconds; }
- (void)setTimeoutSeconds:(NSInteger)value {
    _timeoutSeconds = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTWaiter: fulfilled_count=%lu>", (unsigned long)_fulfilledCount];
}
@end

@implementation XCTest
// Test case count and run count held real. No test is run.
- (id)init {
    self = [super init];
    if (self) { _testCaseCount = 0; _runCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)testCaseCount { return _testCaseCount; }
- (void)setTestCaseCount:(NSUInteger)value {
    _testCaseCount = value;
}
- (NSUInteger)runCount { return _runCount; }
- (void)setRunCount:(NSUInteger)value {
    _runCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTest: test_case_count=%lu>", (unsigned long)_testCaseCount];
}
@end

@implementation XCTestExpectation
// Expected fulfillment count (default 1) and inverted flag held real. No expectation is fulfilled or waited on.
- (id)init {
    self = [super init];
    if (self) { _expectedFulfillmentCount = 1; _inverted = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)expectedFulfillmentCount { return _expectedFulfillmentCount; }
- (void)setExpectedFulfillmentCount:(NSUInteger)value {
    _expectedFulfillmentCount = value;
}
- (BOOL)isInverted { return _inverted; }
- (void)setInverted:(BOOL)value {
    _inverted = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTestExpectation: expected_fulfillment_count=%lu>", (unsigned long)_expectedFulfillmentCount];
}
@end

@implementation XCTestObservationCenter
// Observer count and shared count held real. No observer is notified.
- (id)init {
    self = [super init];
    if (self) { _observerCount = 0; _sharedCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)observerCount { return _observerCount; }
- (void)setObserverCount:(NSUInteger)value {
    _observerCount = value;
}
- (NSUInteger)sharedCount { return _sharedCount; }
- (void)setSharedCount:(NSUInteger)value {
    _sharedCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTestObservationCenter: observer_count=%lu>", (unsigned long)_observerCount];
}
@end

@implementation XCTestObserver
// Observing flag and event count held real. No test is observed or notified.
- (id)init {
    self = [super init];
    if (self) { _observing = NO; _eventCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)isObserving { return _observing; }
- (void)setObserving:(BOOL)value {
    _observing = value;
}
- (NSUInteger)eventCount { return _eventCount; }
- (void)setEventCount:(NSUInteger)value {
    _eventCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTestObserver: event_count=%lu>", (unsigned long)_eventCount];
}
@end

@implementation XCTestProbe
// Testing flag and probe count held real. No test bundle is probed; the testing flag is held as set, not detected.
- (id)init {
    self = [super init];
    if (self) { _testing = NO; _probeCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)isTesting { return _testing; }
- (void)setTesting:(BOOL)value {
    _testing = value;
}
- (NSUInteger)probeCount { return _probeCount; }
- (void)setProbeCount:(NSUInteger)value {
    _probeCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTestProbe: probe_count=%lu>", (unsigned long)_probeCount];
}
@end

@implementation XCTStorageMetric
// Sample count and peak bytes held real. No storage is measured.
- (id)init {
    self = [super init];
    if (self) { _sampleCount = 0; _peakBytes = 0; }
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
- (NSInteger)peakBytes { return _peakBytes; }
- (void)setPeakBytes:(NSInteger)value {
    _peakBytes = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTStorageMetric: sample_count=%lu>", (unsigned long)_sampleCount];
}
@end

@implementation XCTestRun
// Execution count and failure count held real. No test is run or recorded.
- (id)init {
    self = [super init];
    if (self) { _executionCount = 0; _failureCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)executionCount { return _executionCount; }
- (void)setExecutionCount:(NSUInteger)value {
    _executionCount = value;
}
- (NSUInteger)failureCount { return _failureCount; }
- (void)setFailureCount:(NSUInteger)value {
    _failureCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<XCTestRun: execution_count=%lu>", (unsigned long)_executionCount];
}
@end
