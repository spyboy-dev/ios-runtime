// App-gate fixture:
// UICubicTimingParameters edges.
// Named-curve and custom control
// points held real; no animation
// is faked. Labels plus swatch
// (red/green/blue).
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

static BOOL pointEq(CGPoint p, double x, double y) {
    double dx = p.x - x, dy = p.y - y;
    if (dx < 0) dx = -dx;
    if (dy < 0) dy = -dy;
    return dx < 0.001 && dy < 0.001;
}


@interface GateCubicTimingViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UICubicTimingParameters *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateCubicTimingViewController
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
    [title setText:@"CubicTiming"];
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

    // Plain init: ease-in-out
    // curve and its real points.
    _subject =
        [[UICubicTimingParameters alloc] init];
    check(_subject != nil);
    check([_subject animationCurve] ==
        UIViewAnimationCurveEaseInOut);
    check(pointEq([_subject controlPoint1], 0.42, 0));
    check(pointEq([_subject controlPoint2], 0.58, 1));
    check([_subject timingCurveType] ==
        UITimingCurveTypeCubic);
    check([_subject cubicTimingParameters] == _subject);
    check([_subject springTimingParameters] == nil);

    [_stateLabel setText:
        gateLabel(@"CubicTiming Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Named curves hold their
    // real control points.
    UICubicTimingParameters *easeIn =
        [[UICubicTimingParameters alloc]
            initWithAnimationCurve:
                UIViewAnimationCurveEaseIn];
    check([easeIn animationCurve] ==
        UIViewAnimationCurveEaseIn);
    check(pointEq([easeIn controlPoint1], 0.42, 0));
    check(pointEq([easeIn controlPoint2], 1, 1));
    UICubicTimingParameters *easeOut =
        [[UICubicTimingParameters alloc]
            initWithAnimationCurve:
                UIViewAnimationCurveEaseOut];
    check(pointEq([easeOut controlPoint1], 0, 0));
    check(pointEq([easeOut controlPoint2], 0.58, 1));
    UICubicTimingParameters *linear =
        [[UICubicTimingParameters alloc]
            initWithAnimationCurve:
                UIViewAnimationCurveLinear];
    check(pointEq([linear controlPoint1], 0, 0));
    check(pointEq([linear controlPoint2], 1, 1));
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Custom points held as given;
    // copy is a distinct clone.
    UICubicTimingParameters *custom =
        [[UICubicTimingParameters alloc]
            initWithControlPoint1:CGPointMake(0.25, 0.1)
                    controlPoint2:CGPointMake(0.75, 0.9)];
    check(pointEq([custom controlPoint1], 0.25, 0.1));
    check(pointEq([custom controlPoint2], 0.75, 0.9));
    UICubicTimingParameters *copy =
        [custom copyWithZone:nil];
    check(copy != custom);
    check(pointEq([copy controlPoint1], 0.25, 0.1));
    check(pointEq([copy controlPoint2], 0.75, 0.9));
    check([[custom description]
        containsString:@"UICubicTimingParameters"]);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateCubicTimingAppDelegate : NSObject {
    UIWindow *_window;
    GateCubicTimingViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCubicTimingAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCubicTimingViewController alloc] init];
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
                [GateCubicTimingAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
