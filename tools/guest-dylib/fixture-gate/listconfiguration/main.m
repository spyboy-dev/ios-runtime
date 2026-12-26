// App-gate fixture:
// ListConfiguration edges.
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



@interface GateListConfigurationViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UICollectionLayoutListConfiguration *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateListConfigurationViewController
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
    [title setText:@"ListConfiguration"];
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

    // Plain init: plain
    // appearance, separators
    // shown, no handles, no
    // modes, zero padding.
    _subject = [[UICollectionLayoutListConfiguration alloc] init];
    check(_subject != nil);
    check([_subject appearance] == 0);
    check([_subject showsSeparators] == YES);
    check([_subject backgroundColor] == nil);
    check([_subject separatorConfiguration] == nil);
    check([_subject headerMode] == 0);
    check([_subject footerMode] == 0);
    check(doubleEq([_subject headerTopPadding], 0));
    check([_subject leadingSwipeActionsConfigurationProvider] == nil);
    check([_subject trailingSwipeActionsConfigurationProvider] == nil);
    check([_subject itemSeparatorHandler] == nil);


    [_stateLabel setText:
        gateLabel(@"ListConfiguration Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Appearance init and
    // setters hold values as
    // given; handles may go
    // nil again.
    UIColor *red = [UIColor redColor];
    UIColor *blue = [UIColor blueColor];
    _subject = [[UICollectionLayoutListConfiguration alloc]
        initWithAppearance:2];
    check(_subject != nil);
    check([_subject appearance] == 2);
    check([_subject showsSeparators] == YES);
    [_subject setShowsSeparators:NO];
    [_subject setBackgroundColor:red];
    [_subject setSeparatorConfiguration:blue];
    [_subject setHeaderMode:1];
    [_subject setFooterMode:2];
    [_subject setHeaderTopPadding:12.5];
    [_subject setLeadingSwipeActionsConfigurationProvider:red];
    [_subject setTrailingSwipeActionsConfigurationProvider:blue];
    [_subject setItemSeparatorHandler:red];
    check([_subject showsSeparators] == NO);
    check([_subject backgroundColor] == red);
    check([_subject separatorConfiguration] == blue);
    check([_subject headerMode] == 1);
    check([_subject footerMode] == 2);
    check(doubleEq([_subject headerTopPadding], 12.5));
    check([_subject leadingSwipeActionsConfigurationProvider] == red);
    check([_subject trailingSwipeActionsConfigurationProvider] == blue);
    check([_subject itemSeparatorHandler] == red);
    [_subject setBackgroundColor:nil];
    check([_subject backgroundColor] == nil);
    [_subject setBackgroundColor:red];


    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Unknown appearance and
    // modes and invalid
    // padding refused; old
    // values stay; description
    // names class.
    double nanValue = 0.0 / 0.0;
    double infValue = 1.0 / 0.0;
    check([[UICollectionLayoutListConfiguration alloc]
        initWithAppearance:5] == nil);
    check([[UICollectionLayoutListConfiguration alloc]
        initWithAppearance:-1] == nil);
    [_subject setHeaderMode:3];
    [_subject setFooterMode:-1];
    [_subject setHeaderTopPadding:-1];
    [_subject setHeaderTopPadding:nanValue];
    [_subject setHeaderTopPadding:infValue];
    check([_subject appearance] == 2);
    check([_subject headerMode] == 1);
    check([_subject footerMode] == 2);
    check(doubleEq([_subject headerTopPadding], 12.5));
    check([[_subject description]
        containsString:@"UICollectionLayoutListConfiguration"]);


    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateListConfigurationAppDelegate : NSObject {
    UIWindow *_window;
    GateListConfigurationViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateListConfigurationAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateListConfigurationViewController alloc] init];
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
                [GateListConfigurationAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
