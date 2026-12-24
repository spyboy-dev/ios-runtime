// App-gate fixture:
// NSKeyValueObservation edges.
// Valid flag and invalidation
// count held as real values
// in-process; invalidate is
// idempotent and no KVO
// callback is faked. Labels
// plus swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)fileURLWithPath:(NSString *)path;
- (NSString *)path;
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


@interface GateKeyValueObservationViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSKeyValueObservation *_observation;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateKeyValueObservationViewController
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
    [title setText:@"KVOObservation"];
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

    // Plain init: valid, no
    // invalidations.
    _observation =
        [[NSKeyValueObservation alloc] init];
    check(_observation != nil);
    check([[_observation description]
        containsString:@"valid: true"]);
    check([[_observation description]
        containsString:@"invalidations: 0"]);

    [_stateLabel setText:
        gateLabel(@"KVOObservation Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // invalidate flips valid
    // once; a second observation
    // stays independent.
    [_observation invalidate];
    check([[_observation description]
        containsString:@"valid: false"]);
    check([[_observation description]
        containsString:@"invalidations: 1"]);
    NSKeyValueObservation *other =
        [[NSKeyValueObservation alloc] init];
    check(other != _observation);
    check([[other description]
        containsString:@"valid: true"]);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // invalidate is idempotent;
    // re-init resets, identity.
    [_observation invalidate];
    [_observation invalidate];
    check([[_observation description]
        containsString:@"invalidations: 1"]);
    [_observation init];
    check([[_observation description]
        containsString:@"valid: true"]);
    check([[_observation description]
        containsString:@"invalidations: 0"]);
    check([_observation isEqual:_observation]);
    check([[_observation description] length] > 0);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateKeyValueObservationAppDelegate : NSObject {
    UIWindow *_window;
    GateKeyValueObservationViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateKeyValueObservationAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateKeyValueObservationViewController alloc] init];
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
                [GateKeyValueObservationAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
