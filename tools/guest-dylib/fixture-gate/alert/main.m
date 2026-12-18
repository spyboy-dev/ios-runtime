// App-gate fixture: Alert. The confirm shape nearly every
// real utility app uses: a home controller presents a
// UIAlertController on tap, the user taps an action button,
// the alert dismisses and that action's handler runs (and
// only that handler). Round one taps Delete (destructive),
// round two presents again and taps Cancel, so a present
// that never attaches the alert view, buttons that do not
// hit-test, a handler that runs before dismissal or not at
// all, or stale presented state blocking the second alert
// all fail. The result label reads "Choice: none", then
// "Choice: deleted", then "Choice: cancelled".
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

static UIViewController *g_home = nil;
static UILabel *g_choice_label = nil;

static UILabel *makeLabel(NSString *text, CGFloat y) {
    UILabel *label = [[UILabel alloc] initWithFrame:CGRectMake(20, y, 350, 40)];
    [label setText:text];
    [label setFont:[UIFont boldSystemFontOfSize:24]];
    [label setTextAlignment:NSTextAlignmentCenter];
    return label;
}

@interface GateAlertHomeViewController : UIViewController
- (void)openAlert:(UIButton *)sender;
@end

@implementation GateAlertHomeViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    [self setTitle:@"Home"];
    [view addSubview:makeLabel(@"Alert Home", 120)];
    g_choice_label = makeLabel(@"Choice: none", 170);
    [view addSubview:g_choice_label];
    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(95, 300, 200, 50)];
    [button setTitle:@"Show Alert" forState:UIControlStateNormal];
    [button setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [button setBackgroundColor:[UIColor systemBlueColor]];
    [button addTarget:self action:@selector(openAlert:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:button];
}
- (void)openAlert:(UIButton *)sender {
    check([self presentedViewController] == nil);
    UIAlertController *alert =
        [UIAlertController alertControllerWithTitle:@"Delete Item?"
                                            message:@"This cannot be undone."
                                     preferredStyle:UIAlertControllerStyleAlert];
    check(alert != nil);
    check([[alert title] isEqualToString:@"Delete Item?"]);
    check([[alert message] isEqualToString:@"This cannot be undone."]);
    check([alert preferredStyle] == UIAlertControllerStyleAlert);
    UIAlertAction *delete =
        [UIAlertAction actionWithTitle:@"Delete"
                                 style:UIAlertActionStyleDestructive
                               handler:^(UIAlertAction *action) {
                                   check([[action title]
                                       isEqualToString:@"Delete"]);
                                   check([action style] ==
                                         UIAlertActionStyleDestructive);
                                   check([g_home presentedViewController] ==
                                         nil);
                                   [g_choice_label setText:@"Choice: deleted"];
                               }];
    UIAlertAction *cancel =
        [UIAlertAction actionWithTitle:@"Cancel"
                                 style:UIAlertActionStyleCancel
                               handler:^(UIAlertAction *action) {
                                   check([[action title]
                                       isEqualToString:@"Cancel"]);
                                   check([g_home presentedViewController] ==
                                         nil);
                                   [g_choice_label
                                       setText:@"Choice: cancelled"];
                               }];
    [alert addAction:delete];
    [alert addAction:cancel];
    check([[alert actions] count] == 2);
    check([[alert actions] objectAtIndex:0] == delete);
    check([[alert actions] objectAtIndex:1] == cancel);
    [self presentViewController:alert animated:YES completion:nil];
    check([self presentedViewController] == alert);
    check([alert presentingViewController] == self);
}
@end

@interface GateAlertAppDelegate : NSObject {
    UIWindow *_window;
    GateAlertHomeViewController *_home;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAlertAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _home = [[GateAlertHomeViewController alloc] init];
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
                          NSStringFromClass([GateAlertAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
