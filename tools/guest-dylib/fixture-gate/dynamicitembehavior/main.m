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
    UIDynamicItemBehavior *_subject;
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
    [title setText:@"DynamicItemBehavior"];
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
    id item1 = [[UIView alloc] init];
    id item2 = [[UIView alloc] init];
    _subject = [[UIDynamicItemBehavior alloc]
        initWithItems:[NSArray arrayWithObjects:item1, item2, nil]];
    check(_subject != nil);
    check([[_subject items] count] == 2);
    check(doubleEq([_subject density], 1));
    check([_subject allowsRotation]);
    check(![_subject isAnchored]);
    check([_subject dynamicAnimator] == nil);
    [_stateLabel setText:gateLabel(@"DynamicItemBehavior Ready")];
}

- (void)runTapped:(UIButton *)sender {
    id item = [[_subject items] objectAtIndex:0];
    [_subject setDensity:2.5];
    check(doubleEq([_subject density], 2.5));
    [_subject setElasticity:0.5];
    check(doubleEq([_subject elasticity], 0.5));
    [_subject setFriction:0.25];
    [_subject setResistance:0.75];
    [_subject setAngularResistance:1.5];
    [_subject setCharge:-2];
    check(doubleEq([_subject charge], -2));
    [_subject setAllowsRotation:NO];
    check(![_subject allowsRotation]);
    [_subject setAnchored:YES];
    check([_subject anchored]);
    id child = [[NSObject alloc] init];
    [_subject addChildBehavior:child];
    check([[_subject childBehaviors] count] == 1);
    [_subject addLinearVelocity:CGVectorMake(3, 4) forItem:item];
    [_subject addLinearVelocity:CGVectorMake(1, -1) forItem:item];
    CGVector v = [_subject linearVelocityForItem:item];
    check(doubleEq(v.dx, 4) && doubleEq(v.dy, 3));
    [_subject addAngularVelocity:1.25 forItem:item];
    check(doubleEq([_subject angularVelocityForItem:item], 1.25));
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    check([[UIDynamicItemBehavior alloc]
        initWithItems:nil] == nil);
    check([[UIDynamicItemBehavior alloc]
        initWithItems:[NSNumber numberWithInt:3]] == nil);
    [_subject setDensity:0];
    check(doubleEq([_subject density], 2.5));
    [_subject setElasticity:1.5];
    check(doubleEq([_subject elasticity], 0.5));
    [_subject addItem:nil];
    check([[_subject items] count] == 2);
    [_subject setAction:[NSNumber numberWithInt:3]];
    check([_subject action] == nil);
    check([_subject isEqual:_subject]);
    [_subject init];
    check([_subject items] == nil);
    check(doubleEq([_subject density], 1));
    check([_subject allowsRotation]);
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
