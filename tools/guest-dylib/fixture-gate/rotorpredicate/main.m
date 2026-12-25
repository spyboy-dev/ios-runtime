// App-gate fixture:
// UIAccessibilityRotorPredicate edges.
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



@interface GateRotorPredicateViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIAccessibilityCustomRotorSearchPredicate *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateRotorPredicateViewController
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
    [title setText:@"RotorPredicate"];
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

    // Plain init: no current
    // item, direction unset.
    _subject = [[UIAccessibilityCustomRotorSearchPredicate alloc] init];
    check(_subject != nil);
    check([_subject currentItem] == nil);
    check([_subject searchDirection] == 0);


    [_stateLabel setText:
        gateLabel(@"RotorPredicate Ready")];
}

- (void)runTapped:(UIButton *)sender {

    // Current item and direction
    // held exactly.
    UIAccessibilityCustomRotorItemResult *item =
        [[UIAccessibilityCustomRotorItemResult alloc] init];
    [_subject setCurrentItem:item];
    [_subject setSearchDirection:1];
    check([_subject currentItem] == item);
    check([_subject searchDirection] == 1);
    [_subject setSearchDirection:2];
    check([_subject searchDirection] == 2);


    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {

    // Bad direction refused, old
    // value stays; description
    // names the class.
    [_subject setSearchDirection:2];
    [_subject setSearchDirection:0];
    check([_subject searchDirection] == 2);
    [_subject setSearchDirection:3];
    check([_subject searchDirection] == 2);
    [_subject setSearchDirection:-1];
    check([_subject searchDirection] == 2);
    check([[_subject description]
        containsString:@"UIAccessibilityCustomRotorSearchPredicate"]);


    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateRotorPredicateAppDelegate : NSObject {
    UIWindow *_window;
    GateRotorPredicateViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateRotorPredicateAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateRotorPredicateViewController alloc] init];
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
                [GateRotorPredicateAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
