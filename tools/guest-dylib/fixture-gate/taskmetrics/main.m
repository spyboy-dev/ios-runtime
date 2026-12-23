// App-gate fixture: NSURLSessionTaskMetrics
// edges. Task interval, redirect count and
// transaction metrics held as real values
// recorded by the session; no public
// initializer or setter takes values, so the
// guest reaches plain init only: zero interval,
// zero redirects, no transactions. Recorded
// values proven in foundation unit test.
// Labels plus swatch (red/green/blue).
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

@interface GateTaskMetricsViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLSessionTaskMetrics *_metrics;
    NSURLSessionTaskMetrics *_copy;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateTaskMetricsViewController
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
    [title setText:@"NSURLSessionTaskMetrics"];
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

    _metrics = [[NSURLSessionTaskMetrics alloc] init];
    check(_metrics != nil);
    check([_metrics isKindOfClass:
        [NSURLSessionTaskMetrics class]]);
    check([_metrics redirectCount] == 0);
    NSDateInterval *interval = [_metrics taskInterval];
    check(interval != nil);
    check([interval isKindOfClass:[NSDateInterval class]]);
    check([interval duration] == 0);
    check([interval startDate] != nil);
    check([interval endDate] != nil);
    NSArray *txs = [_metrics transactionMetrics];
    check(txs != nil);
    check([txs count] == 0);

    [_stateLabel setText:gateLabel(@"TaskMetrics Ready")];
}

- (void)runTapped:(UIButton *)sender {
    _copy = [_metrics copy];
    check(_copy != nil);
    check(_copy != _metrics);
    check([_metrics isEqual:_copy]);
    check([_metrics hash] == [_copy hash]);
    check(![_metrics isEqual:nil]);
    check([[_metrics description]
        containsString:@"NSURLSessionTaskMetrics"]);
    check([[_metrics description]
        containsString:@"redirectCount: 0"]);
    check([[_metrics description]
        containsString:@"transactions: 0"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Interval and transaction array are fresh
    // objects each call over the held values.
    check([_metrics taskInterval] !=
        [_metrics taskInterval]);
    check([_metrics transactionMetrics] !=
        [_metrics transactionMetrics]);
    check([[_metrics taskInterval] duration] ==
        [[_metrics taskInterval] duration]);
    // A second plain init is equal, same hash.
    NSURLSessionTaskMetrics *plain =
        [[NSURLSessionTaskMetrics alloc] init];
    check([_metrics isEqual:plain]);
    check([_metrics hash] == [plain hash]);
    check([plain redirectCount] == 0);
    check([[plain transactionMetrics] count] == 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateTaskMetricsAppDelegate : NSObject {
    UIWindow *_window;
    GateTaskMetricsViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateTaskMetricsAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateTaskMetricsViewController alloc] init];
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
                [GateTaskMetricsAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
