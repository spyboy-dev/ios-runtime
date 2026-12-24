// App-gate fixture:
// UIScreenMode edges.
// Size and pixel aspect ratio
// held real; no display mode
// is switched or faked.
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



@interface GateScreenModeViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIScreenMode *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateScreenModeViewController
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
    [title setText:@"ScreenMode"];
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

    // Plain init: zero size,
    // square pixels, nothing
    // invented.
    _subject = [[UIScreenMode alloc] init];
    check(_subject != nil);
    check(doubleEq([_subject size].width, 0));
    check(doubleEq([_subject size].height, 0));
    check(doubleEq([_subject pixelAspectRatio], 1));

    [_stateLabel setText:
        gateLabel(@"ScreenMode Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Value init holds size and
    // ratio exactly.
    UIScreenMode *mode =
        [[UIScreenMode alloc]
            initWithSize:CGSizeMake(1170, 2532)
            pixelAspectRatio:1];
    check(mode != nil);
    check(doubleEq([mode size].width, 1170));
    check(doubleEq([mode size].height, 2532));
    check(doubleEq([mode pixelAspectRatio], 1));
    check(doubleEq([_subject size].width, 0));

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Invalid size or ratio is
    // refused and old values stay;
    // description names the class.
    UIScreenMode *bad =
        [[UIScreenMode alloc]
            initWithSize:CGSizeMake(-1, 100)
            pixelAspectRatio:1];
    check(bad == nil);
    bad = [[UIScreenMode alloc]
        initWithSize:CGSizeMake(100, 100)
        pixelAspectRatio:0];
    check(bad == nil);
    check(doubleEq([_subject size].width, 0));
    check(doubleEq([_subject pixelAspectRatio], 1));
    check([[_subject description]
        containsString:@"UIScreenMode"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateScreenModeAppDelegate : NSObject {
    UIWindow *_window;
    GateScreenModeViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateScreenModeAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateScreenModeViewController alloc] init];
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
                [GateScreenModeAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
