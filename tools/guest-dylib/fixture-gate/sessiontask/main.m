// App-gate fixture:
// NSURLSessionTask edges.
// Identifier, request, response, error, state,
// byte counts, description, priority, earliest
// begin date, progress and delegate held as
// real values in-process, recorded by the
// session.
// Invalid values raise in the foundation unit
// test; the guest reaches valid and nil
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

@interface GateSessionTaskViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLSessionTask *_task;
    NSURLSessionTask *_other;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateSessionTaskViewController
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
    [title setText:@"SessionTask"];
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

    // Plain init: suspended, no request, response
    // or error, zero counts, unknown expected
    // counts, priority 0.5, no description, begin
    // date or delegate, progress present.
    _task = [[NSURLSessionTask alloc] init];
    check(_task != nil);
    check([_task isKindOfClass:[NSURLSessionTask class]]);
    check([_task taskIdentifier] == 0);
    check([_task originalRequest] == nil);
    check([_task currentRequest] == nil);
    check([_task response] == nil);
    check([_task error] == nil);
    check([_task state] == NSURLSessionTaskStateSuspended);
    check([_task countOfBytesSent] == 0);
    check([_task countOfBytesReceived] == 0);
    check([_task countOfBytesExpectedToSend] == -1);
    check([_task countOfBytesExpectedToReceive] == -1);
    check([_task taskDescription] == nil);
    check([_task priority] == 0.5f);
    check([_task earliestBeginDate] == nil);
    check([_task progress] != nil);
    check([_task delegate] == nil);

    [_stateLabel setText:gateLabel(@"SessionTask Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_task setTaskDescription:@"gate-106"];
    [_task setPriority:0.25f];
    NSDate *date = [NSDate
        dateWithTimeIntervalSince1970:1700000000.0];
    [_task setEarliestBeginDate:date];
    check([[_task taskDescription]
        isEqualToString:@"gate-106"]);
    check([_task priority] == 0.25f);
    check([[_task earliestBeginDate]
        timeIntervalSince1970] == 1700000000.0);
    check([_task progress] == [_task progress]);
    // Resume and suspend move the state.
    [_task resume];
    check([_task state] == NSURLSessionTaskStateRunning);
    [_task suspend];
    check([_task state] == NSURLSessionTaskStateSuspended);
    // Identity equality; description names the
    // concrete class, identifier and state.
    check([_task isEqual:_task]);
    check(![_task isEqual:nil]);
    check([[_task description]
        containsString:@"NSURLSessionDataTask"]);
    check([[_task description]
        containsString:@"taskIdentifier: 0"]);
    check([[_task description]
        containsString:@"state: 1"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil clears description and begin date;
    // priority bounds 0.0 and 1.0 hold.
    [_task setTaskDescription:nil];
    [_task setEarliestBeginDate:nil];
    check([_task taskDescription] == nil);
    check([_task earliestBeginDate] == nil);
    [_task setPriority:0.0f];
    check([_task priority] == 0.0f);
    [_task setPriority:1.0f];
    check([_task priority] == 1.0f);
    // A second plain task is not equal and
    // hashes differently.
    _other = [[NSURLSessionTask alloc] init];
    check(_other != _task);
    check(![_task isEqual:_other]);
    check([_task hash] != [_other hash]);
    check([_other state] == NSURLSessionTaskStateSuspended);
    // Cancel completes the task with an error;
    // resume after cancel changes nothing.
    [_task cancel];
    check([_task state] == NSURLSessionTaskStateCompleted);
    check([_task error] != nil);
    [_task resume];
    check([_task state] == NSURLSessionTaskStateCompleted);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateSessionTaskAppDelegate : NSObject {
    UIWindow *_window;
    GateSessionTaskViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateSessionTaskAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateSessionTaskViewController alloc] init];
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
                [GateSessionTaskAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
