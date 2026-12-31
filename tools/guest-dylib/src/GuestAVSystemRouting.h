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

@interface AVSystemRouteDataChannel : NSObject {
@public
    id _delegate;
    id _route;
}
- (id)init;
- (id)delegate;
- (void)setDelegate:(id)value;
- (id)route;
- (void)setRoute:(id)value;
- (NSString *)description;
@end

@interface AVSystemRouteEvent : NSObject {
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

@interface AVSystemRouteMediaSession : NSObject {
@public
    id _dataChannel;
    id _playbackControl;
}
- (id)init;
- (id)dataChannel;
- (void)setDataChannel:(id)value;
- (id)playbackControl;
- (void)setPlaybackControl:(id)value;
- (NSString *)description;
@end

@interface AVSystemRouteSession : NSObject {
@public
    id _url;
    id _mode;
}
- (id)init;
- (id)url;
- (void)setUrl:(id)value;
- (id)mode;
- (void)setMode:(id)value;
- (NSString *)description;
@end

#endif
