// App-gate fixture: Refresh. A UIRefreshControl on a
// scroll view. Programmatic begin/endRefreshing round-trip
// and stay silent; a user pull past the threshold fires
// valueChanged once with isRefreshing already YES, a pull
// while refreshing fires nothing, and a short pull below
// the threshold fires nothing.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateRefreshViewController : UIViewController {
    UIScrollView *_scroll;
    UIRefreshControl *_refresh;
    UILabel *_stateLabel;
    NSInteger _events;
}
- (void)refreshChanged:(UIRefreshControl *)sender;
- (void)beginTapped:(UIButton *)sender;
- (void)endTapped:(UIButton *)sender;
- (void)updateLabel;
@end

@implementation GateRefreshViewController
- (void)updateLabel {
    [_stateLabel setText:[NSString stringWithFormat:@"Refreshing: %@ Events: %ld",
        [_refresh isRefreshing] ? @"YES" : @"NO", (long)_events]];
}
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Refresh"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _scroll = [[UIScrollView alloc] initWithFrame:CGRectMake(0, 110, 390, 400)];
    [_scroll setContentSize:CGSizeMake(390, 1200)];
    [view addSubview:_scroll];

    NSInteger i;
    for (i = 0; i < 6; i++) {
        UILabel *label = [[UILabel alloc]
            initWithFrame:CGRectMake(20, 10 + i * 160, 350, 36)];
        [label setText:[NSString stringWithFormat:@"Item %ld", (long)i]];
        [label setFont:[UIFont boldSystemFontOfSize:22]];
        [label setTextAlignment:NSTextAlignmentCenter];
        [_scroll addSubview:label];
    }

    _refresh = [[UIRefreshControl alloc] init];
    UIColor *tint = [UIColor grayColor];
    [_refresh setTintColor:tint];
    [_refresh setAttributedTitle:nil];
    [_refresh addTarget:self action:@selector(refreshChanged:)
        forControlEvents:UIControlEventValueChanged];
    [_scroll setRefreshControl:_refresh];
    check([_scroll refreshControl] == _refresh);
    check(![_refresh isRefreshing]);
    check([_refresh attributedTitle] == nil);
    check([_refresh tintColor] == tint);
    check(_events == 0);

    UIButton *begin = [UIButton buttonWithType:UIButtonTypeSystem];
    [begin setFrame:CGRectMake(20, 540, 170, 50)];
    [begin setTitle:@"Begin" forState:UIControlStateNormal];
    [begin addTarget:self action:@selector(beginTapped:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:begin];

    UIButton *end = [UIButton buttonWithType:UIButtonTypeSystem];
    [end setFrame:CGRectMake(200, 540, 170, 50)];
    [end setTitle:@"End" forState:UIControlStateNormal];
    [end addTarget:self action:@selector(endTapped:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:end];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 620, 350, 30)];
    [_stateLabel setFont:[UIFont systemFontOfSize:16]];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];
    [self updateLabel];
}
- (void)refreshChanged:(UIRefreshControl *)sender {
    check(sender == _refresh);
    check([sender isRefreshing]);
    _events++;
    [self updateLabel];
}
- (void)beginTapped:(UIButton *)sender {
    NSInteger before = _events;
    [_refresh beginRefreshing];
    [_refresh beginRefreshing];
    check([_refresh isRefreshing]);
    check(_events == before);
    [self updateLabel];
}
- (void)endTapped:(UIButton *)sender {
    NSInteger before = _events;
    [_refresh endRefreshing];
    [_refresh endRefreshing];
    check(![_refresh isRefreshing]);
    check(_events == before);
    [self updateLabel];
}
@end

@interface GateRefreshAppDelegate : NSObject {
    UIWindow *_window;
    GateRefreshViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateRefreshAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateRefreshViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateRefreshAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
