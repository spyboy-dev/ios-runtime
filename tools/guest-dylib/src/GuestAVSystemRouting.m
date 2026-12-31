#import "GuestAVSystemRouting.h"

@implementation AVSystemRoute
// routeDisplayName handle, routeSymbolName handle held real as set. No system route is selected and no session is started.
- (id)init {
    self = [super init];
    if (self) { _routeDisplayName = nil; _routeSymbolName = nil; }
    return self;
}
- (id)routeDisplayName { return _routeDisplayName; }
- (void)setRouteDisplayName:(id)value { _routeDisplayName = value; }
- (id)routeSymbolName { return _routeSymbolName; }
- (void)setRouteSymbolName:(id)value { _routeSymbolName = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSystemRoute: routeDisplayName=%p routeSymbolName=%p>", _routeDisplayName, _routeSymbolName];
}
@end


@implementation AVSystemRouteController
// observer handle, supportedExtensionAvailable handle held real as set. No system route controller is started and no observer is notified.
- (id)init {
    self = [super init];
    if (self) { _observer = nil; _supportedExtensionAvailable = nil; }
    return self;
}
- (id)observer { return _observer; }
- (void)setObserver:(id)value { _observer = value; }
- (id)supportedExtensionAvailable { return _supportedExtensionAvailable; }
- (void)setSupportedExtensionAvailable:(id)value { _supportedExtensionAvailable = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSystemRouteController: observer=%p supportedExtensionAvailable=%p>", _observer, _supportedExtensionAvailable];
}
@end
