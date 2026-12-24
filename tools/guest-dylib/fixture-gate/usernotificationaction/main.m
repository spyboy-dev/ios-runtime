// App-gate fixture:
// NSUserNotificationAction
// edges. Identifier and title
// read-only real values after
// the designated init, plain
// init nil. Invalid values
// raise in the foundation unit
// test; the guest reaches
// valid values only. Labels
// plus swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);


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


@interface GateUserNotificationActionViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSUserNotificationAction *_action;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateUserNotificationActionViewController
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
    [title setText:@"UserNotificationAction"];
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

    // Plain init: both nil.
    _action = [[NSUserNotificationAction alloc] init];
    check(_action != nil);
    check([_action identifier] == nil);
    check([_action title] == nil);

    [_stateLabel setText:
        gateLabel(@"UserNotificationAction Ready")];
}

- (void)runTapped:(UIButton *)sender {

    // Designated init holds both.
    [_action initWithIdentifier:@"open-action"
                          title:@"Open"];
    check([[_action identifier]
        isEqualToString:@"open-action"]);
    check([[_action title] isEqualToString:@"Open"]);
    check([[_action description]
        containsString:@"title: Open"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {

    // Copy holds the same fields,
    // identity equality, re-init
    // clears.
    NSUserNotificationAction *copy = [_action copy];
    check(copy != nil && copy != _action);
    check([[copy identifier]
        isEqualToString:@"open-action"]);
    check([[copy title] isEqualToString:@"Open"]);
    check([_action isEqual:_action]);
    check(![_action isEqual:copy]);
    [_action init];
    check([_action identifier] == nil);
    check([_action title] == nil);
    check([[_action description] length] > 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateUserNotificationActionAppDelegate : NSObject {
    UIWindow *_window;
    GateUserNotificationActionViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateUserNotificationActionAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateUserNotificationActionViewController alloc] init];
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
                [GateUserNotificationActionAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
