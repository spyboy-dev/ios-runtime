// App-gate fixture: NSNetService and
// NSNetServiceBrowser edges. Local registry only, no
// mDNS: init normalization, TXT dictionary round-trip,
// scheduled publish, browse finding the published
// service, resolve to iphone.local. with sockaddr
// addresses, collision and not-found error dictionaries,
// removal on stop, domain search, and silent unscheduled
// operation. Labels plus swatch pixels (red ready,
// green run, blue edges). Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSRunLoop : NSObject
+ (NSRunLoop *)currentRunLoop;
@end

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_fail_lines[8];
#define check(...) do { \
    if (!(__VA_ARGS__)) { \
        if (g_failures < 8) g_fail_lines[g_failures] = __LINE__; \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

static NSString *gateLabel(NSString *prefix) {
    NSString *label = [NSString stringWithFormat:
        @"%@ F:%ld@%ld", prefix,
        (long)g_failures, (long)g_first_fail];
    for (NSInteger i = 0; i < g_failures && i < 8; i++) {
        label = [label stringByAppendingFormat:
            @",%ld", (long)g_fail_lines[i]];
    }
    return label;
}

@interface GateNetRecorder : NSObject {
@public
    NSInteger _willPublish;
    NSInteger _didPublish;
    NSInteger _didNotPublish;
    NSInteger _willResolve;
    NSInteger _didResolve;
    NSInteger _didNotResolve;
    NSInteger _didStop;
    NSInteger _txtUpdates;
    NSInteger _willSearch;
    NSInteger _didStopSearch;
    NSInteger _didNotSearch;
    NSInteger _foundServices;
    NSInteger _removedServices;
    NSInteger _foundDomains;
    NSInteger _lastErrorCode;
    BOOL _lastMoreComing;
    NSNetService *_found;
    NSString *_domain;
}
@end

@implementation GateNetRecorder
- (void)netServiceWillPublish:(NSNetService *)sender {
    _willPublish++;
}
- (void)netServiceDidPublish:(NSNetService *)sender {
    _didPublish++;
}
- (void)netService:(NSNetService *)sender
    didNotPublish:(NSDictionary *)errorDict {
    _didNotPublish++;
    _lastErrorCode = [[errorDict
        objectForKey:@"NSNetServicesErrorCode"] integerValue];
}
- (void)netServiceWillResolve:(NSNetService *)sender {
    _willResolve++;
}
- (void)netServiceDidResolveAddress:(NSNetService *)sender {
    _didResolve++;
}
- (void)netService:(NSNetService *)sender
    didNotResolve:(NSDictionary *)errorDict {
    _didNotResolve++;
    _lastErrorCode = [[errorDict
        objectForKey:@"NSNetServicesErrorCode"] integerValue];
}
- (void)netServiceDidStop:(NSNetService *)sender {
    _didStop++;
}
- (void)netService:(NSNetService *)sender
    didUpdateTXTRecordData:(NSData *)data {
    _txtUpdates++;
}
- (void)netServiceBrowserWillSearch:
    (NSNetServiceBrowser *)browser {
    _willSearch++;
}
- (void)netServiceBrowserDidStopSearch:
    (NSNetServiceBrowser *)browser {
    _didStopSearch++;
}
- (void)netServiceBrowser:(NSNetServiceBrowser *)browser
    didNotSearch:(NSDictionary *)errorDict {
    _didNotSearch++;
    _lastErrorCode = [[errorDict
        objectForKey:@"NSNetServicesErrorCode"] integerValue];
}
- (void)netServiceBrowser:(NSNetServiceBrowser *)browser
    didFindDomain:(NSString *)domainString
    moreComing:(BOOL)moreDomainsComing {
    _foundDomains++;
    _domain = domainString;
    _lastMoreComing = moreDomainsComing;
}
- (void)netServiceBrowser:(NSNetServiceBrowser *)browser
    didFindService:(NSNetService *)service
    moreComing:(BOOL)moreServicesComing {
    _foundServices++;
    _found = service;
    _lastMoreComing = moreServicesComing;
}
- (void)netServiceBrowser:(NSNetServiceBrowser *)browser
    didRemoveService:(NSNetService *)service
    moreComing:(BOOL)moreServicesComing {
    _removedServices++;
    _lastMoreComing = moreServicesComing;
}
@end

@interface GateNetServiceViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    GateNetRecorder *_recorder;
    NSNetService *_service;
    NSNetServiceBrowser *_browser;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateNetServiceViewController
- (UIButton *)buttonWithTitle:(NSString *)title x:(double)x
                       action:(SEL)action inView:(UIView *)view {
    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(x, 550, 110, 50)];
    [button setTitle:title forState:UIControlStateNormal];
    [button addTarget:self action:action
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:button];
    return button;
}

