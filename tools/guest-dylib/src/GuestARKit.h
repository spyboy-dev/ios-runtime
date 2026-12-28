#ifndef GUESTARKIT_H
#define GUESTARKIT_H
#import "GuestFoundation.h"

@interface ARAnchor : NSObject {
@public
    NSString *_name;
    NSString *_identifier;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)name;
- (void)setName:(NSString *)value;
- (NSString *)identifier;
- (void)setIdentifier:(NSString *)value;
- (NSString *)description;
@end

@interface ARBody2D : NSObject {
@public
    NSInteger _skeletonJointCount;
    BOOL _tracked;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)skeletonJointCount;
- (void)setSkeletonJointCount:(NSInteger)value;
- (BOOL)tracked;
- (void)setTracked:(BOOL)value;
- (NSString *)description;
@end

@interface ARCamera : NSObject {
@public
    NSInteger _trackingState;
    NSInteger _trackingStateReason;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)trackingState;
- (void)setTrackingState:(NSInteger)value;
- (NSInteger)trackingStateReason;
- (void)setTrackingStateReason:(NSInteger)value;
- (NSString *)description;
@end

@interface ARCollaborationData : NSObject {
@public
    NSInteger _priority;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)priority;
- (void)setPriority:(NSInteger)value;
- (NSString *)description;
@end


@interface ARConfiguration : NSObject {
@public
    NSInteger _worldAlignment;
    NSInteger _frameSemantics;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)worldAlignment;
- (void)setWorldAlignment:(NSInteger)value;
- (NSInteger)frameSemantics;
- (void)setFrameSemantics:(NSInteger)value;
- (NSString *)description;
@end

@interface ARDepthData : NSObject {
@public
    id _depthMap;
    id _confidenceMap;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)depthMap;
- (void)setDepthMap:(id)value;
- (id)confidenceMap;
- (void)setConfidenceMap:(id)value;
- (NSString *)description;
@end

@interface ARFaceGeometry : NSObject {
@public
    NSInteger _vertexCount;
    NSInteger _triangleCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)vertexCount;
- (void)setVertexCount:(NSInteger)value;
- (NSInteger)triangleCount;
- (void)setTriangleCount:(NSInteger)value;
- (NSString *)description;
@end

@interface ARFrame : NSObject {
@public
    double _timestamp;
    NSInteger _worldMappingStatus;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)timestamp;
- (void)setTimestamp:(double)value;
- (NSInteger)worldMappingStatus;
- (void)setWorldMappingStatus:(NSInteger)value;
- (NSString *)description;
@end

@interface ARGeoTrackingStatus : NSObject {
@public
    NSInteger _state;
    NSInteger _accuracy;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)state;
- (void)setState:(NSInteger)value;
- (NSInteger)accuracy;
- (void)setAccuracy:(NSInteger)value;
- (NSString *)description;
@end

@interface ARGeometryElement : NSObject {
@public
    NSInteger _count;
    NSInteger _bytesPerIndex;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)count;
- (void)setCount:(NSInteger)value;
- (NSInteger)bytesPerIndex;
- (void)setBytesPerIndex:(NSInteger)value;
- (NSString *)description;
@end


@interface ARGeometrySource : NSObject {
@public
    NSInteger _count;
    NSInteger _componentsPerVector;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)count;
- (void)setCount:(NSInteger)value;
- (NSInteger)componentsPerVector;
- (void)setComponentsPerVector:(NSInteger)value;
- (NSString *)description;
@end

@interface ARHitTestResult : NSObject {
@public
    NSInteger _type;
    double _distance;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)type;
- (void)setType:(NSInteger)value;
- (double)distance;
- (void)setDistance:(double)value;
- (NSString *)description;
@end


@interface ARLightEstimate : NSObject {
@public
    double _ambientIntensity;
    double _ambientColorTemperature;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)ambientIntensity;
- (void)setAmbientIntensity:(double)value;
- (double)ambientColorTemperature;
- (void)setAmbientColorTemperature:(double)value;
- (NSString *)description;
@end

@interface ARMatteGenerator : NSObject {
@public
    NSInteger _matteResolution;
    id _device;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)matteResolution;
