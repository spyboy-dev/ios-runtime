#import "GuestARKit.h"

@implementation ARAnchor
// Name and identifier held real. No AR session runs, nothing tracked.
- (id)init {
    self = [super init];
    if (self) { _name = @""; _identifier = @""; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSString *)name { return _name; }
- (void)setName:(NSString *)value {
    _name = value;
}
- (NSString *)identifier { return _identifier; }
- (void)setIdentifier:(NSString *)value {
    _identifier = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARAnchor: name=%@>", _name];
}
@end

@implementation ARBody2D
// Joint count and tracked held real. No body detected, no skeleton estimated.
- (id)init {
    self = [super init];
    if (self) { _skeletonJointCount = 0; _tracked = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)skeletonJointCount { return _skeletonJointCount; }
- (void)setSkeletonJointCount:(NSInteger)value {
    _skeletonJointCount = value;
}
- (BOOL)tracked { return _tracked; }
- (void)setTracked:(BOOL)value {
    _tracked = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARBody2D: skeletonJointCount=%ld>",
        (long)_skeletonJointCount];
}
@end

@implementation ARCamera
// Tracking state and reason held real. No camera tracked, no frame captured.
- (id)init {
    self = [super init];
    if (self) { _trackingState = 0; _trackingStateReason = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)trackingState { return _trackingState; }
- (void)setTrackingState:(NSInteger)value {
    _trackingState = value;
}
- (NSInteger)trackingStateReason { return _trackingStateReason; }
- (void)setTrackingStateReason:(NSInteger)value {
    _trackingStateReason = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARCamera: trackingState=%ld>", (long)_trackingState];
}
@end

@implementation ARCollaborationData
// Priority held real. No collaboration data sent or received.
- (id)init {
    self = [super init];
    if (self) { _priority = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)priority { return _priority; }
- (void)setPriority:(NSInteger)value {
    _priority = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARCollaborationData: priority=%ld>", (long)_priority];
}
@end

@implementation ARConfiguration
// World alignment and frame semantics held real. No session runs.
- (id)init {
    self = [super init];
    if (self) { _worldAlignment = 0; _frameSemantics = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)worldAlignment { return _worldAlignment; }
- (void)setWorldAlignment:(NSInteger)value {
    _worldAlignment = value;
}
- (NSInteger)frameSemantics { return _frameSemantics; }
- (void)setFrameSemantics:(NSInteger)value {
    _frameSemantics = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARConfiguration: worldAlignment=%ld>",
        (long)_worldAlignment];
}
@end

@implementation ARDepthData
// Depth and confidence map handles held real. No depth captured.
- (id)init {
    self = [super init];
    if (self) { _depthMap = nil; _confidenceMap = nil; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)depthMap { return _depthMap; }
- (void)setDepthMap:(id)value { _depthMap = value; }
- (id)confidenceMap { return _confidenceMap; }
- (void)setConfidenceMap:(id)value { _confidenceMap = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARDepthData: depthMap=%p>", _depthMap];
}
@end

@implementation ARFaceGeometry
// Vertex and triangle counts held real. No face tracked.
- (id)init {
    self = [super init];
    if (self) { _vertexCount = 0; _triangleCount = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)vertexCount { return _vertexCount; }
- (void)setVertexCount:(NSInteger)value {
    _vertexCount = value;
}
- (NSInteger)triangleCount { return _triangleCount; }
- (void)setTriangleCount:(NSInteger)value {
    _triangleCount = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARFaceGeometry: vertexCount=%ld>",
        (long)_vertexCount];
}
@end

@implementation ARFrame
// Timestamp and world-mapping status held real. No frame captured.
- (id)init {
    self = [super init];
    if (self) { _timestamp = 0; _worldMappingStatus = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)timestamp { return _timestamp; }
- (void)setTimestamp:(double)value {
    _timestamp = value;
}
- (NSInteger)worldMappingStatus { return _worldMappingStatus; }
- (void)setWorldMappingStatus:(NSInteger)value {
    _worldMappingStatus = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARFrame: timestamp=%f>", _timestamp];
}
@end

@implementation ARGeoTrackingStatus
// State and accuracy held real. No geo tracking runs.
- (id)init {
    self = [super init];
    if (self) { _state = 0; _accuracy = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)state { return _state; }
- (void)setState:(NSInteger)value {
    _state = value;
}
- (NSInteger)accuracy { return _accuracy; }
- (void)setAccuracy:(NSInteger)value {
    _accuracy = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARGeoTrackingStatus: state=%ld>",
        (long)_state];
}
@end

@implementation ARGeometryElement
// Count and bytes-per-index held real. No mesh built.
- (id)init {
    self = [super init];
    if (self) { _count = 0; _bytesPerIndex = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)count { return _count; }
- (void)setCount:(NSInteger)value {
    _count = value;
}
- (NSInteger)bytesPerIndex { return _bytesPerIndex; }
- (void)setBytesPerIndex:(NSInteger)value {
    _bytesPerIndex = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARGeometryElement: count=%ld>",
        (long)_count];
}
@end

@implementation ARGeometrySource
// Count and components-per-vector held real. No mesh built.
- (id)init {
    self = [super init];
    if (self) { _count = 0; _componentsPerVector = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)count { return _count; }
- (void)setCount:(NSInteger)value {
    _count = value;
}
- (NSInteger)componentsPerVector {
    return _componentsPerVector;
}
- (void)setComponentsPerVector:(NSInteger)value {
    _componentsPerVector = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARGeometrySource: count=%ld>",
        (long)_count];
}
@end

@implementation ARHitTestResult
// Type and distance held real. No hit test runs.
- (id)init {
    self = [super init];
    if (self) { _type = 0; _distance = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)type { return _type; }
- (void)setType:(NSInteger)value {
    _type = value;
}
- (double)distance { return _distance; }
- (void)setDistance:(double)value {
    _distance = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARHitTestResult: type=%ld>",
        (long)_type];
}
@end

@implementation ARLightEstimate
// Ambient intensity/temperature held real. No light estimated.
- (id)init {
    self = [super init];
    if (self) {
        _ambientIntensity = 0;
        _ambientColorTemperature = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)ambientIntensity { return _ambientIntensity; }
- (void)setAmbientIntensity:(double)value {
    _ambientIntensity = value;
}
- (double)ambientColorTemperature {
    return _ambientColorTemperature;
}
- (void)setAmbientColorTemperature:(double)value {
    _ambientColorTemperature = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARLightEstimate: ambientIntensity=%f>",
        _ambientIntensity];
}
@end

@implementation ARMatteGenerator
// Matte resolution/device held real. No matte generated.
- (id)init {
    self = [super init];
    if (self) { _matteResolution = 0; _device = nil; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (NSInteger)matteResolution { return _matteResolution; }
- (void)setMatteResolution:(NSInteger)value {
    _matteResolution = value;
}
- (id)device { return _device; }
- (void)setDevice:(id)value {
    _device = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARMatteGenerator: matteResolution=%ld>",
        (long)_matteResolution];
}
@end

@implementation ARMeshGeometry
// Mesh source handles held real. No mesh built or classified.
- (id)init {
    self = [super init];
    if (self) {
        _vertices = nil; _normals = nil;
        _faces = nil; _classification = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)vertices { return _vertices; }
- (void)setVertices:(id)value { _vertices = value; }
- (id)normals { return _normals; }
- (void)setNormals:(id)value { _normals = value; }
- (id)faces { return _faces; }
- (void)setFaces:(id)value { _faces = value; }
- (id)classification { return _classification; }
- (void)setClassification:(id)value { _classification = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARMeshGeometry: vertices=%p>", _vertices];
}
@end

@implementation ARPlaneExtent
// Width/height/rotation held real. No plane detected or tracked.
- (id)init {
    self = [super init];
    if (self) { _width = 0; _height = 0; _rotationOnYAxis = 0; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (double)width { return _width; }
- (void)setWidth:(double)value { _width = value; }
- (double)height { return _height; }
- (void)setHeight:(double)value { _height = value; }
- (double)rotationOnYAxis { return _rotationOnYAxis; }
- (void)setRotationOnYAxis:(double)value {
    _rotationOnYAxis = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARPlaneExtent: width=%f>", _width];
}
@end

@implementation ARPlaneGeometry
// Counts and buffer handles held real. No plane geometry built.
- (id)init {
    self = [super init];
    if (self) {
        _vertexCount = 0; _vertices = nil;
        _boundaryVertexCount = 0; _boundaryVertices = nil;
        _textureCoordinateCount = 0; _textureCoordinates = nil;
        _triangleCount = 0; _triangleIndices = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (long)vertexCount { return _vertexCount; }
- (void)setVertexCount:(long)value { _vertexCount = value; }
- (id)vertices { return _vertices; }
- (void)setVertices:(id)value { _vertices = value; }
- (long)boundaryVertexCount { return _boundaryVertexCount; }
- (void)setBoundaryVertexCount:(long)value {
    _boundaryVertexCount = value;
}
- (id)boundaryVertices { return _boundaryVertices; }
- (void)setBoundaryVertices:(id)value { _boundaryVertices = value; }
- (long)textureCoordinateCount { return _textureCoordinateCount; }
- (void)setTextureCoordinateCount:(long)value {
    _textureCoordinateCount = value;
}
- (id)textureCoordinates { return _textureCoordinates; }
- (void)setTextureCoordinates:(id)value { _textureCoordinates = value; }
- (long)triangleCount { return _triangleCount; }
- (void)setTriangleCount:(long)value { _triangleCount = value; }
- (id)triangleIndices { return _triangleIndices; }
- (void)setTriangleIndices:(id)value { _triangleIndices = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARPlaneGeometry: vertexCount=%ld>", _vertexCount];
}
@end

@implementation ARPointCloud
// Count and buffer handles held real. No points detected or tracked.
- (id)init {
    self = [super init];
    if (self) { _count = 0; _points = nil; _identifiers = nil; }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (long)count { return _count; }
- (void)setCount:(long)value { _count = value; }
- (id)points { return _points; }
- (void)setPoints:(id)value { _points = value; }
- (id)identifiers { return _identifiers; }
- (void)setIdentifiers:(id)value { _identifiers = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARPointCloud: count=%ld>", _count];
}
@end

@implementation ARQuickLookPreviewItem
// URL handles and scaling flag held real. No preview shown.
- (id)init {
    self = [super init];
    if (self) {
        _fileURL = nil; _canonicalWebPageURL = nil;
        _allowsContentScaling = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)fileURL { return _fileURL; }
- (void)setFileURL:(id)value { _fileURL = value; }
- (id)canonicalWebPageURL { return _canonicalWebPageURL; }
- (void)setCanonicalWebPageURL:(id)value {
    _canonicalWebPageURL = value;
}
- (BOOL)allowsContentScaling { return _allowsContentScaling; }
- (void)setAllowsContentScaling:(BOOL)value {
    _allowsContentScaling = value;
}
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARQuickLookPreviewItem: allowsContentScaling=%d>",
        (int)_allowsContentScaling];
}
@end

@implementation ARRaycastQuery
// Origin/direction and target values held real. No raycast run.
- (id)init {
    self = [super init];
    if (self) {
        _origin.x = 0; _origin.y = 0; _origin.z = 0;
        _direction.x = 0; _direction.y = 0; _direction.z = 0;
        _target = 0; _targetAlignment = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (ARFloat3)origin { return _origin; }
- (void)setOrigin:(ARFloat3)value { _origin = value; }
- (ARFloat3)direction { return _direction; }
- (void)setDirection:(ARFloat3)value { _direction = value; }
- (long)target { return _target; }
- (void)setTarget:(long)value { _target = value; }
- (long)targetAlignment { return _targetAlignment; }
- (void)setTargetAlignment:(long)value { _targetAlignment = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARRaycastQuery: target=%ld>", _target];
}
@end

@implementation ARRaycastResult
// Anchor/target/transform held real. No raycast run.
- (id)init {
    self = [super init];
    if (self) {
        _anchor = nil; _target = 0; _targetAlignment = 0;
        for (int i = 0; i < 16; i++) _worldTransform.m[i] = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)anchor { return _anchor; }
- (void)setAnchor:(id)value { _anchor = value; }
- (long)target { return _target; }
- (void)setTarget:(long)value { _target = value; }
- (long)targetAlignment { return _targetAlignment; }
- (void)setTargetAlignment:(long)value { _targetAlignment = value; }
- (ARFloat4x4)worldTransform { return _worldTransform; }
- (void)setWorldTransform:(ARFloat4x4)value { _worldTransform = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARRaycastResult: target=%ld>", _target];
}
@end

@implementation ARReferenceImage
// Image/name handles and physical size held real. No tracking.
- (id)init {
    self = [super init];
    if (self) {
        _image = nil; _orientation = 0; _physicalWidth = 0;
        _physicalSize.width = 0; _physicalSize.height = 0;
        _name = nil; _resourceGroupName = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)image { return _image; }
- (void)setImage:(id)value { _image = value; }
- (long)orientation { return _orientation; }
- (void)setOrientation:(long)value { _orientation = value; }
- (double)physicalWidth { return _physicalWidth; }
- (void)setPhysicalWidth:(double)value { _physicalWidth = value; }
- (ARSize)physicalSize { return _physicalSize; }
- (void)setPhysicalSize:(ARSize)value { _physicalSize = value; }
- (id)name { return _name; }
- (void)setName:(id)value { _name = value; }
- (id)resourceGroupName { return _resourceGroupName; }
- (void)setResourceGroupName:(id)value { _resourceGroupName = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARReferenceImage: physicalWidth=%f>", _physicalWidth];
}
@end

@implementation ARReferenceObject
// Handles/vectors/scale held real. No tracking.
- (id)init {
    self = [super init];
    if (self) {
        _name = nil;
        _resourceGroupName = nil;
        _center.x = 0; _center.y = 0; _center.z = 0;
        _extent.x = 0; _extent.y = 0; _extent.z = 0;
        _scale = 0;
        _rawFeaturePoints = nil;
        _usdzFile = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)name { return _name; }
- (void)setName:(id)value { _name = value; }
- (id)resourceGroupName { return _resourceGroupName; }
- (void)setResourceGroupName:(id)value { _resourceGroupName = value; }
- (ARFloat3)center { return _center; }
- (void)setCenter:(ARFloat3)value { _center = value; }
- (ARFloat3)extent { return _extent; }
- (void)setExtent:(ARFloat3)value { _extent = value; }
- (float)scale { return _scale; }
- (void)setScale:(float)value { _scale = value; }
- (id)rawFeaturePoints { return _rawFeaturePoints; }
- (void)setRawFeaturePoints:(id)value { _rawFeaturePoints = value; }
- (id)usdzFile { return _usdzFile; }
- (void)setUsdzFile:(id)value { _usdzFile = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARReferenceObject: scale=%f>", _scale];
}
@end

@implementation ARSession
// Handles/angle held real. No session run.
- (id)init {
    self = [super init];
    if (self) {
        _delegate = nil;
        _delegateQueue = nil;
        _configuration = nil;
        _currentFrame = nil;
        _identifier = nil;
        _viewRotationAngle = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (id)delegateQueue { return _delegateQueue; }
- (void)setDelegateQueue:(id)value { _delegateQueue = value; }
- (id)configuration { return _configuration; }
- (void)setConfiguration:(id)value { _configuration = value; }
- (id)currentFrame { return _currentFrame; }
- (void)setCurrentFrame:(id)value { _currentFrame = value; }
- (id)identifier { return _identifier; }
- (void)setIdentifier:(id)value { _identifier = value; }
- (double)viewRotationAngle { return _viewRotationAngle; }
- (void)setViewRotationAngle:(double)value { _viewRotationAngle = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARSession: viewRotationAngle=%f>", _viewRotationAngle];
}
@end

@implementation ARSkeleton
// Definition/count held real. No tracking.
- (id)init {
    self = [super init];
    if (self) {
        _definition = nil;
        _jointCount = 0;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)definition { return _definition; }
- (void)setDefinition:(id)value { _definition = value; }
- (long)jointCount { return _jointCount; }
- (void)setJointCount:(long)value { _jointCount = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARSkeleton: jointCount=%ld>", _jointCount];
}
@end

@implementation ARSkeletonDefinition
// Count/handles held real. No skeleton built.
- (id)init {
    self = [super init];
    if (self) {
        _jointCount = 0;
        _jointNames = nil;
        _parentIndices = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (long)jointCount { return _jointCount; }
- (void)setJointCount:(long)value { _jointCount = value; }
- (id)jointNames { return _jointNames; }
- (void)setJointNames:(id)value { _jointNames = value; }
- (id)parentIndices { return _parentIndices; }
- (void)setParentIndices:(id)value { _parentIndices = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARSkeletonDefinition: jointCount=%ld>", _jointCount];
}
@end

@implementation ARTrackedRaycast
// Flag/handler held real. No raycast run.
- (id)init {
    self = [super init];
    if (self) {
        _tracking = NO;
        _updateHandler = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (BOOL)tracking { return _tracking; }
- (void)setTracking:(BOOL)value { _tracking = value; }
- (id)updateHandler { return _updateHandler; }
- (void)setUpdateHandler:(id)value { _updateHandler = value; }
- (BOOL)isTracking { return _tracking; }
- (void)stopTracking { _tracking = NO; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARTrackedRaycast: tracking=%d>", _tracking];
}
@end

@implementation ARVideoFormat
// Values/flags held real. No format selected.
- (id)init {
    self = [super init];
    if (self) {
        _captureDevicePosition = 0;
        _captureDeviceType = 0;
        _framesPerSecond = 0;
        _imageResolution.width = 0; _imageResolution.height = 0;
        _recommendedForHighResolutionFrameCapturing = NO;
        _videoHDRSupported = NO;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (long)captureDevicePosition { return _captureDevicePosition; }
- (void)setCaptureDevicePosition:(long)value { _captureDevicePosition = value; }
- (long)captureDeviceType { return _captureDeviceType; }
- (void)setCaptureDeviceType:(long)value { _captureDeviceType = value; }
- (long)framesPerSecond { return _framesPerSecond; }
- (void)setFramesPerSecond:(long)value { _framesPerSecond = value; }
- (ARSize)imageResolution { return _imageResolution; }
- (void)setImageResolution:(ARSize)value { _imageResolution = value; }
- (BOOL)recommendedForHighResolutionFrameCapturing { return _recommendedForHighResolutionFrameCapturing; }
- (void)setRecommendedForHighResolutionFrameCapturing:(BOOL)value { _recommendedForHighResolutionFrameCapturing = value; }
- (BOOL)videoHDRSupported { return _videoHDRSupported; }
- (void)setVideoHDRSupported:(BOOL)value { _videoHDRSupported = value; }
- (BOOL)isRecommendedForHighResolutionFrameCapturing {
    return _recommendedForHighResolutionFrameCapturing;
}
- (BOOL)isVideoHDRSupported { return _videoHDRSupported; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARVideoFormat: framesPerSecond=%ld>", _framesPerSecond];
}
@end

@implementation ARWorldMap
// Handles/vectors held real. No map captured.
- (id)init {
    self = [super init];
    if (self) {
        _anchors = nil;
        _center.x = 0; _center.y = 0; _center.z = 0;
        _extent.x = 0; _extent.y = 0; _extent.z = 0;
        _rawFeaturePoints = nil;
    }
    return self;
}
- (id)initWithCoder:(id)coder {
    (void)coder;
    return [self init];
}
- (id)anchors { return _anchors; }
- (void)setAnchors:(id)value { _anchors = value; }
- (ARFloat3)center { return _center; }
- (void)setCenter:(ARFloat3)value { _center = value; }
- (ARFloat3)extent { return _extent; }
- (void)setExtent:(ARFloat3)value { _extent = value; }
- (id)rawFeaturePoints { return _rawFeaturePoints; }
- (void)setRawFeaturePoints:(id)value { _rawFeaturePoints = value; }
- (NSString *)description {
    return [NSString stringWithFormat:
        @"<ARWorldMap: anchors=%@>", _anchors];
}
@end