- (void)scheduleService:(NSNetService *)service {
    [service setDelegate:_recorder];
    [service scheduleInRunLoop:[NSRunLoop currentRunLoop]
        forMode:@"kCFRunLoopDefaultMode"];
}

- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    UILabel *title = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"NSNetService"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];
    _swatch = [[UIView alloc]
        initWithFrame:CGRectMake(20, 180, 350, 120)];
    [_swatch setBackgroundColor:[UIColor redColor]];
    [view addSubview:_swatch];
    _stateLabel = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 330, 350, 40)];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];
    [self buttonWithTitle:@"Run" x:60
        action:@selector(runTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    _recorder = [[GateNetRecorder alloc] init];

    // Init normalization: empty domain is local., type
    // lowercased with a trailing dot, empty name is the
    // computer name. Nothing resolved yet.
    _service = [[NSNetService alloc] initWithDomain:@""
        type:@"_Gate._TCP" name:@"" port:8123];
    check(_service != nil);
    check([_service isKindOfClass:[NSNetService class]]);
    check([_service isKindOfClass:[NSObject class]]);
    check([[_service domain] isEqualToString:@"local."]);
    check([[_service type] isEqualToString:@"_gate._tcp."]);
    check([[_service name] isEqualToString:@"iphone"]);
    check([_service port] == 8123);
    check([_service hostName] == nil);
    check([[_service addresses] count] == 0);
    check([_service TXTRecordData] == nil);

    // TXT dictionary round-trip with sorted keys.
    NSDictionary *dict = [NSDictionary
        dictionaryWithObjectsAndKeys:
            @"/gate", @"path", @"/gate", @"path2", nil];
    NSData *txt = [NSNetService
        dataFromTXTRecordDictionary:dict];
    check(txt != nil);
    NSDictionary *back = [NSNetService
        dictionaryFromTXTRecordData:txt];
    check([back count] == 2);
    NSData *pathValue = [back objectForKey:@"path"];
    NSString *pathText = [[NSString alloc]
        initWithData:pathValue encoding:4];
    check([pathText isEqualToString:@"/gate"]);
    check([_service setTXTRecordData:txt]);
    check([[_service TXTRecordData] length] == [txt length]);

    // Scheduled publish: will then did, host and both
    // sockaddr addresses appear.
    [self scheduleService:_service];
    [_service publish];
    check(_recorder->_willPublish == 1);
    check(_recorder->_didPublish == 1);
    check([[_service hostName]
        isEqualToString:@"iphone.local."]);
    check([[_service addresses] count] == 2);
    NSData *v4 = [[_service addresses] objectAtIndex:0];
    const unsigned char *bytes = [v4 bytes];
    check([v4 length] == 16);
    check(bytes[0] == 16 && bytes[1] == 2);
    check(bytes[2] == 0x1f && bytes[3] == 0xbb);
    check(bytes[4] == 127 && bytes[7] == 1);
    NSData *v6 = [[_service addresses] objectAtIndex:1];
    check([v6 length] == 28);

    [_stateLabel setText:gateLabel(@"Net Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Browser finds the published service in the local
    // registry, moreComing NO on the only result. A
    // second search while searching is an activity error.
    _browser = [[NSNetServiceBrowser alloc] init];
    check([_browser isKindOfClass:
        [NSNetServiceBrowser class]]);
    check(![_browser includesPeerToPeer]);
    [_browser setIncludesPeerToPeer:YES];
    check([_browser includesPeerToPeer]);
    [_browser setDelegate:_recorder];
    [_browser scheduleInRunLoop:[NSRunLoop currentRunLoop]
        forMode:@"kCFRunLoopDefaultMode"];
    [_browser searchForServicesOfType:@"_gate._tcp."
        inDomain:@"local."];
    check(_recorder->_willSearch == 1);
    check(_recorder->_foundServices == 1);
    check(!_recorder->_lastMoreComing);
    NSNetService *found = _recorder->_found;
    check(found != nil);
    check(found != _service);
    check([[found name] isEqualToString:@"iphone"]);
    check([found port] == 8123);
    check([found hostName] == nil);
    [_browser searchForServicesOfType:@"_gate._tcp."
        inDomain:@"local."];
    check(_recorder->_didNotSearch == 1);
    check(_recorder->_lastErrorCode == -72004);

    // Resolve the found copy, then monitor its TXT.
    [self scheduleService:found];
    [found resolveWithTimeout:5.0];
    check(_recorder->_willResolve == 1);
    check(_recorder->_didResolve == 1);
    check([[found hostName]
        isEqualToString:@"iphone.local."]);
    check([[found addresses] count] == 2);
    check([found TXTRecordData] != nil);
    [found startMonitoring];
    check(_recorder->_txtUpdates == 1);
    [found stopMonitoring];

    // A rival publish of the same identity collides; a
    // resolve with nothing published is not found.
    NSNetService *rival = [[NSNetService alloc]
        initWithDomain:@"local." type:@"_gate._tcp."
        name:@"iphone" port:9000];
    [self scheduleService:rival];
    [rival publish];
    check(_recorder->_didNotPublish == 1);
    check(_recorder->_lastErrorCode == -72002);
    NSNetService *ghost = [[NSNetService alloc]
        initWithDomain:@"local." type:@"_other._tcp."
        name:@"ghost"];
    [self scheduleService:ghost];
    [ghost resolveWithTimeout:1.0];
    check(_recorder->_didNotResolve == 1);
    check(_recorder->_lastErrorCode == -72003);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Stopping the published service removes it from the
    // searching browser and reports didStop. Browser
    // stop ends the search; domain search finds local.
    [_service stop];
    check(_recorder->_removedServices == 1);
    check(_recorder->_didStop == 1);
    check([_service hostName] == nil);
    [_browser stop];
    check(_recorder->_didStopSearch == 1);
    [_browser searchForBrowsableDomains];
    check(_recorder->_foundDomains == 1);
    check([_recorder->_domain isEqualToString:@"local."]);
    check(!_recorder->_lastMoreComing);
    [_browser stop];
    check(_recorder->_didStopSearch == 2);

    // Unscheduled publish and stop stay silent.
    NSInteger published = _recorder->_didPublish;
    NSNetService *quiet = [[NSNetService alloc]
        initWithDomain:@"local." type:@"_quiet._udp."
        name:@"quiet" port:5353];
    [quiet setDelegate:_recorder];
    [quiet publish];
    check(_recorder->_didPublish == published);
    check([[quiet hostName]
        isEqualToString:@"iphone.local."]);
    [quiet stop];
    check(_recorder->_didStop == 1);

    // Malformed TXT data answers nil and NO; no listener
    // sits behind the registry.
    unsigned char raw[2] = {9, 'a'};
    NSData *bad = [NSData dataWithBytes:raw length:2];
    check([NSNetService dictionaryFromTXTRecordData:bad]
        == nil);
    check(![quiet setTXTRecordData:bad]);
    check([quiet setTXTRecordData:nil]);
    check([quiet TXTRecordData] == nil);
    id input = nil;
    id output = nil;
    check(![quiet getInputStream:&input
        outputStream:&output]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateNetServiceAppDelegate : NSObject {
    UIWindow *_window;
    GateNetServiceViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateNetServiceAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateNetServiceViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass(
                [GateNetServiceAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