- (void)setMatteResolution:(NSInteger)value;
- (id)device;
- (void)setDevice:(id)value;
- (NSString *)description;
@end


@interface ARMeshGeometry : NSObject {
@public
    id _vertices;
    id _normals;
    id _faces;
    id _classification;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)vertices;
- (void)setVertices:(id)value;
- (id)normals;
- (void)setNormals:(id)value;
- (id)faces;
- (void)setFaces:(id)value;
- (id)classification;
- (void)setClassification:(id)value;
- (NSString *)description;
@end

@interface ARPlaneExtent : NSObject {
@public
    double _width;
    double _height;
    double _rotationOnYAxis;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)width;
- (void)setWidth:(double)value;
- (double)height;
- (void)setHeight:(double)value;
- (double)rotationOnYAxis;
- (void)setRotationOnYAxis:(double)value;
- (NSString *)description;
@end


@interface ARPlaneGeometry : NSObject {
@public
    long _vertexCount;
    id _vertices;
    long _boundaryVertexCount;
    id _boundaryVertices;
    long _textureCoordinateCount;
    id _textureCoordinates;
    long _triangleCount;
    id _triangleIndices;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (long)vertexCount;
- (void)setVertexCount:(long)value;
- (id)vertices;
- (void)setVertices:(id)value;
- (long)boundaryVertexCount;
- (void)setBoundaryVertexCount:(long)value;
- (id)boundaryVertices;
- (void)setBoundaryVertices:(id)value;
- (long)textureCoordinateCount;
- (void)setTextureCoordinateCount:(long)value;
- (id)textureCoordinates;
- (void)setTextureCoordinates:(id)value;
- (long)triangleCount;
- (void)setTriangleCount:(long)value;
- (id)triangleIndices;
- (void)setTriangleIndices:(id)value;
- (NSString *)description;
@end

@interface ARPointCloud : NSObject {
@public
    long _count;
    id _points;
    id _identifiers;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (long)count;
- (void)setCount:(long)value;
- (id)points;
- (void)setPoints:(id)value;
- (id)identifiers;
- (void)setIdentifiers:(id)value;
- (NSString *)description;
@end

typedef struct ARFloat3 {
    float x;
    float y;
    float z;
} ARFloat3;

@interface ARQuickLookPreviewItem : NSObject {
@public
    id _fileURL;
    id _canonicalWebPageURL;
    BOOL _allowsContentScaling;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)fileURL;
- (void)setFileURL:(id)value;
- (id)canonicalWebPageURL;
- (void)setCanonicalWebPageURL:(id)value;
- (BOOL)allowsContentScaling;
- (void)setAllowsContentScaling:(BOOL)value;
- (NSString *)description;
@end

@interface ARRaycastQuery : NSObject {
@public
    ARFloat3 _origin;
    ARFloat3 _direction;
    long _target;
    long _targetAlignment;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (ARFloat3)origin;
- (void)setOrigin:(ARFloat3)value;
- (ARFloat3)direction;
- (void)setDirection:(ARFloat3)value;
- (long)target;
- (void)setTarget:(long)value;
- (long)targetAlignment;
- (void)setTargetAlignment:(long)value;
- (NSString *)description;
@end

typedef struct ARFloat4x4 {
    float m[16];
} ARFloat4x4;

typedef struct ARSize {
    double width;
    double height;
} ARSize;

@interface ARRaycastResult : NSObject {
@public
    id _anchor;
    long _target;
    long _targetAlignment;
    ARFloat4x4 _worldTransform;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)anchor;
- (void)setAnchor:(id)value;
- (long)target;
- (void)setTarget:(long)value;
- (long)targetAlignment;
- (void)setTargetAlignment:(long)value;
- (ARFloat4x4)worldTransform;
- (void)setWorldTransform:(ARFloat4x4)value;
- (NSString *)description;
@end

@interface ARReferenceImage : NSObject {
@public
    id _image;
    long _orientation;
    double _physicalWidth;
    ARSize _physicalSize;
    id _name;
    id _resourceGroupName;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)image;
- (void)setImage:(id)value;
- (long)orientation;
- (void)setOrientation:(long)value;
- (double)physicalWidth;
- (void)setPhysicalWidth:(double)value;
- (ARSize)physicalSize;
- (void)setPhysicalSize:(ARSize)value;
- (id)name;
- (void)setName:(id)value;
- (id)resourceGroupName;
- (void)setResourceGroupName:(id)value;
- (NSString *)description;
@end

@interface ARReferenceObject : NSObject {
@public
    id _name;
    id _resourceGroupName;
    ARFloat3 _center;
    ARFloat3 _extent;
    float _scale;
    id _rawFeaturePoints;
    id _usdzFile;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)name;
- (void)setName:(id)value;
- (id)resourceGroupName;
- (void)setResourceGroupName:(id)value;
- (ARFloat3)center;
- (void)setCenter:(ARFloat3)value;
- (ARFloat3)extent;
- (void)setExtent:(ARFloat3)value;
- (float)scale;
- (void)setScale:(float)value;
- (id)rawFeaturePoints;
- (void)setRawFeaturePoints:(id)value;
- (id)usdzFile;
- (void)setUsdzFile:(id)value;
- (NSString *)description;
@end

@interface ARSession : NSObject {
@public
    id _delegate;
    id _delegateQueue;
    id _configuration;
    id _currentFrame;
    id _identifier;
    double _viewRotationAngle;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)delegate;
- (void)setDelegate:(id)value;
- (id)delegateQueue;
- (void)setDelegateQueue:(id)value;
- (id)configuration;
- (void)setConfiguration:(id)value;
- (id)currentFrame;
- (void)setCurrentFrame:(id)value;
- (id)identifier;
- (void)setIdentifier:(id)value;
- (double)viewRotationAngle;
- (void)setViewRotationAngle:(double)value;
- (NSString *)description;
@end

@interface ARSkeleton : NSObject {
@public
    id _definition;
    long _jointCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)definition;
- (void)setDefinition:(id)value;
- (long)jointCount;
- (void)setJointCount:(long)value;
- (NSString *)description;
@end

@interface ARSkeletonDefinition : NSObject {
@public
    long _jointCount;
    id _jointNames;
    id _parentIndices;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (long)jointCount;
- (void)setJointCount:(long)value;
- (id)jointNames;
- (void)setJointNames:(id)value;
- (id)parentIndices;
- (void)setParentIndices:(id)value;
- (NSString *)description;
@end

@interface ARTrackedRaycast : NSObject {
@public
    BOOL _tracking;
    id _updateHandler;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (BOOL)tracking;
- (void)setTracking:(BOOL)value;
- (id)updateHandler;
- (void)setUpdateHandler:(id)value;
- (BOOL)isTracking;
- (void)stopTracking;
- (NSString *)description;
@end

@interface ARVideoFormat : NSObject {
@public
    long _captureDevicePosition;
    long _captureDeviceType;
    long _framesPerSecond;
    ARSize _imageResolution;
    BOOL _recommendedForHighResolutionFrameCapturing;
    BOOL _videoHDRSupported;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (long)captureDevicePosition;
- (void)setCaptureDevicePosition:(long)value;
- (long)captureDeviceType;
- (void)setCaptureDeviceType:(long)value;
- (long)framesPerSecond;
- (void)setFramesPerSecond:(long)value;
- (ARSize)imageResolution;
- (void)setImageResolution:(ARSize)value;
- (BOOL)recommendedForHighResolutionFrameCapturing;
- (void)setRecommendedForHighResolutionFrameCapturing:(BOOL)value;
- (BOOL)videoHDRSupported;
- (void)setVideoHDRSupported:(BOOL)value;
- (BOOL)isRecommendedForHighResolutionFrameCapturing;
- (BOOL)isVideoHDRSupported;
- (NSString *)description;
@end

@interface ARWorldMap : NSObject {
@public
    id _anchors;
    ARFloat3 _center;
    ARFloat3 _extent;
    id _rawFeaturePoints;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)anchors;
- (void)setAnchors:(id)value;
- (ARFloat3)center;
- (void)setCenter:(ARFloat3)value;
- (ARFloat3)extent;
- (void)setExtent:(ARFloat3)value;
- (id)rawFeaturePoints;
- (void)setRawFeaturePoints:(id)value;
- (NSString *)description;
@end

#endif
