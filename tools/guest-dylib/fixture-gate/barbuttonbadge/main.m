// App-gate fixture:
// UIBarButtonItemBadge edges.
// Values held real; nothing
// shown, run or faked.
// Labels plus swatch
// (red/green/blue).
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

static BOOL doubleEq(double a, double b) {
    double d = a - b;
    if (d < 0) d = -d;
    return d < 0.001;
}



@interface GateBarButtonBadgeViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIBarButtonItemBadge *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateBarButtonBadgeViewController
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
    [title setText:@"BarButtonBadge"];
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

    // Plain init: no string,
    // no colors, no font.
    _subject = [[UIBarButtonItemBadge alloc] init];
    check(_subject != nil);
    check([_subject stringValue] == nil);
    check([_subject backgroundColor] == nil);
    check([_subject foregroundColor] == nil);
    check([_subject font] == nil);


    [_stateLabel setText:
        gateLabel(@"BarButtonBadge Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Count badge formats the
    // count; colors and font
    // held exactly; string and
    // indicator badges held.
    UIBarButtonItemBadge *counted =
        [UIBarButtonItemBadge badgeWithCount:12];
    check(counted != nil);
    check([[counted stringValue]
        isEqualToString:@"12"]);
    [counted setBackgroundColor:[UIColor redColor]];
    [counted setForegroundColor:[UIColor whiteColor]];
    [counted setFont:[UIFont systemFontOfSize:11]];
    check([counted backgroundColor] != nil);
    check([counted foregroundColor] != nil);
    check([counted font] != nil);
    UIBarButtonItemBadge *worded =
        [UIBarButtonItemBadge badgeWithString:@"New"];
    check([[worded stringValue]
        isEqualToString:@"New"]);
    UIBarButtonItemBadge *indicator =
        [UIBarButtonItemBadge indicatorBadge];
    check(indicator != nil);
    check([indicator stringValue] == nil);
    _subject = counted;

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Negative count and nil
    // string refused; old values
    // stay; description names
    // the class.
    check([UIBarButtonItemBadge badgeWithCount:-1]
        == nil);
    check([UIBarButtonItemBadge badgeWithString:nil]
        == nil);
    check([[_subject stringValue]
        isEqualToString:@"12"]);
    check([[_subject description]
        containsString:@"UIBarButtonItemBadge"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateBarButtonBadgeAppDelegate : NSObject {
    UIWindow *_window;
    GateBarButtonBadgeViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateBarButtonBadgeAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateBarButtonBadgeViewController alloc] init];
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
                [GateBarButtonBadgeAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
