// App-gate fixture: Web. The WKWebView shape real apps
// build for help/about screens: loadHTMLString: pages
// with a navigation delegate, then back/forward history
// navigation. Next loads Beta, Gamma; Back twice returns
// to Alpha (a third Back is a nil no-op); Forward
// returns to Beta; Next loads Delta, truncating Gamma
// off the forward stack; Fail loads an https URL that
// cannot commit and must leave title, URL, and history
// untouched; Reload retries the failed https request
// (and fails again) without growing history. Guest side checks canGoBack/canGoForward,
// backForwardList current/back/forward items (title and
// URL), backList/forwardList counts, itemAtIndex:
// bounds, delegate sender identity and event counts;
// the host checks the exact label plus the page banner
// color in the rendered frame.
#import "GuestWebKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
#define check(condition) do { \
    if (!(condition)) { \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

static NSString *pageHTML(NSString *title, NSString *color) {
    return [NSString stringWithFormat:
        @"<html><head><title>%@</title></head><body>"
        @"<div style=\"background-color: %@; color: white;\">%@ banner</div>"
        @"<p>%@ body text.</p></body></html>",
        title, color, title, title];
}

@interface GateWebViewController : UIViewController <WKNavigationDelegate> {
    WKWebView *_web;
    UILabel *_stateLabel;
    UIButton *_nextButton;
    UIButton *_backButton;
    UIButton *_forwardButton;
    UIButton *_failButton;
    UIButton *_reloadButton;
    NSInteger _events;
    NSInteger _nextIndex;
}
- (void)nextTapped:(UIButton *)sender;
- (void)backTapped:(UIButton *)sender;
- (void)forwardTapped:(UIButton *)sender;
- (void)failTapped:(UIButton *)sender;
- (void)reloadTapped:(UIButton *)sender;
- (void)updateLabel;
@end

@implementation GateWebViewController
- (void)updateLabel {
    WKBackForwardList *list = [_web backForwardList];
    NSInteger hist = (NSInteger)[[list backList] count] + 1 +
                     (NSInteger)[[list forwardList] count];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Web: %@ back:%ld fwd:%ld hist:%ld ev:%ld F:%ld@%ld",
        [_web title], [_web canGoBack] ? 1L : 0L,
        [_web canGoForward] ? 1L : 0L, (long)hist,
        (long)_events, (long)g_failures, (long)g_first_fail]];
}
- (void)checkItem:(WKBackForwardListItem *)item
            title:(NSString *)title url:(NSString *)url {
    check(item != nil);
    check([[item title] isEqualToString:title]);
    check([[[item URL] absoluteString] isEqualToString:url]);
    check([[[item initialURL] absoluteString] isEqualToString:url]);
}
- (void)webView:(WKWebView *)webView
    didStartProvisionalNavigation:(WKNavigation *)navigation {
    check(webView == _web);
    check(navigation != nil);
    _events++;
}
- (void)webView:(WKWebView *)webView
    didFinishNavigation:(WKNavigation *)navigation {
    check(webView == _web);
    check(navigation != nil);
    _events++;
}
- (void)webView:(WKWebView *)webView
    didFailNavigation:(WKNavigation *)navigation
            withError:(NSError *)error {
    check(webView == _web);
    check(navigation != nil);
    check(error != nil);
    _events++;
}
- (UIButton *)buttonWithTitle:(NSString *)title x:(double)x
                       action:(SEL)action inView:(UIView *)view {
    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(x, 430, 66, 50)];
    [button setTitle:title forState:UIControlStateNormal];
    [button addTarget:self action:action
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:button];
    return button;
}
- (void)loadPage:(NSString *)title color:(NSString *)color
             url:(NSString *)url {
    WKNavigation *nav = [_web loadHTMLString:pageHTML(title, color)
                                     baseURL:[NSURL URLWithString:url]];
    check(nav != nil);
    check([[_web title] isEqualToString:title]);
    check([[[_web URL] absoluteString] isEqualToString:url]);
    check(![_web isLoading]);
    check([_web estimatedProgress] == 1);
}
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Web"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    WKWebViewConfiguration *config = [[WKWebViewConfiguration alloc] init];
    check([[config preferences] javaScriptEnabled]);
    _web = [[WKWebView alloc] initWithFrame:CGRectMake(20, 110, 350, 260)
                              configuration:config];
    check([_web configuration] == config);
    check([_web scrollView] != nil);
    check([_web navigationDelegate] == nil);
    check(![_web canGoBack]);
    check(![_web canGoForward]);
    check([[_web backForwardList] currentItem] == nil);
    check([[_web backForwardList] backItem] == nil);
    check([[_web backForwardList] forwardItem] == nil);
    check([[[_web backForwardList] backList] count] == 0);
    check([[[_web backForwardList] forwardList] count] == 0);
    check([_web goBack] == nil);
    check([_web goForward] == nil);
    check([_web reload] == nil);
    [_web setNavigationDelegate:self];
    check([_web navigationDelegate] == self);
    [view addSubview:_web];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 380, 350, 40)];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];

    _nextButton = [self buttonWithTitle:@"Next" x:20
                                 action:@selector(nextTapped:) inView:view];
    _backButton = [self buttonWithTitle:@"Back" x:92
                                 action:@selector(backTapped:) inView:view];
    _forwardButton = [self buttonWithTitle:@"Fwd" x:164
                                    action:@selector(forwardTapped:) inView:view];
    _failButton = [self buttonWithTitle:@"Fail" x:236
                                 action:@selector(failTapped:) inView:view];
    _reloadButton = [self buttonWithTitle:@"Reload" x:308
                                   action:@selector(reloadTapped:) inView:view];
    check([_reloadButton frame].origin.x + [_reloadButton frame].size.width <= 390);

    _nextIndex = 0;
    [self loadPage:@"Alpha" color:@"#ff0000"
               url:@"https://example.com/alpha"];
    check(![_web canGoBack]);
    check(![_web canGoForward]);
    [self checkItem:[[_web backForwardList] currentItem]
              title:@"Alpha" url:@"https://example.com/alpha"];
    check([[_web backForwardList] backItem] == nil);
    check([[_web backForwardList] forwardItem] == nil);
    check([[_web backForwardList] itemAtIndex:0] ==
          [[_web backForwardList] currentItem]);
    check([[_web backForwardList] itemAtIndex:1] == nil);
    check([[_web backForwardList] itemAtIndex:-1] == nil);
    [self updateLabel];
}
- (void)nextTapped:(UIButton *)sender {
    check(sender == _nextButton);
    _nextIndex++;
    if (_nextIndex == 1) {
        [self loadPage:@"Beta" color:@"#00ff00"
                   url:@"https://example.com/beta"];
        check([_web canGoBack]);
        check(![_web canGoForward]);
        [self checkItem:[[_web backForwardList] backItem]
                  title:@"Alpha" url:@"https://example.com/alpha"];
        [self checkItem:[[_web backForwardList] currentItem]
                  title:@"Beta" url:@"https://example.com/beta"];
        check([[[_web backForwardList] backList] count] == 1);
        check([[[_web backForwardList] forwardList] count] == 0);
    } else if (_nextIndex == 2) {
        [self loadPage:@"Gamma" color:@"#0000ff"
                   url:@"https://example.com/gamma"];
        check([_web canGoBack]);
        check(![_web canGoForward]);
        [self checkItem:[[_web backForwardList] backItem]
                  title:@"Beta" url:@"https://example.com/beta"];
        check([[[_web backForwardList] backList] count] == 2);
        check([[[_web backForwardList] forwardList] count] == 0);
    } else {
        // Delta after Forward to Beta: Gamma is truncated
        // off the forward stack, history stays three deep.
        [self loadPage:@"Delta" color:@"#ff00ff"
                   url:@"https://example.com/delta"];
        check([_web canGoBack]);
        check(![_web canGoForward]);
        [self checkItem:[[_web backForwardList] backItem]
                  title:@"Beta" url:@"https://example.com/beta"];
        [self checkItem:[[_web backForwardList] currentItem]
                  title:@"Delta" url:@"https://example.com/delta"];
        check([[_web backForwardList] forwardItem] == nil);
        check([[[_web backForwardList] backList] count] == 2);
        check([[[_web backForwardList] forwardList] count] == 0);
        check([[_web backForwardList] itemAtIndex:-2] != nil);
        check([[[[_web backForwardList] itemAtIndex:-2] title]
                  isEqualToString:@"Alpha"]);
        check([[_web backForwardList] itemAtIndex:-3] == nil);
    }
    [self updateLabel];
}
- (void)backTapped:(UIButton *)sender {
    check(sender == _backButton);
    WKNavigation *nav = [_web goBack];
    if ([[_web title] isEqualToString:@"Beta"]) {
        check(nav != nil);
        check([_web canGoBack]);
        check([_web canGoForward]);
        [self checkItem:[[_web backForwardList] backItem]
                  title:@"Alpha" url:@"https://example.com/alpha"];
        [self checkItem:[[_web backForwardList] forwardItem]
                  title:@"Gamma" url:@"https://example.com/gamma"];
        check([[[_web backForwardList] backList] count] == 1);
        check([[[_web backForwardList] forwardList] count] == 1);
    } else if ([[_web title] isEqualToString:@"Alpha"]) {
        // First Back lands here with nav; the repeat Back
        // at the start of history is a nil no-op. The
        // event count in the label separates the two.
        check([_web canGoBack] == NO);
        check([_web canGoForward]);
        [self checkItem:[[_web backForwardList] forwardItem]
                  title:@"Beta" url:@"https://example.com/beta"];
        check([[[_web backForwardList] backList] count] == 0);
        check([[[_web backForwardList] forwardList] count] == 2);
    } else {
        check(NO);
    }
    [self updateLabel];
}
- (void)forwardTapped:(UIButton *)sender {
    check(sender == _forwardButton);
    WKNavigation *nav = [_web goForward];
    check(nav != nil);
    check([[_web title] isEqualToString:@"Beta"]);
    check([_web canGoBack]);
    check([_web canGoForward]);
    [self checkItem:[[_web backForwardList] forwardItem]
              title:@"Gamma" url:@"https://example.com/gamma"];
    [self updateLabel];
}
- (void)failTapped:(UIButton *)sender {
    check(sender == _failButton);
    WKNavigation *nav = [_web loadRequest:[NSURLRequest
        requestWithURL:[NSURL URLWithString:@"https://example.com/nope"]]];
    check(nav != nil);
    // Nothing committed: Delta is still the page, its
    // URL, and the top of history.
    check([[_web title] isEqualToString:@"Delta"]);
    check([[[_web URL] absoluteString]
              isEqualToString:@"https://example.com/delta"]);
    check([_web canGoBack]);
    check(![_web canGoForward]);
    [self checkItem:[[_web backForwardList] currentItem]
              title:@"Delta" url:@"https://example.com/delta"];
    check([[[_web backForwardList] backList] count] == 2);
    check([[[_web backForwardList] forwardList] count] == 0);
    [self updateLabel];
}
- (void)reloadTapped:(UIButton *)sender {
    check(sender == _reloadButton);
    WKNavigation *nav = [_web reload];
    check(nav != nil);
    check([[_web title] isEqualToString:@"Delta"]);
    check([_web canGoBack]);
    check(![_web canGoForward]);
    check([[[_web backForwardList] backList] count] == 2);
    check([[[_web backForwardList] forwardList] count] == 0);
    [self updateLabel];
}
@end

@interface GateWebAppDelegate : NSObject {
    UIWindow *_window;
    GateWebViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateWebAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateWebViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateWebAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
