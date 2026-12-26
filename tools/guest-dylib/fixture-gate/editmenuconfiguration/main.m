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
    UIEditMenuConfiguration *_subject;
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
    [title setText:@"EditMenuConfiguration"];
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
    _subject = [[UIEditMenuConfiguration alloc]
        initWithIdentifier:@"menu-1"
        sourcePoint:CGPointMake(100, 200)];
    check(_subject != nil);
    check([[_subject identifier] isEqual:@"menu-1"]);
    check(doubleEq([_subject sourcePoint].x, 100));
    check(doubleEq([_subject sourcePoint].y, 200));
    check([_subject preferredArrowDirection] == 0);
    [_stateLabel setText:gateLabel(@"EditMenuConfiguration Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setPreferredArrowDirection:2];
    check([_subject preferredArrowDirection] == 2);
    id made = [UIEditMenuConfiguration
        configurationWithIdentifier:@"menu-2"
        sourcePoint:CGPointMake(10, 20)];
    check(made != nil);
    check([[made identifier] isEqual:@"menu-2"]);
    check(doubleEq([made sourcePoint].y, 20));
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    check([[UIEditMenuConfiguration alloc]
        initWithIdentifier:nil
        sourcePoint:CGPointMake(1, 1)] == nil);
    check([[UIEditMenuConfiguration alloc]
        initWithIdentifier:[NSNumber numberWithInt:3]
        sourcePoint:CGPointMake(1, 1)] == nil);
    check([UIEditMenuConfiguration
        configurationWithIdentifier:nil
        sourcePoint:CGPointMake(1, 1)] == nil);
    [_subject setPreferredArrowDirection:5];
    check([_subject preferredArrowDirection] == 2);
    [_subject setPreferredArrowDirection:-1];
    check([_subject preferredArrowDirection] == 2);
    check([_subject isEqual:_subject]);
    [_subject init];
    check([_subject identifier] == nil);
    check(doubleEq([_subject sourcePoint].x, 0));
    check([_subject preferredArrowDirection] == 0);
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
