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


@implementation AVSystemRouteDataChannel
// delegate handle, route handle held real as set. No data channel is opened and no data is received.
- (id)init {
    self = [super init];
    if (self) { _delegate = nil; _route = nil; }
    return self;
}
- (id)delegate { return _delegate; }
- (void)setDelegate:(id)value { _delegate = value; }
- (id)route { return _route; }
- (void)setRoute:(id)value { _route = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSystemRouteDataChannel: delegate=%p route=%p>", _delegate, _route];
}
@end


@implementation AVSystemRouteEvent
// reason handle, route handle held real as set. No system route event is activated and no event is delivered.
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
    return [NSString stringWithFormat:@"<AVSystemRouteEvent: reason=%p route=%p>", _reason, _route];
}
@end


@implementation AVSystemRouteMediaSession
// dataChannel handle, playbackControl handle held real as set. No media session is activated and no playback is controlled.
- (id)init {
    self = [super init];
    if (self) { _dataChannel = nil; _playbackControl = nil; }
    return self;
}
- (id)dataChannel { return _dataChannel; }
- (void)setDataChannel:(id)value { _dataChannel = value; }
- (id)playbackControl { return _playbackControl; }
- (void)setPlaybackControl:(id)value { _playbackControl = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSystemRouteMediaSession: dataChannel=%p playbackControl=%p>", _dataChannel, _playbackControl];
}
@end


@implementation AVSystemRouteSession
// url handle, mode handle held real as set. No system route session is started and no session is stopped.
- (id)init {
    self = [super init];
    if (self) { _url = nil; _mode = nil; }
    return self;
}
- (id)url { return _url; }
- (void)setUrl:(id)value { _url = value; }
- (id)mode { return _mode; }
- (void)setMode:(id)value { _mode = value; }
- (NSString *)description {
    return [NSString stringWithFormat:@"<AVSystemRouteSession: url=%p mode=%p>", _url, _mode];
}
@end
