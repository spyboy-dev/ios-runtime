// App-gate fixture:
// NSSocketPortNameServer edges.
// One shared registry in-process, apart
// from the bootstrap and message servers,
// with registered names held as real
// values and a real default name-server
// port number; no socket name service or
// remote host, so a non-nil host lookup
// answers nil. Invalid
// values raise in the foundation unit test;
// the guest reaches valid values only.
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

@interface GateSocketPortNameServerViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSSocketPortNameServer *_server;
    NSMachPort *_port;
    NSMessagePort *_other;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateSocketPortNameServerViewController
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
    [title setText:@"SocketPortNameServer"];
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

    // sharedInstance is one shared registry,
    // empty at first.
    _server = [NSSocketPortNameServer sharedInstance];
    check(_server != nil);
    check(_server ==
        [NSSocketPortNameServer sharedInstance]);
    check(_server != (id)
        [NSMessagePortNameServer
            systemDefaultPortNameServer]);
    check([_server isKindOfClass:
        [NSSocketPortNameServer class]]);
    check([_server portForName:@"gate.socknameserver"]
        == nil);
    check([[_server names] count] == 0);
    check([_server defaultNameServerPortNumber] == 0);
    check([[_server description]
        containsString:@"NSSocketPortNameServer"]);
    check([[_server description]
        containsString:@"registeredNames: 0"]);
    check([[_server description]
        containsString:
            @"defaultNameServerPortNumber: 0"]);

    [_stateLabel setText:gateLabel(@"SocketPortNameServer Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Register, look up and list for real.
    [_server setDefaultNameServerPortNumber:1234];
    check([_server defaultNameServerPortNumber]
        == 1234);
    _port = [[NSMachPort alloc] init];
    check([_server registerPort:_port
        name:@"gate.socknameserver"
        nameServerPortNumber:9999]);
    check([_server portForName:@"gate.socknameserver"]
        == _port);
    check([_server portForName:@"gate.socknameserver"
        host:nil nameServerPortNumber:7] == _port);
    check([[_server names] count] == 1);
    check([[_server names]
        containsObject:@"gate.socknameserver"]);
    check([[_server description]
        containsString:@"registeredNames: 1"]);
    check([[_server description]
        containsString:
            @"defaultNameServerPortNumber: 1234"]);
    // Its registry is its own: the bootstrap
    // and message servers do not see it.
    check([[NSMachBootstrapServer sharedInstance]
        portForName:@"gate.socknameserver"] == nil);
    check([[NSMessagePortNameServer sharedInstance]
        portForName:@"gate.socknameserver"] == nil);
    // A duplicate name is refused and the
    // old port stays.
    _other = [[NSMessagePort alloc] init];
    check(![_server registerPort:_other
        name:@"gate.socknameserver"]);
    check([_server portForName:@"gate.socknameserver"]
        == _port);
    check([_server isEqual:_server]);
    check(![_server isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // No remote host in-process: a non-nil
    // host lookup answers nil, a nil host
    // answers the registered port.
    check([_server portForName:@"gate.socknameserver"
        host:@"elsewhere"] == nil);
    check([_server portForName:@"gate.socknameserver"
        host:@"elsewhere" nameServerPortNumber:7]
        == nil);
    check([_server portForName:@"gate.socknameserver"
        host:nil] == _port);
    // Remove is real; an absent name
    // answers NO.
    check([_server removePortForName:
        @"gate.socknameserver"]);
    check(![_server removePortForName:
        @"gate.socknameserver"]);
    check([_server portForName:@"gate.socknameserver"]
        == nil);
    check([[_server names] count] == 0);
    // A fresh server is not equal and
    // hashes differently.
    NSSocketPortNameServer *fresh =
        [[NSSocketPortNameServer alloc] init];
    check(fresh != nil);
    check(fresh != _server);
    check(![_server isEqual:fresh]);
    check([_server hash] != [fresh hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateSocketPortNameServerAppDelegate : NSObject {
    UIWindow *_window;
    GateSocketPortNameServerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateSocketPortNameServerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateSocketPortNameServerViewController alloc] init];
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
                [GateSocketPortNameServerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
