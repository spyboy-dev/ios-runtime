// App-gate fixture:
// NSConnection edges. Receive and send
// ports, root object, delegate, request
// modes and timeouts held as real values
// in-process; no port message is sent or
// received and no distant object is
// vended. Invalid values raise in the
// foundation unit test; the guest
// reaches valid values only.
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

@interface GateConnectionViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSConnection *_conn;
    NSPort *_recv;
    NSMessagePort *_send;
    NSNumber *_root;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateConnectionViewController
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
    [title setText:@"Connection"];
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

    // Plain init: no ports, no root object,
    // no delegate, default mode, zero
    // timeouts, valid.
    _conn = [[NSConnection alloc] init];
    check(_conn != nil);
    check([_conn isKindOfClass:
        [NSConnection class]]);
    check([_conn receivePort] == nil);
    check([_conn sendPort] == nil);
    check([_conn rootObject] == nil);
    check([_conn delegate] == nil);
    check([_conn isValid]);
    check([_conn requestTimeout] == 0);
    check([_conn replyTimeout] == 0);
    check([[_conn requestModes] count] == 1);
    check([[[_conn requestModes] objectAtIndex:0]
        isEqualToString:@"NSDefaultRunLoopMode"]);
    check([[_conn description]
        containsString:@"NSConnection"]);
    check([[_conn description]
        containsString:@"receivePort: none"]);
    check([[_conn description]
        containsString:@"valid: true"]);

    [_stateLabel setText:
        gateLabel(@"Connection Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Port init holds the validated ports;
    // root object, delegate, timeouts and
    // request modes hold real values.
    _recv = [[NSPort alloc] init];
    _send = [[NSMessagePort alloc] init];
    _conn = [[NSConnection alloc]
        initWithReceivePort:_recv sendPort:_send];
    check(_conn != nil);
    check([_conn receivePort] == _recv);
    check([_conn sendPort] == _send);
    _root = [NSNumber numberWithInt:7];
    [_conn setRootObject:_root];
    check([_conn rootObject] == _root);
    [_conn setDelegate:_recv];
    check([_conn delegate] == _recv);
    [_conn setRequestTimeout:2.5];
    check([_conn requestTimeout] == 2.5);
    [_conn setReplyTimeout:3];
    check([_conn replyTimeout] == 3);
    [_conn addRequestMode:@"NSConnectionReplyMode"];
    [_conn addRequestMode:@"NSConnectionReplyMode"];
    check([[_conn requestModes] count] == 2);
    check([_conn isEqual:_conn]);
    check(![_conn isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Factory holds its ports; modes remove,
    // root object clears, invalidate is
    // real and re-init restores validity.
    NSConnection *made = [NSConnection
        connectionWithReceivePort:_send
        sendPort:_recv];
    check(made != nil && made != _conn);
    check([made receivePort] == _send);
    check([made sendPort] == _recv);
    [_conn removeRequestMode:@"NSConnectionReplyMode"];
    check([[_conn requestModes] count] == 1);
    [_conn setRootObject:nil];
    check([_conn rootObject] == nil);
    [_conn invalidate];
    check(![_conn isValid]);
    check([[_conn description]
        containsString:@"valid: false"]);
    [_conn init];
    check([_conn isValid]);
    check([_conn receivePort] == nil);
    check(![_conn isEqual:made]);
    check([_conn hash] != [made hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateConnectionAppDelegate : NSObject {
    UIWindow *_window;
    GateConnectionViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateConnectionAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateConnectionViewController alloc] init];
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
                [GateConnectionAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
