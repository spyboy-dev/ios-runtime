// App-gate fixture:
// NSURLProtocol edges.
// Request, cached response, client and task
// held as real values in-process; properties
// real per request and key.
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

@interface GateURLProtocolViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLProtocol *_proto;
    NSURLProtocol *_other;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateURLProtocolViewController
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
    [title setText:@"URLProtocol"];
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

    // Plain init holds no request, cached
    // response, client or task.
    _proto = [[NSURLProtocol alloc] init];
    check(_proto != nil);
    check([_proto isKindOfClass:[NSURLProtocol class]]);
    check([_proto request] == nil);
    check([_proto cachedResponse] == nil);
    check([_proto client] == nil);
    check([_proto task] == nil);
    check([[_proto description]
        containsString:@"NSURLProtocol"]);
    check([[_proto description]
        containsString:@"request: none"]);

    [_stateLabel setText:gateLabel(@"URLProtocol Ready")];
}

- (void)runTapped:(UIButton *)sender {
    NSURL *url = [NSURL
        URLWithString:@"https://example.com/"];
    NSURLRequest *request =
        [NSURLRequest requestWithURL:url];
    NSCachedURLResponse *cached =
        [[NSCachedURLResponse alloc] init];
    _proto = [[NSURLProtocol alloc]
        initWithRequest:request
        cachedResponse:cached client:self];
    check([_proto request] == request);
    check([_proto cachedResponse] == cached);
    check([_proto client] == self);
    check([_proto task] == nil);
    // Base class claims nothing; canonical is
    // the request; cache equivalence by URL.
    check(![NSURLProtocol canInitWithRequest:request]);
    check([NSURLProtocol
        canonicalRequestForRequest:request] == request);
    check([NSURLProtocol
        requestIsCacheEquivalent:request
        toRequest:request]);
    NSURLRequest *other = [NSURLRequest
        requestWithURL:[NSURL
            URLWithString:@"https://example.org/"]];
    check(![NSURLProtocol
        requestIsCacheEquivalent:request
        toRequest:other]);
    // Properties are real per request and key.
    check([NSURLProtocol propertyForKey:@"gate-108"
        inRequest:request] == nil);
    [NSURLProtocol setProperty:@"held"
        forKey:@"gate-108" inRequest:request];
    check([[NSURLProtocol propertyForKey:@"gate-108"
        inRequest:request] isEqualToString:@"held"]);
    [NSURLProtocol removePropertyForKey:@"gate-108"
        inRequest:request];
    check([NSURLProtocol propertyForKey:@"gate-108"
        inRequest:request] == nil);
    // Registered guest subclasses recorded.
    check([NSURLProtocol
        registerClass:[NSURLProtocol class]]);
    [NSURLProtocol
        unregisterClass:[NSURLProtocol class]];
    check([_proto isEqual:_proto]);
    check(![_proto isEqual:nil]);
    check([[_proto description]
        containsString:@"request: set"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Task init holds the task; nil cached
    // response and client held as none; the
    // task carries no request here.
    NSURLSessionDataTask *task =
        [[NSURLSessionDataTask alloc] init];
    _other = [[NSURLProtocol alloc]
        initWithTask:task cachedResponse:nil
        client:nil];
    check([_other task] == task);
    check([_other cachedResponse] == nil);
    check([_other client] == nil);
    check([_other request] == nil);
    check(![NSURLProtocol canInitWithTask:task]);
    [_other startLoading];
    [_other stopLoading];
    // A second protocol is not equal and
    // hashes differently.
    check(_other != _proto);
    check(![_proto isEqual:_other]);
    check([_proto hash] != [_other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateURLProtocolAppDelegate : NSObject {
    UIWindow *_window;
    GateURLProtocolViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateURLProtocolAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateURLProtocolViewController alloc] init];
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
                [GateURLProtocolAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
