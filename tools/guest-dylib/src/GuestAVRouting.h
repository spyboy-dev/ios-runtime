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

@interface AVCustomRoutingController : NSObject {
@public
    id _customActionItems;
    id _knownRouteIPs;
}
- (id)init;
- (id)customActionItems;
- (void)setCustomActionItems:(id)value;
- (id)knownRouteIPs;
- (void)setKnownRouteIPs:(id)value;
- (NSString *)description;
@end

@interface AVCustomRoutingEvent : NSObject {
@public
    id _reason;
    id _route;
}
- (id)init;
- (id)reason;
- (void)setReason:(id)value;
- (id)route;
- (void)setRoute:(id)value;
- (NSString *)description;
@end

@interface AVCustomRoutingPartialIP : NSObject {
@public
    id _address;
    id _mask;
}
- (id)init;
- (id)address;
- (void)setAddress:(id)value;
- (id)mask;
- (void)setMask:(id)value;
- (NSString *)description;
@end

@interface AVRoutingPlaybackArbiter : NSObject {
@public
    id _participant;
    id _route;
}
- (id)init;
- (id)participant;
- (void)setParticipant:(id)value;
- (id)route;
- (void)setRoute:(id)value;
- (NSString *)description;
@end

#endif
