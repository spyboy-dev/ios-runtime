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
