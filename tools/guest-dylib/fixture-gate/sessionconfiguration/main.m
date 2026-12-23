// App-gate fixture:
// NSURLSessionConfiguration edges.
// Identifier, flags, timeouts, connection
// limit, headers, storages, policies, service
// and multipath types, TLS bounds, shared
// container, proxy dictionary and protocol
// classes held as real values in-process.
// Invalid values raise in the foundation unit
// test; the guest reaches valid and nil
// values only.
// Labels plus swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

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

@interface GateSessionConfigurationViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLSessionConfiguration *_config;
    NSURLSessionConfiguration *_copy;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateSessionConfigurationViewController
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

- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    UILabel *title = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"SessionConfiguration"];
    [title setFont:[UIFont boldSystemFontOfSize:22]];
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

    _config = [NSURLSessionConfiguration
        defaultSessionConfiguration];
    check(_config != nil);
    check([_config isKindOfClass:
        [NSURLSessionConfiguration class]]);
    check([_config identifier] == nil);
    check([_config allowsCellularAccess]);
    check(![_config waitsForConnectivity]);
    check([_config timeoutIntervalForRequest] == 60.0);
    check([_config timeoutIntervalForResource] == 604800.0);
    check([_config HTTPMaximumConnectionsPerHost] == 6);
    check([[_config HTTPAdditionalHeaders] count] == 0);
    check([_config HTTPCookieStorage] != nil);
    check([_config URLCache] != nil);
    check([_config URLCredentialStorage] != nil);
    check([_config HTTPCookieAcceptPolicy] == 0);
    check([_config requestCachePolicy] == 0);
    check([_config networkServiceType] == 0);
    check(![_config sessionSendsLaunchEvents]);
    check(![_config discretionary]);
    check([_config multipathServiceType] == 0);
    check([_config TLSMinimumSupportedProtocolVersion] == 771);
    check([_config TLSMaximumSupportedProtocolVersion] == 772);
    check([_config HTTPShouldSetCookies]);
    check([_config sharedContainerIdentifier] == nil);
    check([_config connectionProxyDictionary] == nil);
    check([[_config protocolClasses] count] == 0);
    check(![_config shouldUseExtendedBackgroundIdleMode]);

    [_stateLabel setText:
        gateLabel(@"SessionConfiguration Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_config setAllowsCellularAccess:NO];
    [_config setWaitsForConnectivity:YES];
    [_config setTimeoutIntervalForRequest:15.0];
    [_config setTimeoutIntervalForResource:120.0];
    [_config setHTTPMaximumConnectionsPerHost:2];
    NSDictionary *headers = [NSDictionary
        dictionaryWithObject:@"on" forKey:@"X-Gate"];
    [_config setHTTPAdditionalHeaders:headers];
    [_config setHTTPCookieAcceptPolicy:1];
    [_config setRequestCachePolicy:2];
    [_config setNetworkServiceType:3];
    [_config setSessionSendsLaunchEvents:YES];
    [_config setDiscretionary:YES];
    [_config setMultipathServiceType:1];
    [_config setTLSMinimumSupportedProtocolVersion:772];
    [_config setTLSMaximumSupportedProtocolVersion:772];
    [_config setHTTPShouldSetCookies:NO];
    [_config setSharedContainerIdentifier:@"group.example"];
    NSDictionary *proxy = [NSDictionary dictionary];
    [_config setConnectionProxyDictionary:proxy];
    [_config setProtocolClasses:[NSArray array]];
    [_config setShouldUseExtendedBackgroundIdleMode:YES];

    check(![_config allowsCellularAccess]);
    check([_config waitsForConnectivity]);
    check([_config timeoutIntervalForRequest] == 15.0);
    check([_config timeoutIntervalForResource] == 120.0);
    check([_config HTTPMaximumConnectionsPerHost] == 2);
    check([[[_config HTTPAdditionalHeaders]
        objectForKey:@"X-Gate"] isEqualToString:@"on"]);
    check([_config HTTPCookieAcceptPolicy] == 1);
    check([_config requestCachePolicy] == 2);
    check([_config networkServiceType] == 3);
    check([_config sessionSendsLaunchEvents]);
    check([_config discretionary]);
    check([_config multipathServiceType] == 1);
    check([_config TLSMinimumSupportedProtocolVersion] == 772);
    check([_config TLSMaximumSupportedProtocolVersion] == 772);
    check(![_config HTTPShouldSetCookies]);
    check([[_config sharedContainerIdentifier]
        isEqualToString:@"group.example"]);
    check([_config connectionProxyDictionary] == proxy);
    check([[_config protocolClasses] count] == 0);
    check([_config shouldUseExtendedBackgroundIdleMode]);
    _copy = [_config copy];
    check(_copy != nil);
    check(_copy != _config);
    check([_config isEqual:_copy]);
    check([_config hash] == [_copy hash]);
    check(![_config isEqual:nil]);
    check([[_config description]
        containsString:@"NSURLSessionConfiguration"]);
    check([[_config description]
        containsString:@"identifier: none"]);
    check([[_config description]
        containsString:@"timeoutForRequest: 15"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Background factory holds the identifier;
    // ephemeral holds its own storages.
    NSURLSessionConfiguration *background =
        [NSURLSessionConfiguration
            backgroundSessionConfigurationWithIdentifier:
                @"gate.background"];
    check(background != nil);
    check([[background identifier]
        isEqualToString:@"gate.background"]);
    check(![background isEqual:_config]);
    check([[background description]
        containsString:@"identifier: gate.background"]);
    NSURLSessionConfiguration *ephemeral =
        [NSURLSessionConfiguration
            ephemeralSessionConfiguration];
    check(ephemeral != nil);
    check([ephemeral identifier] == nil);
    check([ephemeral HTTPCookieStorage] != nil);
    check([ephemeral URLCache] != nil);
    check([ephemeral URLCredentialStorage] != nil);
    // Nil clears headers, shared container,
    // proxy and protocol classes.
    [_config setHTTPAdditionalHeaders:nil];
    [_config setSharedContainerIdentifier:nil];
    [_config setConnectionProxyDictionary:nil];
    [_config setProtocolClasses:nil];
    check([[_config HTTPAdditionalHeaders] count] == 0);
    check([_config sharedContainerIdentifier] == nil);
    check([_config connectionProxyDictionary] == nil);
    check([[_config protocolClasses] count] == 0);
    // Plain init holds the default configuration,
    // equal to a fresh default, same hash.
    NSURLSessionConfiguration *plain =
        [[NSURLSessionConfiguration alloc] init];
    NSURLSessionConfiguration *fresh =
        [NSURLSessionConfiguration
            defaultSessionConfiguration];
    check(plain != fresh);
    check([plain isEqual:fresh]);
    check([plain hash] == [fresh hash]);
    check([plain identifier] == nil);
    check([plain timeoutIntervalForRequest] == 60.0);
    check(![plain isEqual:background]);
    NSURLSessionConfiguration *plainCopy = [plain copy];
    check(plainCopy != plain);
    check([plain isEqual:plainCopy]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateSessionConfigurationAppDelegate : NSObject {
    UIWindow *_window;
    GateSessionConfigurationViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateSessionConfigurationAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateSessionConfigurationViewController alloc] init];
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
                [GateSessionConfigurationAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
