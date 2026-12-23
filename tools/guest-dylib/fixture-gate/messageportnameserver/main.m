// App-gate fixture:
// NSMessagePortNameServer edges.
// One shared registry in-process, the
// system default name server, apart from
// the bootstrap server, with registered
// names held as real values; no name
// service or remote host, so a non-nil
// host lookup answers nil. Invalid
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

@interface GateMessagePortNameServerViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSMessagePortNameServer *_server;
    NSMachPort *_port;
    NSMessagePort *_other;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateMessagePortNameServerViewController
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
    [title setText:@"MessagePortNameServer"];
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
    _server = [NSMessagePortNameServer sharedInstance];
    check(_server != nil);
    check(_server ==
        [NSMessagePortNameServer sharedInstance]);
    check(_server ==
        [NSMessagePortNameServer
            systemDefaultPortNameServer]);
    check([_server isKindOfClass:
        [NSMessagePortNameServer class]]);
    check([_server portForName:@"gate.msgnameserver"]
        == nil);
    check([[_server names] count] == 0);
    check([[_server description]
        containsString:@"NSMessagePortNameServer"]);
    check([[_server description]
        containsString:@"registeredNames: 0"]);

    [_stateLabel setText:gateLabel(@"MessagePortNameServer Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Register, look up and list for real.
    _port = [[NSMachPort alloc] init];
    check([_server registerPort:_port
        name:@"gate.msgnameserver"]);
    check([_server portForName:@"gate.msgnameserver"]
        == _port);
    check([[_server names] count] == 1);
    check([[_server names]
        containsObject:@"gate.msgnameserver"]);
    check([[_server description]
        containsString:@"registeredNames: 1"]);
    // Its registry is its own: the
    // bootstrap server does not see it.
    check([[NSMachBootstrapServer sharedInstance]
        portForName:@"gate.msgnameserver"] == nil);
    // A duplicate name is refused and the
    // old port stays.
    _other = [[NSMessagePort alloc] init];
    check(![_server registerPort:_other
        name:@"gate.msgnameserver"]);
    check([_server portForName:@"gate.msgnameserver"]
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
    check([_server portForName:@"gate.msgnameserver"
        host:@"elsewhere"] == nil);
    check([_server portForName:@"gate.msgnameserver"
        host:nil] == _port);
    // Remove is real; an absent name
    // answers NO.
    check([_server removePortForName:
        @"gate.msgnameserver"]);
    check(![_server removePortForName:
        @"gate.msgnameserver"]);
    check([_server portForName:@"gate.msgnameserver"]
        == nil);
    check([[_server names] count] == 0);
    // A fresh server is not equal and
    // hashes differently.
    NSMessagePortNameServer *fresh =
        [[NSMessagePortNameServer alloc] init];
    check(fresh != nil);
    check(fresh != _server);
    check(![_server isEqual:fresh]);
    check([_server hash] != [fresh hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateMessagePortNameServerAppDelegate : NSObject {
    UIWindow *_window;
    GateMessagePortNameServerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateMessagePortNameServerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateMessagePortNameServerViewController alloc] init];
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
                [GateMessagePortNameServerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
