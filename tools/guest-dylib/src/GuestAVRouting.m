#import "GuestAVRouting.h"

@implementation AVCustomDeviceRoute
// bluetoothIdentifier handle, networkEndpoint handle held real as set. No device route is selected and no device is connected.
- (id)init {
    self = [super init];
    if (self) { _bluetoothIdentifier = nil; _networkEndpoint = nil; }
    return self;
}
- (id)bluetoothIdentifier { return _bluetoothIdentifier; }
- (void)setBluetoothIdentifier:(id)value { _bluetoothIdentifier = value; }
- (id)networkEndpoint { return _networkEndpoint; }
- (void)setNetworkEndpoint:(id)value { _networkEndpoint = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCustomDeviceRoute: bluetoothIdentifier=%p networkEndpoint=%p>", _bluetoothIdentifier, _networkEndpoint];
}
@end

@implementation AVCustomRoutingActionItem
// overrideTitle handle, type handle held real as set. No routing action item is shown and no action is performed.
- (id)init {
    self = [super init];
    if (self) { _overrideTitle = nil; _type = nil; }
    return self;
}
- (id)overrideTitle { return _overrideTitle; }
- (void)setOverrideTitle:(id)value { _overrideTitle = value; }
- (id)type { return _type; }
- (void)setType:(id)value { _type = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCustomRoutingActionItem: overrideTitle=%p type=%p>", _overrideTitle, _type];
}
@end

@implementation AVCustomRoutingController
// customActionItems handle, knownRouteIPs handle held real as set. No custom routing controller is started and no route is authorized.
- (id)init {
    self = [super init];
    if (self) { _customActionItems = nil; _knownRouteIPs = nil; }
    return self;
}
- (id)customActionItems { return _customActionItems; }
- (void)setCustomActionItems:(id)value { _customActionItems = value; }
- (id)knownRouteIPs { return _knownRouteIPs; }
- (void)setKnownRouteIPs:(id)value { _knownRouteIPs = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCustomRoutingController: customActionItems=%p knownRouteIPs=%p>", _customActionItems, _knownRouteIPs];
}
@end


@implementation AVCustomRoutingEvent
// reason handle, route handle held real as set. No custom routing event is delivered and no route is selected.
- (id)init {
    self = [super init];
    if (self) { _reason = nil; _route = nil; }
    return self;
}
- (id)reason { return _reason; }
- (void)setReason:(id)value { _reason = value; }
- (id)route { return _route; }
- (void)setRoute:(id)value { _route = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCustomRoutingEvent: reason=%p route=%p>", _reason, _route];
}
@end

@implementation AVCustomRoutingPartialIP
// address handle, mask handle held real as set. No partial IP route is matched and no route is selected.
- (id)init {
    self = [super init];
    if (self) { _address = nil; _mask = nil; }
    return self;
}
- (id)address { return _address; }
- (void)setAddress:(id)value { _address = value; }
- (id)mask { return _mask; }
- (void)setMask:(id)value { _mask = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVCustomRoutingPartialIP: address=%p mask=%p>", _address, _mask];
}
@end


@implementation AVRoutingPlaybackArbiter
// participant handle, route handle held real as set. No playback is arbitrated and no route is selected.
- (id)init {
    self = [super init];
    if (self) { _participant = nil; _route = nil; }
    return self;
}
- (id)participant { return _participant; }
- (void)setParticipant:(id)value { _participant = value; }
- (id)route { return _route; }
- (void)setRoute:(id)value { _route = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVRoutingPlaybackArbiter: participant=%p route=%p>", _participant, _route];
}
@end
