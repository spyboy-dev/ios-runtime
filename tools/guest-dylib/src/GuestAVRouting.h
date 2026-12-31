#ifndef GUESTAVROUTING_H
#define GUESTAVROUTING_H
#import "GuestFoundation.h"

@interface AVCustomDeviceRoute : NSObject {
@public
    id _bluetoothIdentifier;
    id _networkEndpoint;
}
- (id)init;
- (id)bluetoothIdentifier;
- (void)setBluetoothIdentifier:(id)value;
- (id)networkEndpoint;
- (void)setNetworkEndpoint:(id)value;
- (NSString *)description;
@end

@interface AVCustomRoutingActionItem : NSObject {
@public
    id _overrideTitle;
    id _type;
}
- (id)init;
- (id)overrideTitle;
- (void)setOverrideTitle:(id)value;
- (id)type;
- (void)setType:(id)value;
- (NSString *)description;
@end

#endif
