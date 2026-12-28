// App-gate fixture:
// webview edges.
// Values held real; nothing
// shown, run or faked.
// Labels plus swatch
// (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSSet : NSObject
+ (NSSet *)setWithObjects:(id)firstObject, ...;
- (NSUInteger)count;
- (BOOL)containsObject:(id)object;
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

static BOOL doubleEq(double a, double b) {
    double d = a - b;
    if (d < 0) d = -d;
    return d < 0.001;
}



@interface GateViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIWebView *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateViewController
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
    [title setText:@"WebView"];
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
    _subject = [[UIWebView alloc] init];
    check(_subject != nil);
    check([_subject delegate] == nil);
    check(![_subject scalesPageToFit]);
    check([_subject dataDetectorTypes] == 1);
    check([_subject detectsPhoneNumbers]);
    check(![_subject allowsInlineMediaPlayback]);
    check([_subject mediaPlaybackRequiresUserAction]);
    check([_subject mediaPlaybackAllowsAirPlay]);
    check(![_subject suppressesIncrementalRendering]);
    check([_subject keyboardDisplayRequiresUserAction]);
    check([_subject paginationMode] == 0);
    check([_subject paginationBreakingMode] == 0);
    check(doubleEq([_subject pageLength], 0));
    check(doubleEq([_subject gapBetweenPages], 0));
    check([_subject allowsPictureInPictureMediaPlayback]);
    check([_subject allowsLinkPreview]);
    check(![_subject canGoBack] && ![_subject canGoForward]);
    check(![_subject isLoading]);
    check([_subject pageCount] == 0);
    check([_subject request] == nil);
    check([_subject scrollView] != nil);
    check([_subject scrollView] == [_subject scrollView]);
    check([[_subject description] length] > 0);
    [_stateLabel setText:gateLabel(@"WebView Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setDelegate:self];
    check([_subject delegate] == self);
    [_subject setScalesPageToFit:YES];
    check([_subject scalesPageToFit]);
    [_subject setDataDetectorTypes:10];
    check([_subject dataDetectorTypes] == 10);
    check(![_subject detectsPhoneNumbers]);
    [_subject setDetectsPhoneNumbers:YES];
    check([_subject dataDetectorTypes] == 11);
    [_subject setAllowsInlineMediaPlayback:YES];
    check([_subject allowsInlineMediaPlayback]);
    [_subject setMediaPlaybackRequiresUserAction:NO];
    check(![_subject mediaPlaybackRequiresUserAction]);
    [_subject setMediaPlaybackAllowsAirPlay:NO];
    check(![_subject mediaPlaybackAllowsAirPlay]);
    [_subject setSuppressesIncrementalRendering:YES];
    check([_subject suppressesIncrementalRendering]);
    [_subject setKeyboardDisplayRequiresUserAction:NO];
    check(![_subject keyboardDisplayRequiresUserAction]);
    [_subject setPaginationMode:2];
    check([_subject paginationMode] == 2);
    [_subject setPaginationBreakingMode:1];
    check([_subject paginationBreakingMode] == 1);
    [_subject setPageLength:612.5];
    check(doubleEq([_subject pageLength], 612.5));
    [_subject setGapBetweenPages:12.25];
    check(doubleEq([_subject gapBetweenPages], 12.25));
    [_subject setAllowsPictureInPictureMediaPlayback:NO];
    check(![_subject allowsPictureInPictureMediaPlayback]);
    [_subject setAllowsLinkPreview:NO];
    check(![_subject allowsLinkPreview]);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    id request = [[NSObject alloc] init];
    [_subject loadRequest:request];
    check([_subject request] == request);
    check(![_subject isLoading]);
    check(![_subject canGoBack] && ![_subject canGoForward]);
    [_subject loadHTMLString:@"<p>x</p>" baseURL:nil];
    [_subject loadData:nil MIMEType:@"text/html"
        textEncodingName:@"utf-8" baseURL:nil];
    [_subject goBack];
    [_subject goForward];
    [_subject reload];
    [_subject stopLoading];
    check(![_subject isLoading]);
    check([_subject pageCount] == 0);
    check([_subject stringByEvaluatingJavaScriptFromString:@"1"] == nil);
    id fresh = [[UIWebView alloc]
        initWithFrame:CGRectMake(0, 0, 100, 80)];
    check(fresh != nil && fresh != _subject);
    check(![fresh scalesPageToFit]);
    check([fresh delegate] == nil);
    id coded = [[UIWebView alloc] initWithCoder:nil];
    check(coded != nil);
    check([coded detectsPhoneNumbers]);
    [_subject setDelegate:nil];
    check([_subject delegate] == nil);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}

@end

@interface GateAppDelegate : NSObject {
    UIWindow *_window;
    GateViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateViewController alloc] init];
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
                [GateAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
