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

#endif
