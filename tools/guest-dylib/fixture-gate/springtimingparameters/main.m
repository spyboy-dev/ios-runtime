// App-gate fixture:
// UISpringTimingParameters edges.
// Damping ratio, physics and
// duration/bounce held real with
// only initialVelocity public; no
// spring motion is faked. Labels
// plus swatch (red/green/blue).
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

static BOOL vectorEq(CGVector v, double dx, double dy) {
    double ex = v.dx - dx, ey = v.dy - dy;
    if (ex < 0) ex = -ex;
    if (ey < 0) ey = -ey;
    return ex < 0.001 && ey < 0.001;
}


@interface GateSpringTimingViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UISpringTimingParameters *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateSpringTimingViewController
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
    [title setText:@"SpringTiming"];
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

    // Plain init: zero velocity,
    // spring type, self or nil.
    _subject =
        [[UISpringTimingParameters alloc] init];
    check(_subject != nil);
    check(vectorEq([_subject initialVelocity], 0, 0));
    check([_subject timingCurveType] ==
        UITimingCurveTypeSpring);
    check([_subject springTimingParameters] == _subject);
    check([_subject cubicTimingParameters] == nil);

    [_stateLabel setText:
        gateLabel(@"SpringTiming Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Damping ratio and velocity
    // held; duration/bounce too.
    UISpringTimingParameters *spring =
        [[UISpringTimingParameters alloc]
            initWithDampingRatio:0.7
                 initialVelocity:CGVectorMake(0.5, -0.25)];
    check(vectorEq([spring initialVelocity], 0.5, -0.25));
    check([[spring description]
        containsString:@"dampingRatio=0.7"]);
    UISpringTimingParameters *bouncy =
        [[UISpringTimingParameters alloc]
            initWithDuration:0.5 bounce:0.3];
    check(vectorEq([bouncy initialVelocity], 0, 0));
    check([[bouncy description]
        containsString:@"dampingRatio=0.7"]);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Mass/stiffness/damping init
    // derives the ratio; copy is a
    // distinct clone.
    UISpringTimingParameters *physics =
        [[UISpringTimingParameters alloc]
            initWithMass:2 stiffness:50 damping:10
         initialVelocity:CGVectorMake(1, 2)];
    check(vectorEq([physics initialVelocity], 1, 2));
    check([[physics description]
        containsString:@"dampingRatio=0.5"]);
    UISpringTimingParameters *copy =
        [physics copyWithZone:nil];
    check(copy != physics);
    check(vectorEq([copy initialVelocity], 1, 2));
    check([[copy description]
        containsString:@"dampingRatio=0.5"]);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateSpringTimingAppDelegate : NSObject {
    UIWindow *_window;
    GateSpringTimingViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateSpringTimingAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateSpringTimingViewController alloc] init];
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
                [GateSpringTimingAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
