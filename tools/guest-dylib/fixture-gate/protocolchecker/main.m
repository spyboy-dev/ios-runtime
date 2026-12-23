// App-gate fixture:
// NSProtocolChecker edges. Target and
// protocol held as real values
// in-process; no message is checked
// against the protocol or forwarded
// to the target.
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

@interface GateProtocolCheckerViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSProtocolChecker *_checker;
    NSNumber *_target;
    NSNumber *_proto;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateProtocolCheckerViewController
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
    [title setText:@"ProtocolChecker"];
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

    // Plain init: no target, no protocol.
    _checker = [[NSProtocolChecker alloc] init];
    check(_checker != nil);
    check([_checker isKindOfClass:
        [NSProtocolChecker class]]);
    check([_checker target] == nil);
    check([_checker protocol] == nil);
    check([[_checker description]
        containsString:@"NSProtocolChecker"]);
    check([[_checker description]
        containsString:@"target: none"]);
    check([[_checker description]
        containsString:@"protocol: none"]);

    [_stateLabel setText:
        gateLabel(@"ProtocolChecker Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Target init holds both values.
    _target = [NSNumber numberWithInt:7];
    _proto = [NSNumber numberWithInt:1];
    _checker = [[NSProtocolChecker alloc]
        initWithTarget:_target
        protocol:(void *)_proto];
    check(_checker != nil);
    check([_checker target] == _target);
    check([_checker protocol] == (void *)_proto);
    check([[_checker description]
        containsString:@"target: held"]);
    check([[_checker description]
        containsString:@"protocol: held"]);
    check([_checker isEqual:_checker]);
    check(![_checker isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Factory holds its values; re-init
    // clears both values.
    NSProtocolChecker *made = [NSProtocolChecker
        protocolCheckerWithTarget:_proto
        protocol:(void *)_target];
    check(made != nil && made != _checker);
    check([made target] == _proto);
    check([made protocol] == (void *)_target);
    check([[made description]
        containsString:@"target: held"]);
    [_checker init];
    check([_checker target] == nil);
    check([_checker protocol] == nil);
    check(![_checker isEqual:made]);
    check([_checker hash] != [made hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateProtocolCheckerAppDelegate : NSObject {
    UIWindow *_window;
    GateProtocolCheckerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateProtocolCheckerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateProtocolCheckerViewController alloc] init];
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
                [GateProtocolCheckerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
