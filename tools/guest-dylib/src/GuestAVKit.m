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
