// App-gate fixture:
// NSSocketPort edges. Protocol family,
// socket type, protocol, socket descriptor
// and address bytes held as real values
// in-process; no socket is created, bound,
// connected or closed. Invalid values
// raise in the foundation unit test; the
// guest reaches valid values only.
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

@interface GateSocketPortViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSSocketPort *_port;
    NSSocketPort *_other;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateSocketPortViewController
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
    [title setText:@"SocketPort"];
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

    // Plain init: valid TCP-shaped defaults,
    // no descriptor, no address.
    _port = [[NSSocketPort alloc] init];
    check(_port != nil);
    check([_port isKindOfClass:[NSSocketPort class]]);
    check([_port isValid]);
    check([_port protocolFamily] == 2);
    check([_port socketType] == 1);
    check([_port protocol] == 0);
    check([_port socket] == -1);
    check([_port address] == nil);
    check([_port reservedSpaceLength] == 0);
    check([[_port description]
        containsString:@"NSSocketPort"]);
    check([[_port description]
        containsString:@"protocolFamily: 2"]);
    check([[_port description]
        containsString:@"socket: -1"]);

    [_stateLabel setText:gateLabel(@"SocketPort Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // TCP init holds the sockaddr_in bytes
    // for the port; no socket is created.
    NSSocketPort *tcp =
        [[NSSocketPort alloc] initWithTCPPort:8080];
    check([tcp protocolFamily] == 2);
    check([tcp socketType] == 1);
    check([tcp protocol] == 6);
    check([tcp socket] == -1);
    NSData *addr = [tcp address];
    check(addr != nil);
    check([addr length] == 16);
    const unsigned char *bytes = [addr bytes];
    check(bytes[0] == 16 && bytes[1] == 2);
    check(bytes[2] == 31 && bytes[3] == 144);
    // Remote TCP init holds its port bytes.
    NSSocketPort *remote = [[NSSocketPort alloc]
        initRemoteWithTCPPort:443
        host:@"example.invalid"];
    NSData *raddr = [remote address];
    check([raddr length] == 16);
    const unsigned char *rbytes = [raddr bytes];
    check(rbytes[2] == 1 && rbytes[3] == 187);
    // Family/type/protocol/address held as
    // real values; address bytes are copied.
    unsigned char raw[4] = {1, 2, 3, 4};
    NSData *rawData =
        [NSData dataWithBytes:raw length:4];
    NSSocketPort *fam = [[NSSocketPort alloc]
        initWithProtocolFamily:1 socketType:2
        protocol:0 address:rawData];
    check([fam protocolFamily] == 1);
    check([fam socketType] == 2);
    check([fam address] != rawData);
    check([[fam address] length] == 4);
    const unsigned char *fbytes =
        [[fam address] bytes];
    check(fbytes[0] == 1 && fbytes[3] == 4);
    // The factory holds a fresh valid port.
    _other = [NSSocketPort port];
    check(_other != nil && _other != _port);
    check([_other isValid]);
    check([_other protocolFamily] == 2);
    check([_port isEqual:_port]);
    check(![_port isEqual:_other]);
    check(![_port isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil address holds none.
    NSSocketPort *remote = [[NSSocketPort alloc]
        initRemoteWithProtocolFamily:2 socketType:1
        protocol:6 address:nil];
    check([remote address] == nil);
    check([remote protocol] == 6);
    // The socket descriptor is held as a
    // value only; nothing is closed.
    NSSocketPort *sock = [[NSSocketPort alloc]
        initWithProtocolFamily:2 socketType:1
        protocol:6 socket:42];
    check([sock socket] == 42);
    check([[sock description]
        containsString:@"socket: 42"]);
    // Invalidate is real and idempotent;
    // held values stay.
    [sock invalidate];
    check(![sock isValid]);
    [sock invalidate];
    check(![sock isValid]);
    check([sock socket] == 42);
    // A fresh port is not equal and hashes
    // differently.
    check(![_port isEqual:sock]);
    check([_port hash] != [sock hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateSocketPortAppDelegate : NSObject {
    UIWindow *_window;
    GateSocketPortViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateSocketPortAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateSocketPortViewController alloc] init];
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
                [GateSocketPortAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
