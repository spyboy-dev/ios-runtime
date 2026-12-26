// App-gate fixture:
// UIBarMinimization edges.
// Values held real; nothing
// shown, run or faked.
// Labels plus swatch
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

static BOOL doubleEq(double a, double b) {
    double d = a - b;
    if (d < 0) d = -d;
    return d < 0.001;
}



@interface GateBarMinimizationViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIBarMinimization *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateBarMinimizationViewController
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
    [title setText:@"BarMinimization"];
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

    // Plain init: all behaviors
    // automatic.
    _subject = [[UIBarMinimization alloc] init];
    check(_subject != nil);
    check([_subject minimizationBehavior] == 0);
    check([_subject restorationBehavior] == 0);
    check([_subject safeAreaAdjustment] == 0);


    [_stateLabel setText:
        gateLabel(@"BarMinimization Ready")];
}

- (void)runTapped:(UIButton *)sender {

    // Behaviors held exactly;
    // setters move them back.
    [_subject setMinimizationBehavior:3];
    [_subject setRestorationBehavior:1];
    [_subject setSafeAreaAdjustment:2];
    check([_subject minimizationBehavior] == 3);
    check([_subject restorationBehavior] == 1);
    check([_subject safeAreaAdjustment] == 2);
    [_subject setMinimizationBehavior:1];
    check([_subject minimizationBehavior] == 1);


    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {

    // Unknown behaviors refused,
    // old values stay;
    // description names the class.
    [_subject setMinimizationBehavior:4];
    [_subject setMinimizationBehavior:-1];
    [_subject setRestorationBehavior:2];
    [_subject setSafeAreaAdjustment:3];
    check([_subject minimizationBehavior] == 1);
    check([_subject restorationBehavior] == 1);
    check([_subject safeAreaAdjustment] == 2);
    check([[_subject description]
        containsString:@"UIBarMinimization"]);


    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateBarMinimizationAppDelegate : NSObject {
    UIWindow *_window;
    GateBarMinimizationViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateBarMinimizationAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateBarMinimizationViewController alloc] init];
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
                [GateBarMinimizationAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
