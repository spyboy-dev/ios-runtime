#import "GuestVision.h"

@implementation VNCircle
// Center and diameter held real as supplied;
// containment is plain circle geometry.
- (id)init {
    self = [super init];
    if (self) {
        _centerX = 0;
        _centerY = 0;
        _diameter = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)initWithCenterX:(double)x
              centerY:(double)y
             diameter:(double)diameter {
    self = [super init];
    if (self) {
        _centerX = x;
        _centerY = y;
        _diameter = diameter;
    }
    return self;
}
- (double)centerX { return _centerX; }
- (double)centerY { return _centerY; }
- (double)diameter { return _diameter; }
- (BOOL)containsPointX:(double)x y:(double)y {
    double dx = x - _centerX;
    double dy = y - _centerY;
    double radius = _diameter / 2.0;
    return dx * dx + dy * dy <= radius * radius;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNCircle: diameter=%f>", _diameter];
}
@end

@implementation VNContour
// Point count, child count and aspect ratio held real
// as set. No contour is detected and no path or points
// are invented: both stay nil.
- (id)init {
    self = [super init];
    if (self) {
        _pointCount = 0;
        _childContourCount = 0;
        _aspectRatio = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)pointCount { return _pointCount; }
- (void)setPointCount:(NSUInteger)count {
    _pointCount = count;
}
- (NSUInteger)childContourCount {
    return _childContourCount;
}
- (void)setChildContourCount:(NSUInteger)count {
    _childContourCount = count;
}
- (double)aspectRatio { return _aspectRatio; }
- (void)setAspectRatio:(double)ratio {
    _aspectRatio = ratio;
}
- (id)childContours { return nil; }
- (id)normalizedPoints { return nil; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNContour: points=%lu children=%lu>",
        (unsigned long)_pointCount,
        (unsigned long)_childContourCount];
}
@end

@implementation VNCoreMLModel
// Input feature name and feature provider held real as
// set; no model is loaded or run here.
- (id)init {
    self = [super init];
    if (self) {
        _inputImageFeatureName = @"";
        _featureProvider = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)inputImageFeatureName {
    return _inputImageFeatureName;
}
- (void)setInputImageFeatureName:(NSString *)name {
    _inputImageFeatureName = name;
}
- (id)featureProvider { return _featureProvider; }
- (void)setFeatureProvider:(id)provider {
    _featureProvider = provider;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNCoreMLModel: input=%@>",
        _inputImageFeatureName];
}
@end

@implementation VNFaceLandmarkRegion
// Point count held real as set; no face landmark is
// detected here.
- (id)init {
    self = [super init];
    if (self) { _pointCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)pointCount { return _pointCount; }
- (void)setPointCount:(NSUInteger)count {
    _pointCount = count;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNFaceLandmarkRegion: points=%lu>",
        (unsigned long)_pointCount];
}
@end

@implementation VNFaceLandmarks
// Confidence held real as set; no face is detected
// and no landmark set is invented.
- (id)init {
    self = [super init];
    if (self) { _confidence = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)confidence { return _confidence; }
- (void)setConfidence:(double)confidence {
    _confidence = confidence;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNFaceLandmarks: confidence=%f>", _confidence];
}
@end

@implementation VNGeometryUtils
// Width and height held real as set; area and perimeter
// computed from them. No contour geometry is analysed.
- (id)init {
    self = [super init];
    if (self) { _width = 0; _height = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)width { return _width; }
- (void)setWidth:(double)width { _width = width; }
- (double)height { return _height; }
- (void)setHeight:(double)height { _height = height; }
- (double)area { return _width * _height; }
- (double)perimeter { return 2.0 * (_width + _height); }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNGeometryUtils: area=%f>", [self area]];
}
@end

@implementation VNImageRequestHandler
// Orientation and perform count held real; no image
// request is performed and no analysis is faked, so
// performRequests:error: honestly returns NO.
- (id)init {
    self = [super init];
    if (self) { _orientation = 0; _performCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)orientation { return _orientation; }
- (void)setOrientation:(NSInteger)orientation {
    _orientation = orientation;
}
- (NSUInteger)performCount { return _performCount; }
- (BOOL)performRequests:(id)requests error:(id *)error {
    (void)requests;
    (void)error;
    _performCount++;
    return NO;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNImageRequestHandler: orientation=%ld>",
        (long)_orientation];
}
@end

@implementation VNObservation
// Confidence and revision held real as set; no
// observation is produced or faked.
- (id)init {
    self = [super init];
    if (self) { _confidence = 0; _revision = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)confidence { return _confidence; }
- (void)setConfidence:(double)confidence {
    _confidence = confidence;
}
- (NSInteger)revision { return _revision; }
- (void)setRevision:(NSInteger)revision {
    _revision = revision;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNObservation: confidence=%f>", _confidence];
}
@end

@implementation VNPoint
// X and y held real as set; squared magnitude
// computed from them. No point is detected.
- (id)init {
    self = [super init];
    if (self) { _x = 0; _y = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)x { return _x; }
- (void)setX:(double)x { _x = x; }
- (double)y { return _y; }
- (void)setY:(double)y { _y = y; }
- (double)magnitudeSquared { return _x * _x + _y * _y; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNPoint: x=%f y=%f>", _x, _y];
}
@end

@implementation VNRecognizedText
// Confidence and candidate count held real as set;
// no text is recognized or faked.
- (id)init {
    self = [super init];
    if (self) { _confidence = 0; _candidateCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)confidence { return _confidence; }
- (void)setConfidence:(double)confidence {
    _confidence = confidence;
}
- (NSUInteger)candidateCount { return _candidateCount; }
- (void)setCandidateCount:(NSUInteger)count {
    _candidateCount = count;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNRecognizedText: confidence=%f>", _confidence];
}
@end

@implementation VNRequest
// Revision and cancel count held real as set/called;
// no request is performed or faked.
- (id)init {
    self = [super init];
    if (self) { _revision = 0; _cancelCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)revision { return _revision; }
- (void)setRevision:(NSInteger)revision {
    _revision = revision;
}
- (NSUInteger)cancelCount { return _cancelCount; }
- (void)cancel { _cancelCount++; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNRequest: revision=%ld>", (long)_revision];
}
@end

@implementation VNSequenceRequestHandler
// Frame index and perform count held real; no
// sequence request is performed, so
// performRequests:error: honestly returns NO.
- (id)init {
    self = [super init];
    if (self) { _frameIndex = 0; _performCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)frameIndex { return _frameIndex; }
- (void)setFrameIndex:(NSInteger)index {
    _frameIndex = index;
}
- (NSUInteger)performCount { return _performCount; }
- (BOOL)performRequests:(id)requests error:(id *)error {
    (void)requests;
    (void)error;
    _performCount++;
    return NO;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNSequenceRequestHandler: frame=%ld>",
        (long)_frameIndex];
}
@end

@implementation VNVector
// X and y held real as set; squared magnitude
// computed from them. Nothing is tracked.
- (id)init {
    self = [super init];
    if (self) { _x = 0; _y = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)x { return _x; }
- (void)setX:(double)x { _x = x; }
- (double)y { return _y; }
- (void)setY:(double)y { _y = y; }
- (double)magnitudeSquared { return _x * _x + _y * _y; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNVector: x=%f y=%f>", _x, _y];
}
@end

@implementation VNVideoProcessor
// Request and analyze counts held real; no video is analyzed, so analyze honestly returns NO.
- (id)init {
    self = [super init];
    if (self) { _requestCount = 0; _analyzeCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSUInteger)requestCount { return _requestCount; }
- (void)setRequestCount:(NSUInteger)value {
    _requestCount = value;
}
- (NSUInteger)analyzeCount { return _analyzeCount; }
- (void)setAnalyzeCount:(NSUInteger)value {
    _analyzeCount = value;
}
- (BOOL)analyze {
    _analyzeCount++;
    return NO;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNVideoProcessor: request_count=%lu>", (unsigned long)_requestCount];
}
@end

@implementation VNVideoProcessorCadence
// Interval and enabled held real; frequency is the reciprocal. No frames are scheduled.
- (id)init {
    self = [super init];
    if (self) { _interval = 0; _enabled = NO; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)interval { return _interval; }
- (void)setInterval:(double)value {
    _interval = value;
}
- (BOOL)enabled { return _enabled; }
- (void)setEnabled:(BOOL)value {
    _enabled = value;
}
- (double)frequency { return _interval == 0 ? 0 : 1.0 / _interval; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNVideoProcessorCadence: interval=%f>", _interval];
}
@end

@implementation VNVideoProcessorRequestProcessingOptions
// Cadence interval and request limit held real. No request is processed.
- (id)init {
    self = [super init];
    if (self) { _cadenceInterval = 0; _requestLimit = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)cadenceInterval { return _cadenceInterval; }
- (void)setCadenceInterval:(double)value {
    _cadenceInterval = value;
}
- (NSUInteger)requestLimit { return _requestLimit; }
- (void)setRequestLimit:(NSUInteger)value {
    _requestLimit = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNVideoProcessorRequestProcessingOptions: cadence_interval=%f>", _cadenceInterval];
}
@end

@implementation VNPoint3D
// X, y and z held real; squared magnitude computed. No point is detected.
- (id)init {
    self = [super init];
    if (self) { _x = 0; _y = 0; _z = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)x { return _x; }
- (void)setX:(double)value {
    _x = value;
}
- (double)y { return _y; }
- (void)setY:(double)value {
    _y = value;
}
- (double)z { return _z; }
- (void)setZ:(double)value {
    _z = value;
}
- (double)magnitudeSquared { return _x * _x + _y * _y + _z * _z; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNPoint3D: x=%f>", _x];
}
@end

@implementation VNRecognizedPoint3D
// Confidence and identifier length held real. No point is recognized.
- (id)init {
    self = [super init];
    if (self) { _confidence = 0; _identifierLength = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)confidence { return _confidence; }
- (void)setConfidence:(double)value {
    _confidence = value;
}
- (NSUInteger)identifierLength { return _identifierLength; }
- (void)setIdentifierLength:(NSUInteger)value {
    _identifierLength = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<VNRecognizedPoint3D: confidence=%f>", _confidence];
}
@end
