// App-gate fixture:
// NSDistantObjectRequest edges. Reply
// exception held as a real value
// in-process; no connection, conversation
// or invocation is created and no reply
// is sent anywhere.
// Invalid values raise in the foundation
// unit test; the guest reaches valid
// values only.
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

@interface GateDistantObjectRequestViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSDistantObjectRequest *_request;
    NSNumber *_exception;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateDistantObjectRequestViewController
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
    [title setText:@"DistantObjectRequest"];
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

    // Plain init: no connection, no
    // conversation, no invocation, not
    // replied, no exception.
    _request = [[NSDistantObjectRequest alloc] init];
    check(_request != nil);
    check([_request isKindOfClass:
        [NSDistantObjectRequest class]]);
    check([_request connection] == nil);
    check([_request conversation] == nil);
    check([_request invocation] == nil);
    check([[_request description]
        containsString:@"NSDistantObjectRequest"]);
    check([[_request description]
        containsString:@"connection: none"]);
    check([[_request description]
        containsString:@"conversation: none"]);
    check([[_request description]
        containsString:@"invocation: none"]);
    check([[_request description]
        containsString:@"replied: false"]);
    check([[_request description]
        containsString:@"exception: none"]);

    [_stateLabel setText:
        gateLabel(@"DistantObjectRequest Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Reply with an object exception holds
    // it and marks the request replied.
    _exception = [NSNumber numberWithInt:7];
    [_request replyWithException:
        (NSException *)_exception];
    check([_request connection] == nil);
    check([_request conversation] == nil);
    check([_request invocation] == nil);
    check([[_request description]
        containsString:@"replied: true"]);
    check([[_request description]
        containsString:@"exception: held"]);
    check([_request isEqual:_request]);
    check(![_request isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Reply with nil clears the exception
    // and stays replied; re-init clears
    // the reply state.
    [_request replyWithException:nil];
    check([[_request description]
        containsString:@"replied: true"]);
    check([[_request description]
        containsString:@"exception: none"]);
    NSDistantObjectRequest *other =
        [[NSDistantObjectRequest alloc] init];
    check(other != nil && other != _request);
    [_request init];
    check([[_request description]
        containsString:@"replied: false"]);
    check([_request connection] == nil);
    check(![_request isEqual:other]);
    check([_request hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateDistantObjectRequestAppDelegate : NSObject {
    UIWindow *_window;
    GateDistantObjectRequestViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDistantObjectRequestAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDistantObjectRequestViewController alloc] init];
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
                [GateDistantObjectRequestAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
