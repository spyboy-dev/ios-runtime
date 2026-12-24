// App-gate fixture:
// UIAccelerometer edges.
// Shared singleton, weak-held
// delegate and interval held;
// no motion event is faked.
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



@interface GateAccelerometerDelegate : NSObject {
@public
    NSInteger _calls;
}
- (void)accelerometer:(UIAccelerometer *)accelerometer
        didAccelerate:(UIAcceleration *)acceleration;
@end

@implementation GateAccelerometerDelegate
- (void)accelerometer:(UIAccelerometer *)accelerometer
        didAccelerate:(UIAcceleration *)acceleration {
    _calls++;
}
@end

@interface GateAccelerometerViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIAccelerometer *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateAccelerometerViewController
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
    [title setText:@"Accelerometer"];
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

    // Shared singleton: same
    // object, nil delegate and
    // zero interval by default.
    _subject = [UIAccelerometer sharedAccelerometer];
    check(_subject != nil);
    check([UIAccelerometer sharedAccelerometer] ==
        _subject);
    check([_subject delegate] == nil);
    check(doubleEq([_subject updateInterval], 0));

    [_stateLabel setText:
        gateLabel(@"Accelerometer Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Delegate and interval held
    // as set; no event delivered.
    GateAccelerometerDelegate *delegate =
        [[GateAccelerometerDelegate alloc] init];
    [_subject setDelegate:delegate];
    check([_subject delegate] == delegate);
    [_subject setUpdateInterval:0.05];
    check(doubleEq([_subject updateInterval], 0.05));
    check(delegate->_calls == 0);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Clearing delegate holds;
    // interval re-set; description
    // names the class. Still no
    // fake motion event.
    [_subject setDelegate:nil];
    check([_subject delegate] == nil);
    [_subject setUpdateInterval:0.1];
    check(doubleEq([_subject updateInterval], 0.1));
    check([[_subject description]
        containsString:@"UIAccelerometer"]);
    check([UIAccelerometer sharedAccelerometer] ==
        _subject);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateAccelerometerAppDelegate : NSObject {
    UIWindow *_window;
    GateAccelerometerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAccelerometerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateAccelerometerViewController alloc] init];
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
                [GateAccelerometerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
