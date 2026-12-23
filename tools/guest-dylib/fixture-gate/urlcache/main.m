// App-gate fixture: NSURLCache edges. Capacities,
// disk path and cached responses held as real
// values keyed by request URL; plain init holds
// default capacities and no entries. Invalid
// input raises on the host, proven in foundation
// unit test. Labels plus swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
- (NSString *)absoluteString;
@end

@interface NSURLRequest : NSObject
+ (NSURLRequest *)requestWithURL:(NSURL *)url;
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

@interface GateURLCacheViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLRequest *_request;
    NSCachedURLResponse *_cached;
    NSURLCache *_cache;
    NSURLCache *_copy;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateURLCacheViewController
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
    [title setText:@"NSURLCache"];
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

    NSURL *url = [NSURL URLWithString:
        @"https://example.com/data"];
    _request = [NSURLRequest requestWithURL:url];
    NSURLResponse *response = [[NSURLResponse alloc]
        initWithURL:url
        MIMEType:@"text/plain"
        expectedContentLength:5
        textEncodingName:nil];
    NSData *data = [NSData dataWithBytes:"hello" length:5];
    _cached = [[NSCachedURLResponse alloc]
        initWithResponse:response data:data];
    _cache = [[NSURLCache alloc]
        initWithMemoryCapacity:1024
        diskCapacity:4096
        diskPath:@"/tmp/gate-cache"];
    check(_cache != nil);
    check([_cache isKindOfClass:[NSURLCache class]]);
    check([_cache memoryCapacity] == 1024);
    check([_cache diskCapacity] == 4096);
    check([_cache cachedResponseForRequest:_request] == nil);
    check([_cache currentMemoryUsage] == 0);
    check([_cache currentDiskUsage] == 0);
    NSURLCache *shared = [NSURLCache sharedURLCache];
    check(shared != nil);
    check([shared isKindOfClass:[NSURLCache class]]);
    check(shared == [NSURLCache sharedURLCache]);

    [_stateLabel setText:gateLabel(@"URLCache Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_cache storeCachedResponse:_cached forRequest:_request];
    check([_cache cachedResponseForRequest:_request] == _cached);
    check([_cache currentMemoryUsage] == 5);
    check([_cache currentDiskUsage] == 0);
    [_cache setMemoryCapacity:2048];
    [_cache setDiskCapacity:8192];
    check([_cache memoryCapacity] == 2048);
    check([_cache diskCapacity] == 8192);
    _copy = [_cache copy];
    check(_copy != nil);
    check(_copy != _cache);
    check([_cache isEqual:_copy]);
    check([_cache hash] == [_copy hash]);
    check(![_cache isEqual:nil]);
    check([[_cache description]
        containsString:@"NSURLCache"]);
    check([[_cache description]
        containsString:@"entries: 1"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Remove drops the entry; remove-all empties.
    [_cache removeCachedResponseForRequest:_request];
    check([_cache cachedResponseForRequest:_request] == nil);
    check(![_cache isEqual:_copy]);
    [_cache storeCachedResponse:_cached forRequest:_request];
    check([_cache cachedResponseForRequest:_request] == _cached);
    [_cache removeAllCachedResponses];
    check([_cache cachedResponseForRequest:_request] == nil);
    check([_cache currentMemoryUsage] == 0);
    // Plain init: default capacities, no entries.
    NSURLCache *plain = [[NSURLCache alloc] init];
    check([plain memoryCapacity] == 4 * 1024 * 1024);
    check([plain diskCapacity] == 20 * 1024 * 1024);
    check([plain cachedResponseForRequest:_request] == nil);
    // Nil disk path held as none.
    NSURLCache *bare = [[NSURLCache alloc]
        initWithMemoryCapacity:0
        diskCapacity:0
        diskPath:nil];
    check([bare memoryCapacity] == 0);
    check([bare diskCapacity] == 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateURLCacheAppDelegate : NSObject {
    UIWindow *_window;
    GateURLCacheViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateURLCacheAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateURLCacheViewController alloc] init];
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
                [GateURLCacheAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
