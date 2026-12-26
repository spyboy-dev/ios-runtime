// App-gate fixture:
// handlers edges.
// Values held real; nothing
// shown, run or faked.
// Labels plus swatch
// (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);
@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
@end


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



@interface GateViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIFocusMovementHint *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateViewController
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
    [title setText:@"FocusMovementHint"];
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
_subject = [[UIFocusMovementHint alloc] init];
    check(_subject != nil);
    check(doubleEq([_subject movementDirection].dx, 0));
    check(doubleEq([_subject translation].dy, 0));
    check(doubleEq([_subject rotation].dx, 0));
    check(doubleEq([_subject interactionTransform].m11, 1));
    check(doubleEq([_subject interactionTransform].m22, 1));
    check(doubleEq([_subject perspectiveTransform].m44, 1));
    [_stateLabel setText:gateLabel(@"FocusMovementHint Ready")];
}

- (void)runTapped:(UIButton *)sender {
    CATransform3D moved = CATransform3DIdentity;
    moved.m41 = 30;
    moved.m42 = -4;
    CATransform3D persp = CATransform3DIdentity;
    persp.m34 = -0.001;
    [_subject initWithMovementDirection:CGVectorMake(1, 0)
        translation:CGVectorMake(12, -3)
        rotation:CGVectorMake(0.1, -0.2)
        interactionTransform:moved
        perspectiveTransform:persp];
    check(doubleEq([_subject movementDirection].dx, 1));
    check(doubleEq([_subject translation].dx, 12));
    check(doubleEq([_subject translation].dy, -3));
    check(doubleEq([_subject rotation].dy, -0.2));
    check(doubleEq([_subject interactionTransform].m41, 30));
    check(doubleEq([_subject perspectiveTransform].m34, -0.001));
    [_subject setTranslation:CGVectorMake(5, 6)];
    check(doubleEq([_subject translation].dx, 5));
    id copy = [_subject copy];
    check(copy != nil);
    check(copy != _subject);
    check(doubleEq([copy translation].dy, 6));
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    double nanValue = 0.0 / 0.0;
    check([[UIFocusMovementHint alloc]
        initWithMovementDirection:CGVectorMake(nanValue, 0)
        translation:CGVectorMake(0, 0)
        rotation:CGVectorMake(0, 0)
        interactionTransform:CATransform3DIdentity
        perspectiveTransform:CATransform3DIdentity] == nil);
    CATransform3D bad = CATransform3DIdentity;
    bad.m11 = nanValue;
    check([[UIFocusMovementHint alloc]
        initWithMovementDirection:CGVectorMake(0, 0)
        translation:CGVectorMake(0, 0)
        rotation:CGVectorMake(0, 0)
        interactionTransform:bad
        perspectiveTransform:CATransform3DIdentity] == nil);
    [_subject setMovementDirection:CGVectorMake(nanValue, 0)];
    check(doubleEq([_subject movementDirection].dx, 1));
    [_subject setInteractionTransform:bad];
    check(doubleEq([_subject interactionTransform].m41, 30));
    check([_subject isEqual:_subject]);
    [_subject init];
    check(doubleEq([_subject translation].dx, 0));
    check(doubleEq([_subject perspectiveTransform].m34, 0));
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateAppDelegate : NSObject {
    UIWindow *_window;
    GateViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateViewController alloc] init];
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
                [GateAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
