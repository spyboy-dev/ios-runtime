#ifndef GUESTAVSYSTEMROUTING_H
#define GUESTAVSYSTEMROUTING_H
#import "GuestFoundation.h"

@interface AVSystemRoute : NSObject {
@public
    id _routeDisplayName;
    id _routeSymbolName;
}
- (id)init;
- (id)routeDisplayName;
- (void)setRouteDisplayName:(id)value;
- (id)routeSymbolName;
- (void)setRouteSymbolName:(id)value;
- (NSString *)description;
@end

@interface AVSystemRouteController : NSObject {
@public
    id _observer;
    id _supportedExtensionAvailable;
}
- (id)init;
- (id)observer;
- (void)setObserver:(id)value;
- (id)supportedExtensionAvailable;
- (void)setSupportedExtensionAvailable:(id)value;
- (NSString *)description;
@end

#endif
