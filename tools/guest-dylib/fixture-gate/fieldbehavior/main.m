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
    UIFieldBehavior *_subject;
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
    [title setText:@"FieldBehavior"];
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
_subject = [[UIFieldBehavior alloc]
        radialGravityFieldPosition:CGPointMake(50, 60)];
    check(_subject != nil);
    check(doubleEq([_subject position].x, 50));
    check(doubleEq([_subject position].y, 60));
    check(doubleEq([_subject strength], 1));
    check([_subject items] == nil);
    check([_subject region] == nil);
    [_stateLabel setText:gateLabel(@"FieldBehavior Ready")];
}

- (void)runTapped:(UIButton *)sender {
id item1 = [[UIView alloc] init];
    id item2 = [[UIView alloc] init];
    [_subject addItem:item1];
    [_subject addItem:item2];
    [_subject addItem:item1];
    check([[_subject items] count] == 2);
    [_subject removeItem:item1];
    check([[_subject items] count] == 1);
    [_subject setStrength:2.5];
    [_subject setFalloff:0.5];
    [_subject setMinimumRadius:10];
    [_subject setDirection:CGVectorMake(0, -1)];
    [_subject setSmoothness:0.25];
    [_subject setAnimationSpeed:1.5];
    check(doubleEq([_subject strength], 2.5));
    check(doubleEq([_subject falloff], 0.5));
    check(doubleEq([_subject minimumRadius], 10));
    check(doubleEq([_subject direction].dy, -1));
    check(doubleEq([_subject smoothness], 0.25));
    check(doubleEq([_subject animationSpeed], 1.5));
    id made = [UIFieldBehavior
        noiseFieldWithSmoothness:0.75
        animationSpeed:2];
    check(made != nil);
    check(doubleEq([made smoothness], 0.75));
    check([UIFieldBehavior dragField] != nil);
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
check([[UIFieldBehavior alloc]
        noiseFieldSmoothness:-0.5
        animationSpeed:1] == nil);
    check([UIFieldBehavior
        fieldWithEvaluationBlock:nil] == nil);
    [_subject addItem:nil];
    check([[_subject items] count] == 1);
    [_subject setStrength:-1];
    check(doubleEq([_subject strength], 2.5));
    [_subject setPosition:CGPointMake(0.0 / 0.0, 0)];
    check(doubleEq([_subject position].x, 50));
    check([_subject isEqual:_subject]);
    [_subject init];
    check([_subject items] == nil);
    check(doubleEq([_subject strength], 1));
    check(doubleEq([_subject position].x, 0));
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
