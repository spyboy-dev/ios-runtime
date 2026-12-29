#import "GuestAVKit.h"

@implementation AVCaptureDeviceDescriptor
// device type handle, localized name handle, unique ID handle held real as set. No device is described and no capture device is present.
- (id)init {
    self = [super init];
    if (self) { _deviceType = nil; _localizedName = nil; _uniqueID = nil; }
    return self;
}
- (id)deviceType { return _deviceType; }
- (void)setDeviceType:(id)value { _deviceType = value; }
- (id)localizedName { return _localizedName; }
- (void)setLocalizedName:(id)value { _localizedName = value; }
- (id)uniqueID { return _uniqueID; }
- (void)setUniqueID:(id)value { _uniqueID = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureDeviceDescriptor: deviceType=%p localizedName=%p uniqueID=%p>", _deviceType, _localizedName, _uniqueID];
}
@end

@implementation AVCaptureDeviceDirectionCoordinator
// view handle, device types handle, device directions handle held real as set. No direction is coordinated and no capture device is present.
- (id)init {
    self = [super init];
    if (self) { _view = nil; _deviceTypes = nil; _deviceDirections = nil; }
    return self;
}
- (id)view { return _view; }
- (void)setView:(id)value { _view = value; }
- (id)deviceTypes { return _deviceTypes; }
- (void)setDeviceTypes:(id)value { _deviceTypes = value; }
- (id)deviceDirections { return _deviceDirections; }
- (void)setDeviceDirections:(id)value { _deviceDirections = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureDeviceDirectionCoordinator: view=%p deviceTypes=%p deviceDirections=%p>", _view, _deviceTypes, _deviceDirections];
}
@end

@implementation AVCaptureDeviceDirectionMap
// backward facing device descriptors handle, forward facing device descriptors handle held real as set. No direction is mapped and no capture device is present.
- (id)init {
    self = [super init];
    if (self) { _backwardFacingDeviceDescriptors = nil; _forwardFacingDeviceDescriptors = nil; }
    return self;
}
- (id)backwardFacingDeviceDescriptors { return _backwardFacingDeviceDescriptors; }
- (void)setBackwardFacingDeviceDescriptors:(id)value { _backwardFacingDeviceDescriptors = value; }
- (id)forwardFacingDeviceDescriptors { return _forwardFacingDeviceDescriptors; }
- (void)setForwardFacingDeviceDescriptors:(id)value { _forwardFacingDeviceDescriptors = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCaptureDeviceDirectionMap: backwardFacingDeviceDescriptors=%p forwardFacingDeviceDescriptors=%p>", _backwardFacingDeviceDescriptors, _forwardFacingDeviceDescriptors];
}
@end
