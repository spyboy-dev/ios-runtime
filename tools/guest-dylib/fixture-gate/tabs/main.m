// App-gate fixture: Tabs. Tab bar controller with two
// navigation stacks; Settings button selects the second
// tab, whose root pushes a detail controller.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateTabPageViewController : UIViewController {
    NSString *_pageTitle;
    NSString *_bodyText;
}
- (void)setPageTitle:(NSString *)title body:(NSString *)body;
@end

@implementation GateTabPageViewController
- (void)setPageTitle:(NSString *)title body:(NSString *)body {
    _pageTitle = title;
    _bodyText = body;
}
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    [self setTitle:_pageTitle];

    UILabel *label = [[UILabel alloc] initWithFrame:CGRectMake(20, 120, 350, 40)];
    [label setText:_bodyText];
    [label setFont:[UIFont boldSystemFontOfSize:24]];
    [label setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:label];
}
@end

@interface GateTabsViewController : UITabBarController {
    UIButton *_homeButton;
    UIButton *_settingsButton;
}
- (void)showHome:(UIButton *)sender;
- (void)showSettings:(UIButton *)sender;
@end

@implementation GateTabsViewController
- (void)viewDidLoad {
    [super viewDidLoad];

    GateTabPageViewController *home = [[GateTabPageViewController alloc] init];
    [home setPageTitle:@"Home" body:@"Home Tab"];
    [home setTabBarItem:[[UITabBarItem alloc] initWithTitle:@"Home" image:nil tag:0]];
    UINavigationController *homeNav =
        [[UINavigationController alloc] initWithRootViewController:home];

    GateTabPageViewController *settings = [[GateTabPageViewController alloc] init];
    [settings setPageTitle:@"Settings" body:@"Settings Tab"];
    [settings setTabBarItem:[[UITabBarItem alloc] initWithTitle:@"Settings" image:nil tag:1]];
    UINavigationController *settingsNav =
        [[UINavigationController alloc] initWithRootViewController:settings];

    [self setViewControllers:[NSArray arrayWithObjects:homeNav, settingsNav, nil]];
    [self setSelectedIndex:0];
    check([[self viewControllers] count] == 2);
    check([self selectedIndex] == 0);

    UIView *view = [self view];
    _homeButton = [UIButton buttonWithType:UIButtonTypeSystem];
    [_homeButton setFrame:CGRectMake(30, 640, 150, 50)];
    [_homeButton setTitle:@"Home" forState:UIControlStateNormal];
    [_homeButton setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [_homeButton setBackgroundColor:[UIColor systemBlueColor]];
    [_homeButton addTarget:self action:@selector(showHome:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:_homeButton];

    _settingsButton = [UIButton buttonWithType:UIButtonTypeSystem];
    [_settingsButton setFrame:CGRectMake(210, 640, 150, 50)];
    [_settingsButton setTitle:@"Settings" forState:UIControlStateNormal];
    [_settingsButton setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [_settingsButton setBackgroundColor:[UIColor systemBlueColor]];
    [_settingsButton addTarget:self action:@selector(showSettings:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:_settingsButton];
}
- (void)showHome:(UIButton *)sender {
    [self setSelectedIndex:0];
}
- (void)showSettings:(UIButton *)sender {
    [self setSelectedIndex:1];
    check([self selectedIndex] == 1);
}
@end

@interface GateTabsAppDelegate : NSObject {
    UIWindow *_window;
    GateTabsViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateTabsAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateTabsViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateTabsAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
