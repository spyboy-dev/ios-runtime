// App-gate fixture:
// handlers edges.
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



@interface GatePushBehaviorViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIPushBehavior *_subject;
    id _itemA;
    id _itemB;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GatePushBehaviorViewController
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
    [title setText:@"PushBehavior"];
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
    _itemA = [[NSObject alloc] init];
    _itemB = [[NSObject alloc] init];
    _subject = [[UIPushBehavior alloc] init];
    check(_subject != nil);
    check([_subject items] == nil);
    check([_subject mode] == 0);
    check(doubleEq([_subject magnitude], 0));
    check([_subject isActive] == YES);
    [_stateLabel setText:gateLabel(@"PushBehavior Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject initWithItems:
        [NSArray arrayWithObject:_itemA] mode:1];
    check([[_subject items] count] == 1);
    check([_subject mode] == 1);
    [_subject addItem:_itemB];
    [_subject removeItem:_itemA];
    check([[_subject items] count] == 1);
    [_subject setPushDirection:CGVectorMake(0, 1)];
    check(doubleEq([_subject angle], 1.5708));
    [_subject setAngle:0];
    check(doubleEq([_subject pushDirection].dx, 1));
    check(doubleEq([_subject pushDirection].dy, 0));
    [_subject setMagnitude:3];
    check(doubleEq([_subject magnitude], 3));
    [_subject setActive:NO];
    check([_subject isActive] == NO);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    [_subject addItem:nil];
    check([[_subject items] count] == 1);
    [_subject setMagnitude:-1];
    check(doubleEq([_subject magnitude], 3));
    [_subject initWithItems:
        [NSArray arrayWithObject:_itemA] mode:2];
    check([_subject mode] == 1);
    check([_subject isEqual:_subject]);
    check([[_subject description]
        containsString:@"mode=1"]);
    [_subject init];
    check([_subject items] == nil);
    check([_subject mode] == 0);
    check([_subject isActive] == YES);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GatePushBehaviorAppDelegate : NSObject {
    UIWindow *_window;
    GatePushBehaviorViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GatePushBehaviorAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GatePushBehaviorViewController alloc] init];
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
                [GatePushBehaviorAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
