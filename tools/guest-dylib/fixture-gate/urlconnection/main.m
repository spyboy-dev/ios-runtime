// App-gate fixture:
// NSURLConnection edges.
// Request, delegate, delegate queue,
// start/cancel state and scheduled modes held
// as real values in-process; no loading.
// Invalid values raise in the foundation unit
// test; the guest reaches valid and nil
// values only.
// Labels plus swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
@end
@interface NSURLRequest : NSObject
+ (NSURLRequest *)requestWithURL:(NSURL *)url;
@end
@interface NSRunLoop : NSObject
@end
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

@interface GateURLConnectionViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLConnection *_conn;
    NSURLConnection *_other;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateURLConnectionViewController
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
    [title setText:@"URLConnection"];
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

    // Plain init holds no request, not started.
    _conn = [[NSURLConnection alloc] init];
    check(_conn != nil);
    check([_conn isKindOfClass:[NSURLConnection class]]);
    check([_conn originalRequest] == nil);
    check([_conn currentRequest] == nil);
    check([[_conn description]
        containsString:@"NSURLConnection"]);
    check([[_conn description]
        containsString:@"request: none"]);
    check([[_conn description]
        containsString:@"started: false"]);

    [_stateLabel setText:gateLabel(@"URLConnection Ready")];
}

- (void)runTapped:(UIButton *)sender {
    NSURL *url = [NSURL
        URLWithString:@"https://example.com/"];
    NSURLRequest *request =
        [NSURLRequest requestWithURL:url];
    NSURLRequest *fileRequest = [NSURLRequest
        requestWithURL:[NSURL
            URLWithString:@"file:///tmp/x"]];
    check([NSURLConnection canHandleRequest:request]);
    check(![NSURLConnection
        canHandleRequest:fileRequest]);
    _conn = [[NSURLConnection alloc]
        initWithRequest:request delegate:self
        startImmediately:NO];
    check([_conn originalRequest] == request);
    check([_conn currentRequest] == request);
    check([[_conn description]
        containsString:@"started: false"]);
    [_conn start];
    check([[_conn description]
        containsString:@"started: true"]);
    NSRunLoop *runLoop = [[NSRunLoop alloc] init];
    [_conn scheduleInRunLoop:runLoop
        forMode:@"NSDefaultRunLoopMode"];
    check([[_conn description]
        containsString:@"modes: 1"]);
    [_conn unscheduleFromRunLoop:runLoop
        forMode:@"NSDefaultRunLoopMode"];
    check([[_conn description]
        containsString:@"modes: 0"]);
    NSOperationQueue *queue =
        [[NSOperationQueue alloc] init];
    [_conn setDelegateQueue:queue];
    [_conn setDelegateQueue:nil];
    // Synchronous send loads nothing: no data.
    check([NSURLConnection
        sendSynchronousRequest:request
        returningResponse:(NSURLResponse **)0
        error:(NSError **)0] == nil);
    check([_conn isEqual:_conn]);
    check(![_conn isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    NSURLRequest *request = [NSURLRequest
        requestWithURL:[NSURL
            URLWithString:@"https://example.org/"]];
    // Factory starts; async send is accepted
    // and loads nothing in-process.
    _other = [NSURLConnection
        connectionWithRequest:request delegate:nil];
    check([_other originalRequest] == request);
    check([[_other description]
        containsString:@"started: true"]);
    NSOperationQueue *queue =
        [[NSOperationQueue alloc] init];
    [NSURLConnection sendAsynchronousRequest:request
        queue:queue completionHandler:nil];
    [_other cancel];
    check([[_other description]
        containsString:@"cancelled: true"]);
    check([[_other description]
        containsString:@"started: false"]);
    // A second connection is not equal and
    // hashes differently.
    check(_other != _conn);
    check(![_conn isEqual:_other]);
    check([_conn hash] != [_other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateURLConnectionAppDelegate : NSObject {
    UIWindow *_window;
    GateURLConnectionViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateURLConnectionAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateURLConnectionViewController alloc] init];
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
                [GateURLConnectionAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
