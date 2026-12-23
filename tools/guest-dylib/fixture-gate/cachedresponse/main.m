// App-gate fixture: NSCachedURLResponse edges.
// Response, data, userInfo and storagePolicy are
// held as real values; the two-argument init holds
// nil userInfo with policy Allowed, plain init holds
// nil response/data/userInfo with policy Allowed.
// Invalid input raises on the host and is proven in
// the foundation unit test instead of here. Labels
// plus swatch pixels (red ready, green run, blue
// edges).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
- (NSString *)absoluteString;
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

@interface GateCachedResponseViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSCachedURLResponse *_cached;
    NSURLResponse *_response;
    NSData *_data;
    NSDictionary *_userInfo;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateCachedResponseViewController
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
    [title setText:@"NSCachedURLResponse"];
    [title setFont:[UIFont boldSystemFontOfSize:24]];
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

    _response = [[NSURLResponse alloc]
        initWithURL:[NSURL URLWithString:
            @"https://example.com/files/report.pdf"]
        MIMEType:@"application/pdf"
        expectedContentLength:7
        textEncodingName:nil];
    _data = [NSData dataWithBytes:"widen96" length:7];
    _userInfo = [NSDictionary
        dictionaryWithObject:@"gate" forKey:@"source"];
    _cached = [[NSCachedURLResponse alloc]
        initWithResponse:_response
        data:_data
        userInfo:_userInfo
        storagePolicy:NSURLCacheStorageAllowedInMemoryOnly];
    check(_cached != nil);
    check([_cached isKindOfClass:[NSCachedURLResponse class]]);
    check([_cached response] == _response);
    check([[_cached response] MIMEType] != nil);
    check([[_cached response] expectedContentLength] == 7);
    check([_cached data] == _data);
    check([[_cached data] length] == 7);
    check([_cached userInfo] == _userInfo);
    check([[[_cached userInfo] objectForKey:@"source"]
        isEqualToString:@"gate"]);
    check([_cached storagePolicy] ==
        NSURLCacheStorageAllowedInMemoryOnly);

    [_stateLabel setText:gateLabel(@"CachedResponse Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Copy is distinct, equal, same hash and held
    // values; description names class and policy.
    NSCachedURLResponse *copy = [_cached copy];
    check(copy != nil);
    check(copy != _cached);
    check([_cached isEqual:copy]);
    check([_cached hash] == [copy hash]);
    check([copy response] == _response);
    check([copy data] == _data);
    check([copy userInfo] == _userInfo);
    check([copy storagePolicy] == 1);
    check(![_cached isEqual:nil]);
    check([[_cached description]
        containsString:@"NSCachedURLResponse"]);
    check([[_cached description]
        containsString:@"storagePolicy: 1"]);
    // Two-argument init: nil userInfo, policy Allowed.
    NSCachedURLResponse *two = [[NSCachedURLResponse alloc]
        initWithResponse:_response data:_data];
    check([two response] == _response);
    check([two data] == _data);
    check([two userInfo] == nil);
    check([two storagePolicy] == NSURLCacheStorageAllowed);
    check(![_cached isEqual:two]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Plain init: nil response/data/userInfo, policy 0.
    NSCachedURLResponse *plain =
        [[NSCachedURLResponse alloc] init];
    check(plain != nil);
    check([plain response] == nil);
    check([plain data] == nil);
    check([plain userInfo] == nil);
    check([plain storagePolicy] == NSURLCacheStorageAllowed);
    check(![plain isEqual:_cached]);
    // Nil userInfo with NotAllowed is allowed and not
    // equal to the in-memory-only entry.
    NSCachedURLResponse *notAllowed =
        [[NSCachedURLResponse alloc]
            initWithResponse:_response
            data:_data
            userInfo:nil
            storagePolicy:NSURLCacheStorageNotAllowed];
    check([notAllowed userInfo] == nil);
    check([notAllowed storagePolicy] == 2);
    check(![notAllowed isEqual:_cached]);
    check([[notAllowed description]
        containsString:@"storagePolicy: 2"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateCachedResponseAppDelegate : NSObject {
    UIWindow *_window;
    GateCachedResponseViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCachedResponseAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCachedResponseViewController alloc] init];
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
                [GateCachedResponseAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
