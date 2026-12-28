// GuestVision: the guest Vision dylib.
// VNCircle implemented in guest code (GuestVision.m),
// shipping as a real arm64 Mach-O dylib in the guest
// system image at
// /System/Library/Frameworks/Vision.framework, so
// guest apps bind their imports into guest code under
// its true framework origin, never UIKit.
//
// Center and diameter held real; point containment
// answered from that geometry. No image analysis is
// performed.
#ifndef GUEST_VISION_H
#define GUEST_VISION_H

#import "GuestFoundation.h"

@interface VNCircle : NSObject {
@public
    double _centerX;
    double _centerY;
    double _diameter;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (id)initWithCenterX:(double)x
              centerY:(double)y
             diameter:(double)diameter;
- (double)centerX;
- (double)centerY;
- (double)diameter;
- (BOOL)containsPointX:(double)x y:(double)y;
- (NSString *)description;
@end

@interface VNContour : NSObject {
@public
    NSUInteger _pointCount;
    NSUInteger _childContourCount;
    double _aspectRatio;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)pointCount;
- (void)setPointCount:(NSUInteger)count;
- (NSUInteger)childContourCount;
- (void)setChildContourCount:(NSUInteger)count;
- (double)aspectRatio;
- (void)setAspectRatio:(double)ratio;
- (id)childContours;
- (id)normalizedPoints;
- (NSString *)description;
@end

@interface VNCoreMLModel : NSObject {
@public
    NSString *_inputImageFeatureName;
    id _featureProvider;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSString *)inputImageFeatureName;
- (void)setInputImageFeatureName:(NSString *)name;
- (id)featureProvider;
- (void)setFeatureProvider:(id)provider;
- (NSString *)description;
@end

@interface VNFaceLandmarkRegion : NSObject {
@public
    NSUInteger _pointCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)pointCount;
- (void)setPointCount:(NSUInteger)count;
- (NSString *)description;
@end

@interface VNFaceLandmarks : NSObject {
@public
    double _confidence;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)confidence;
- (void)setConfidence:(double)confidence;
- (NSString *)description;
@end

@interface VNGeometryUtils : NSObject {
@public
    double _width;
    double _height;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)width;
- (void)setWidth:(double)width;
- (double)height;
- (void)setHeight:(double)height;
- (double)area;
- (double)perimeter;
- (NSString *)description;
@end

@interface VNImageRequestHandler : NSObject {
@public
    NSInteger _orientation;
    NSUInteger _performCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)orientation;
- (void)setOrientation:(NSInteger)orientation;
- (NSUInteger)performCount;
- (BOOL)performRequests:(id)requests error:(id *)error;
- (NSString *)description;
@end

@interface VNObservation : NSObject {
@public
    double _confidence;
    NSInteger _revision;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)confidence;
- (void)setConfidence:(double)confidence;
- (NSInteger)revision;
- (void)setRevision:(NSInteger)revision;
- (NSString *)description;
@end

@interface VNPoint : NSObject {
@public
    double _x;
    double _y;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)x;
- (void)setX:(double)x;
- (double)y;
- (void)setY:(double)y;
- (double)magnitudeSquared;
- (NSString *)description;
@end

@interface VNRecognizedText : NSObject {
@public
    double _confidence;
    NSUInteger _candidateCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)confidence;
- (void)setConfidence:(double)confidence;
- (NSUInteger)candidateCount;
- (void)setCandidateCount:(NSUInteger)count;
- (NSString *)description;
@end

@interface VNRequest : NSObject {
@public
    NSInteger _revision;
    NSUInteger _cancelCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)revision;
- (void)setRevision:(NSInteger)revision;
- (NSUInteger)cancelCount;
- (void)cancel;
- (NSString *)description;
@end

@interface VNSequenceRequestHandler : NSObject {
@public
    NSInteger _frameIndex;
    NSUInteger _performCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSInteger)frameIndex;
- (void)setFrameIndex:(NSInteger)index;
- (NSUInteger)performCount;
- (BOOL)performRequests:(id)requests error:(id *)error;
- (NSString *)description;
@end

@interface VNVector : NSObject {
@public
    double _x;
    double _y;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)x;
- (void)setX:(double)x;
- (double)y;
- (void)setY:(double)y;
- (double)magnitudeSquared;
- (NSString *)description;
@end

@interface VNVideoProcessor : NSObject {
@public
    NSUInteger _requestCount;
    NSUInteger _analyzeCount;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (NSUInteger)requestCount;
- (void)setRequestCount:(NSUInteger)value;
- (NSUInteger)analyzeCount;
- (void)setAnalyzeCount:(NSUInteger)value;
- (BOOL)analyze;
- (NSString *)description;
@end

@interface VNVideoProcessorCadence : NSObject {
@public
    double _interval;
    BOOL _enabled;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)interval;
- (void)setInterval:(double)value;
- (BOOL)enabled;
- (void)setEnabled:(BOOL)value;
- (double)frequency;
- (NSString *)description;
@end

@interface VNVideoProcessorRequestProcessingOptions : NSObject {
@public
    double _cadenceInterval;
    NSUInteger _requestLimit;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)cadenceInterval;
- (void)setCadenceInterval:(double)value;
- (NSUInteger)requestLimit;
- (void)setRequestLimit:(NSUInteger)value;
- (NSString *)description;
@end

@interface VNPoint3D : NSObject {
@public
    double _x;
    double _y;
    double _z;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)x;
- (void)setX:(double)value;
- (double)y;
- (void)setY:(double)value;
- (double)z;
- (void)setZ:(double)value;
- (double)magnitudeSquared;
- (NSString *)description;
@end

@interface VNRecognizedPoint3D : VNPoint3D {
@public
    double _confidence;
    NSUInteger _identifierLength;
}
- (id)init;
- (id)initWithCoder:(id)coder;
- (double)confidence;
- (void)setConfidence:(double)value;
- (NSUInteger)identifierLength;
- (void)setIdentifierLength:(NSUInteger)value;
- (NSString *)description;
@end

#endif
