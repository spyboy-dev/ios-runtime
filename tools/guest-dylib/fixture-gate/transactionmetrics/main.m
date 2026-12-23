// App-gate fixture:
// NSURLSessionTaskTransactionMetrics edges.
// Request, response, protocol name, phase
// dates, fetch type, connection flags and
// byte counts held as real values recorded
// by the session; no public initializer or
// setter takes values, so the guest reaches
// plain init only: no request or response,
// no protocol name, no phase dates, fetch
// type 0, all flags false, zero byte counts.
// Recorded values proven in foundation unit
// test.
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

@interface GateTransactionMetricsViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLSessionTaskTransactionMetrics *_metrics;
    NSURLSessionTaskTransactionMetrics *_copy;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateTransactionMetricsViewController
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
    [title setText:@"TransactionMetrics"];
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

    _metrics = [[NSURLSessionTaskTransactionMetrics alloc] init];
    check(_metrics != nil);
    check([_metrics isKindOfClass:
        [NSURLSessionTaskTransactionMetrics class]]);
    check([_metrics request] == nil);
    check([_metrics response] == nil);
    check([_metrics networkProtocolName] == nil);
    check([_metrics fetchStartDate] == nil);
    check([_metrics domainLookupStartDate] == nil);
    check([_metrics domainLookupEndDate] == nil);
    check([_metrics connectStartDate] == nil);
    check([_metrics connectEndDate] == nil);
    check([_metrics secureConnectionStartDate] == nil);
    check([_metrics secureConnectionEndDate] == nil);
    check([_metrics requestStartDate] == nil);
    check([_metrics requestEndDate] == nil);
    check([_metrics responseStartDate] == nil);
    check([_metrics responseEndDate] == nil);
    check([_metrics resourceFetchType] == 0);

    [_stateLabel setText:gateLabel(@"TransactionMetrics Ready")];
}

- (void)runTapped:(UIButton *)sender {
    check(![_metrics isProxyConnection]);
    check(![_metrics isReusedConnection]);
    check(![_metrics isMultipath]);
    check(![_metrics isCellular]);
    check(![_metrics isExpensive]);
    check(![_metrics isConstrained]);
    check([_metrics requestHeaderBytesSent] == 0);
    check([_metrics requestBodyBytesSent] == 0);
    check([_metrics requestBodyBytesBeforeEncoding] == 0);
    check([_metrics responseHeaderBytesReceived] == 0);
    check([_metrics responseBodyBytesReceived] == 0);
    check([_metrics responseBodyBytesAfterDecoding] == 0);
    _copy = [_metrics copy];
    check(_copy != nil);
    check(_copy != _metrics);
    check([_metrics isEqual:_copy]);
    check([_metrics hash] == [_copy hash]);
    check(![_metrics isEqual:nil]);
    check([[_metrics description]
        containsString:@"NSURLSessionTaskTransactionMetrics"]);
    check([[_metrics description]
        containsString:@"protocol: none"]);
    check([[_metrics description]
        containsString:@"fetchType: 0"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // A second plain init is equal, same hash,
    // and holds the same empty values.
    NSURLSessionTaskTransactionMetrics *plain =
        [[NSURLSessionTaskTransactionMetrics alloc] init];
    check(plain != _metrics);
    check([_metrics isEqual:plain]);
    check([_metrics hash] == [plain hash]);
    check([plain request] == nil);
    check([plain response] == nil);
    check([plain networkProtocolName] == nil);
    check([plain fetchStartDate] == nil);
    check([plain responseEndDate] == nil);
    check([plain resourceFetchType] == 0);
    check(![plain isCellular]);
    check([plain requestBodyBytesSent] == 0);
    check([plain responseBodyBytesReceived] == 0);
    // Copy of plain is distinct and equal.
    NSURLSessionTaskTransactionMetrics *plainCopy =
        [plain copy];
    check(plainCopy != plain);
    check([plain isEqual:plainCopy]);
    check([plain hash] == [plainCopy hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateTransactionMetricsAppDelegate : NSObject {
    UIWindow *_window;
    GateTransactionMetricsViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateTransactionMetricsAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateTransactionMetricsViewController alloc] init];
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
                [GateTransactionMetricsAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
