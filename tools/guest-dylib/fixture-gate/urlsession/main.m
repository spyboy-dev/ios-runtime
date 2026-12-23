// App-gate fixture:
// NSURLSession edges.
// Configuration, delegate, delegate queue,
// session description and the task list held
// as real values in-process, tasks recorded
// as the factories make them.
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

@interface GateURLSessionViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLSession *_session;
    NSURLSession *_other;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateURLSessionViewController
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
    [title setText:@"URLSession"];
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

    // Plain init: default configuration, the
    // same object each call, no description,
    // delegate or delegate queue.
    _session = [[NSURLSession alloc] init];
    check(_session != nil);
    check([_session isKindOfClass:[NSURLSession class]]);
    check([_session configuration] != nil);
    check([_session configuration] ==
        [_session configuration]);
    check([[_session configuration]
        isKindOfClass:[NSURLSessionConfiguration class]]);
    check([_session sessionDescription] == nil);
    check([_session delegate] == nil);
    check([_session delegateQueue] == nil);
    // Shared session is one object.
    check([NSURLSession sharedSession] ==
        [NSURLSession sharedSession]);
    check([[NSURLSession sharedSession]
        isKindOfClass:[NSURLSession class]]);

    [_stateLabel setText:gateLabel(@"URLSession Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_session setSessionDescription:@"gate-107"];
    check([[_session sessionDescription]
        isEqualToString:@"gate-107"]);
    // A session with a configuration holds
    // that exact object.
    NSURLSessionConfiguration *config =
        [NSURLSessionConfiguration
            defaultSessionConfiguration];
    NSURLSession *made = [NSURLSession
        sessionWithConfiguration:config];
    check(made != nil);
    check([made configuration] == config);
    // Task factories record tasks carrying
    // requests; kinds differ.
    NSURL *url = [NSURL
        URLWithString:@"https://example.com/"];
    NSURLSessionDataTask *data =
        [_session dataTaskWithURL:url];
    check(data != nil);
    check([data isKindOfClass:
        [NSURLSessionDataTask class]]);
    check([data originalRequest] != nil);
    NSURLRequest *request =
        [NSURLRequest requestWithURL:url];
    NSURLSessionDownloadTask *download =
        [_session downloadTaskWithRequest:request];
    check([download isKindOfClass:
        [NSURLSessionDownloadTask class]]);
    check(download != (NSURLSessionDownloadTask *)data);
    NSURLSessionStreamTask *stream = [_session
        streamTaskWithHostName:@"example.com" port:443];
    check([stream isKindOfClass:
        [NSURLSessionStreamTask class]]);
    // Identity equality; description names the
    // class and the recorded task count.
    check([_session isEqual:_session]);
    check(![_session isEqual:nil]);
    check([[_session description]
        containsString:@"NSURLSession"]);
    check([[_session description]
        containsString:@"tasks: 3"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil description clears; nil configuration
    // holds the default configuration.
    [_session setSessionDescription:nil];
    check([_session sessionDescription] == nil);
    NSURLSession *bare = [NSURLSession
        sessionWithConfiguration:nil];
    check(bare != nil);
    check([bare configuration] != nil);
    check([bare configuration] == [bare configuration]);
    // Resume-data and websocket factories make
    // their task kinds.
    NSData *resume = [NSData dataWithBytes:"x" length:1];
    NSURLSessionDownloadTask *resumed =
        [_session downloadTaskWithResumeData:resume];
    check([resumed isKindOfClass:
        [NSURLSessionDownloadTask class]]);
    NSURL *url = [NSURL
        URLWithString:@"wss://example.com/"];
    NSURLSessionWebSocketTask *socket = [_session
        webSocketTaskWithURL:url
        protocols:[NSArray arrayWithObject:@"chat"]];
    check([socket isKindOfClass:
        [NSURLSessionWebSocketTask class]]);
    // A second plain session is not equal and
    // hashes differently.
    _other = [[NSURLSession alloc] init];
    check(_other != _session);
    check(![_session isEqual:_other]);
    check([_session hash] != [_other hash]);
    check([[_session description]
        containsString:@"tasks: 5"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateURLSessionAppDelegate : NSObject {
    UIWindow *_window;
    GateURLSessionViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateURLSessionAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateURLSessionViewController alloc] init];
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
                [GateURLSessionAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
