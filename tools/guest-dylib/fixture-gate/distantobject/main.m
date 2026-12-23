// App-gate fixture:
// NSDistantObject edges. Target or local
// object and proxy protocol held as real
// values in-process; connectionForProxy
// answers nil and no message is forwarded.
// Invalid values raise in the foundation
// unit test; the guest reaches valid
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

@interface GateDistantObjectViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSDistantObject *_proxy;
    NSNumber *_target;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateDistantObjectViewController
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
    [title setText:@"DistantObject"];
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

    // Plain init: no target, no protocol,
    // no connection.
    _proxy = [[NSDistantObject alloc] init];
    check(_proxy != nil);
    check([_proxy isKindOfClass:
        [NSDistantObject class]]);
    check([_proxy connectionForProxy] == nil);
    check([[_proxy description]
        containsString:@"NSDistantObject"]);
    check([[_proxy description]
        containsString:@"target: none"]);
    check([[_proxy description]
        containsString:@"local: false"]);
    check([[_proxy description]
        containsString:@"protocol: none"]);

    [_stateLabel setText:
        gateLabel(@"DistantObject Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Target init holds the object; protocol
    // holds and clears.
    _target = [NSNumber numberWithInt:7];
    _proxy = [[NSDistantObject alloc]
        initWithTarget:_target connection:nil];
    check(_proxy != nil);
    check([_proxy connectionForProxy] == nil);
    check([[_proxy description]
        containsString:@"target: held"]);
    check([[_proxy description]
        containsString:@"local: false"]);
    [_proxy setProtocolForProxy:
        (void *)[NSNumber numberWithInt:1]];
    check([[_proxy description]
        containsString:@"protocol: held"]);
    [_proxy setProtocolForProxy:nil];
    check([[_proxy description]
        containsString:@"protocol: none"]);
    check([_proxy isEqual:_proxy]);
    check(![_proxy isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Local init and factories hold real
    // values; initWithCoder clears target.
    NSDistantObject *local = [[NSDistantObject alloc]
        initWithLocal:_target connection:nil];
    check(local != nil && local != _proxy);
    check([[local description]
        containsString:@"local: true"]);
    NSDistantObject *made = [NSDistantObject
        proxyWithTarget:_target connection:nil];
    check(made != nil && made != _proxy);
    check([made connectionForProxy] == nil);
    check([[made description]
        containsString:@"target: held"]);
    NSDistantObject *madeLocal = [NSDistantObject
        proxyWithLocal:_target connection:nil];
    check(madeLocal != nil);
    check([[madeLocal description]
        containsString:@"local: true"]);
    [_proxy initWithCoder:nil];
    check([[_proxy description]
        containsString:@"target: none"]);
    check(![_proxy isEqual:made]);
    check([_proxy hash] != [made hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateDistantObjectAppDelegate : NSObject {
    UIWindow *_window;
    GateDistantObjectViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDistantObjectAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDistantObjectViewController alloc] init];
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
                [GateDistantObjectAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
