// App-gate fixture: Nav. The shape nearly every real
// utility app uses: a navigation stack whose root pushes
// a detail controller on tap and pops back on tap. The
// gate asserts the detail label replaces the home label
// after push and is gone again after pop, so a push that
// only updates the stack array without attaching the
// detail view fails.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

static UILabel *makeLabel(NSString *text) {
    UILabel *label = [[UILabel alloc] initWithFrame:CGRectMake(20, 120, 350, 40)];
    [label setText:text];
    [label setFont:[UIFont boldSystemFontOfSize:24]];
    [label setTextAlignment:NSTextAlignmentCenter];
    return label;
}

static UIButton *makeButton(NSString *title, id target, SEL action) {
    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(95, 300, 200, 50)];
    [button setTitle:title forState:UIControlStateNormal];
    [button setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [button setBackgroundColor:[UIColor systemBlueColor]];
    [button addTarget:target action:action
        forControlEvents:UIControlEventTouchUpInside];
    return button;
}

@interface GateNavDetailViewController : UIViewController
- (void)goBack:(UIButton *)sender;
@end

@implementation GateNavDetailViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    [self setTitle:@"Detail"];
    [view addSubview:makeLabel(@"Detail Page")];
    [view addSubview:makeButton(@"Back", self, @selector(goBack:))];
}
- (void)goBack:(UIButton *)sender {
    UINavigationController *nav = [self navigationController];
    check(nav != nil);
    check([[nav viewControllers] count] == 2);
    check([nav topViewController] == self);
    [nav popViewControllerAnimated:YES];
    check([[nav viewControllers] count] == 1);
}
@end

@interface GateNavHomeViewController : UIViewController
- (void)openDetail:(UIButton *)sender;
@end

@implementation GateNavHomeViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    [self setTitle:@"Home"];
    [view addSubview:makeLabel(@"Nav Home")];
    [view addSubview:makeButton(@"Open Detail", self, @selector(openDetail:))];
}
- (void)openDetail:(UIButton *)sender {
    UINavigationController *nav = [self navigationController];
    check(nav != nil);
    check([[nav viewControllers] count] == 1);
    GateNavDetailViewController *detail =
        [[GateNavDetailViewController alloc] init];
    [nav pushViewController:detail animated:YES];
    check([[nav viewControllers] count] == 2);
    check([nav topViewController] == detail);
}
@end

@interface GateNavAppDelegate : NSObject {
    UIWindow *_window;
    UINavigationController *_nav;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateNavAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    GateNavHomeViewController *home =
        [[GateNavHomeViewController alloc] init];
    _nav = [[UINavigationController alloc]
        initWithRootViewController:home];
    [_window setRootViewController:_nav];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    check([[_nav viewControllers] count] == 1);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateNavAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
