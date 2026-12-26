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



@interface GateViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UICornerConfiguration *_subject;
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
    [title setText:@"CornerConfig"];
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
    _subject = [UICornerConfiguration
        configurationWithTopLeftRadius:4 topRightRadius:8
        bottomLeftRadius:12 bottomRightRadius:16];
    check(_subject != nil);
    check([_subject kind] == 2);
    check(doubleEq([_subject topLeftRadius], 4));
    check(doubleEq([_subject topRightRadius], 8));
    check(doubleEq([_subject bottomLeftRadius], 12));
    check(doubleEq([_subject bottomRightRadius], 16));
    check(doubleEq([_subject maximumRadius], -1));
    [_stateLabel setText:gateLabel(@"CornerConfig Ready")];
}

- (void)runTapped:(UIButton *)sender {
    id capsule = [UICornerConfiguration capsuleConfiguration];
    check(capsule != nil);
    check([capsule kind] == 0);
    check(doubleEq([capsule maximumRadius], -1));
    id capped = [UICornerConfiguration
        capsuleConfigurationWithMaximumRadius:18];
    check(doubleEq([capped maximumRadius], 18));
    id uni = [UICornerConfiguration
        configurationWithUniformTopRadius:6
        uniformBottomRadius:10];
    check([uni kind] == 9);
    check(doubleEq([uni topLeftRadius], 6));
    check(doubleEq([uni topRightRadius], 6));
    check(doubleEq([uni bottomLeftRadius], 10));
    check(doubleEq([uni bottomRightRadius], 10));
    id left = [UICornerConfiguration
        configurationWithUniformLeftRadius:3
        uniformRightRadius:7];
    check(doubleEq([left bottomLeftRadius], 3));
    check(doubleEq([left bottomRightRadius], 7));
    id uniform = [UICornerConfiguration
        configurationWithUniformRadius:9];
    check(doubleEq([uniform topLeftRadius], 9));
    check(doubleEq([uniform bottomRightRadius], 9));
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    id bad = [UICornerConfiguration
        capsuleConfigurationWithMaximumRadius:-1];
    check(bad == nil);
    id bad2 = [UICornerConfiguration
        configurationWithTopLeftRadius:1 topRightRadius:2
        bottomLeftRadius:-3 bottomRightRadius:4];
    check(bad2 == nil);
    id bad3 = [UICornerConfiguration
        configurationWithUniformRadius:-9];
    check(bad3 == nil);
    check(doubleEq([_subject topLeftRadius], 4));
    check([_subject isEqual:_subject]);
    [_subject init];
    check([_subject kind] == 0);
    check(doubleEq([_subject topLeftRadius], 0));
    check(doubleEq([_subject maximumRadius], -1));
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
