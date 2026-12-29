#ifndef GUESTAVKIT_H
#define GUESTAVKIT_H
#import "GuestFoundation.h"

@interface AVCaptureDeviceDescriptor : NSObject {
@public
    id _deviceType;
    id _localizedName;
    id _uniqueID;
}
- (id)init;
- (id)deviceType;
- (void)setDeviceType:(id)value;
- (id)localizedName;
- (void)setLocalizedName:(id)value;
- (id)uniqueID;
- (void)setUniqueID:(id)value;
- (NSString *)description;
@end

@interface AVCaptureDeviceDirectionCoordinator : NSObject {
@public
    id _view;
    id _deviceTypes;
    id _deviceDirections;
}
- (id)init;
- (id)view;
- (void)setView:(id)value;
- (id)deviceTypes;
- (void)setDeviceTypes:(id)value;
- (id)deviceDirections;
- (void)setDeviceDirections:(id)value;
- (NSString *)description;
@end

@interface AVCaptureDeviceDirectionMap : NSObject {
@public
    id _backwardFacingDeviceDescriptors;
    id _forwardFacingDeviceDescriptors;
}
- (id)init;
- (id)backwardFacingDeviceDescriptors;
- (void)setBackwardFacingDeviceDescriptors:(id)value;
- (id)forwardFacingDeviceDescriptors;
- (void)setForwardFacingDeviceDescriptors:(id)value;
- (NSString *)description;
@end

@interface AVCaptureEvent : NSObject {
@public
    id _phase;
    id _shouldPlaySound;
}
- (id)init;
- (id)phase;
- (void)setPhase:(id)value;
- (id)shouldPlaySound;
- (void)setShouldPlaySound:(id)value;
- (NSString *)description;
@end

@interface AVCaptureEventInteraction : NSObject {
@public
    id _defaultCaptureSoundDisabled;
    id _isEnabled;
}
- (id)init;
- (id)defaultCaptureSoundDisabled;
- (void)setDefaultCaptureSoundDisabled:(id)value;
- (id)isEnabled;
- (void)setIsEnabled:(id)value;
- (NSString *)description;
@end

#endif
