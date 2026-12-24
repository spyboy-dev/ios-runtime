// App-gate fixture: NSURLHandle edges. Real
// loading for data URLs in
// process, http fails honestly
// with a reason, properties and
// clients held as real values.
// Invalid values raise in the
// foundation unit test; the
// guest reaches valid values
// only.
// Labels plus swatch
// (red/green/blue).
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

@interface GateURLHandleViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLHandle *_handle;
    NSURL *_dataURL;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateURLHandleViewController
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
    [title setText:@"URLHandle"];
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

    // Plain init: notLoaded, no
    // failure, no data, size -1.
    // canInit: data yes, http no,
    // nil no.
    NSURLHandle *plain =
        [[NSURLHandle alloc] init];
    check(plain != nil);
    check([plain status] == 0);
    check([plain failureReason] == nil);
    check([plain availableResourceData] == nil);
    check([plain expectedResourceDataSize] == -1);
    _dataURL = [NSURL URLWithString:
        @"data:text/plain,hi%20there"];
    NSURL *httpURL = [NSURL URLWithString:
        @"https://example.com/a.txt"];
    check([NSURLHandle canInitWithURL:_dataURL]);
    check(![NSURLHandle canInitWithURL:httpURL]);
    check(![NSURLHandle canInitWithURL:nil]);
    _handle = [[NSURLHandle alloc]
        initWithURL:_dataURL cached:YES];
    check(_handle != nil);
    check([_handle status] == 0);
    check([_handle expectedResourceDataSize] == 8);

    [_stateLabel setText:
        gateLabel(@"URLHandle Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Cached handle is found by
    // URL and really loads the
    // data payload. Properties
    // round-trip and clear.
    check([NSURLHandle
        cachedHandleForURL:_dataURL] == _handle);
    NSData *data = [_handle resourceData];
    check(data != nil && [data length] == 8);
    NSString *text = [[NSString alloc]
        initWithData:data encoding:4];
    check([text isEqualToString:@"hi there"]);
    check([_handle status] == 1);
    check([_handle failureReason] == nil);
    NSNumber *code =
        [NSNumber numberWithInteger:200];
    check([_handle writeProperty:code
        forKey:@"NSHTTPPropertyStatusCodeKey"]);
    check([_handle propertyForKeyIfAvailable:
        @"NSHTTPPropertyStatusCodeKey"] == code);
    check([_handle writeProperty:nil
        forKey:@"NSHTTPPropertyStatusCodeKey"]);
    check([_handle propertyForKey:
        @"NSHTTPPropertyStatusCodeKey"] == nil);
    [_handle addClient:self];
    [_handle addClient:self];
    check([[_handle description]
        containsString:@"clients: 1"]);
    [_handle removeClient:self];
    [_handle flushCachedData];
    check([_handle status] == 0);
    [_handle loadInBackground];
    check([_handle status] == 1);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Http fails honestly,
    // background begin and cancel,
    // subclass byte hooks,
    // failure reason, writeData,
    // class registration.
    NSURL *httpURL = [NSURL URLWithString:
        @"https://example.com/a.txt"];
    NSURLHandle *http = [[NSURLHandle alloc]
        initWithURL:httpURL cached:NO];
    check(![http loadInForeground]);
    check([http status] == 3);
    check([http failureReason] != nil);
    check([http resourceData] == nil);
    [_handle flushCachedData];
    [_handle beginLoadInBackground];
    check([_handle status] == 2);
    [_handle cancelLoadInBackground];
    check([_handle status] == 0);
    NSData *part = [NSData dataWithBytes:"part"
        length:4];
    [_handle didLoadBytes:part loadComplete:NO];
    check([_handle status] == 2);
    NSData *rest = [NSData dataWithBytes:"ial"
        length:3];
    [_handle didLoadBytes:rest loadComplete:YES];
    check([_handle status] == 1);
    check([[_handle availableResourceData]
        length] == 7);
    [_handle backgroundLoadDidFailWithReason:@"boom"];
    check([_handle status] == 3);
    check([[_handle failureReason]
        isEqualToString:@"boom"]);
    [_handle endLoadInBackground];
    NSData *payload = [NSData dataWithBytes:"written"
        length:7];
    check([_handle writeData:payload]);
    check([_handle status] == 1);
    check([[_handle availableResourceData]
        length] == 7);
    [NSURLHandle registerURLHandleClass:
        [NSURLHandle class]];
    check([_handle isEqual:_handle]);
    check(![_handle isEqual:http]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateURLHandleAppDelegate : NSObject {
    UIWindow *_window;
    GateURLHandleViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateURLHandleAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateURLHandleViewController alloc] init];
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
                [GateURLHandleAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
