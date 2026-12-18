// App-gate fixture: Modal. The other shape nearly every
// real utility app uses: a home controller presents a
// sheet (add/edit/settings) on tap, the sheet dismisses
// itself from its Done button, and the home controller
// presents again after dismissal. The gate asserts the
// sheet label attaches on present, is gone after dismiss,
// and attaches again on re-present, so a present that only
// records presentedViewController without attaching the
// sheet view (or a dismiss that leaves it attached, or
// stale presented state blocking the second present)
// fails.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

static BOOL g_present_completion_ran = NO;
static BOOL g_dismiss_completion_ran = NO;
static UIViewController *g_home = nil;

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

@interface GateModalSheetViewController : UIViewController
- (void)done:(UIButton *)sender;
@end

@implementation GateModalSheetViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    [self setTitle:@"Sheet"];
    [view addSubview:makeLabel(@"Sheet Page")];
    [view addSubview:makeButton(@"Done", self, @selector(done:))];
}
- (void)viewDidAppear:(BOOL)animated {
    [super viewDidAppear:animated];
    check([self presentingViewController] == g_home);
    check([g_home presentedViewController] == self);
}
- (void)done:(UIButton *)sender {
    check([self presentingViewController] == g_home);
    g_dismiss_completion_ran = NO;
    [self dismissViewControllerAnimated:YES completion:^{
        g_dismiss_completion_ran = YES;
    }];
    check(g_dismiss_completion_ran);
    check([self presentingViewController] == nil);
    check([g_home presentedViewController] == nil);
}
@end

@interface GateModalHomeViewController : UIViewController
- (void)openSheet:(UIButton *)sender;
@end

@implementation GateModalHomeViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    [self setTitle:@"Home"];
    [view addSubview:makeLabel(@"Modal Home")];
    [view addSubview:makeButton(@"Open Sheet", self, @selector(openSheet:))];
}
- (void)openSheet:(UIButton *)sender {
    check([self presentedViewController] == nil);
    GateModalSheetViewController *sheet =
        [[GateModalSheetViewController alloc] init];
    [sheet setModalPresentationStyle:1]; // page sheet
    check([sheet modalPresentationStyle] == 1);
    g_present_completion_ran = NO;
    [self presentViewController:sheet animated:YES completion:^{
        g_present_completion_ran = YES;
    }];
    check(g_present_completion_ran);
    check([self presentedViewController] == sheet);
    check([sheet presentingViewController] == self);
}
@end

@interface GateModalAppDelegate : NSObject {
    UIWindow *_window;
    GateModalHomeViewController *_home;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateModalAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _home = [[GateModalHomeViewController alloc] init];
    g_home = _home;
    [_window setRootViewController:_home];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    check([_home presentedViewController] == nil);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateModalAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
