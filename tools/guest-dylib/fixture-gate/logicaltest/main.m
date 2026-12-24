// App-gate fixture:
// NSLogicalTest edges. Operator and
// held subtests as real values
// in-process; isTrue evaluates held
// host subtests for real. No script is
// executed and no Apple Event is sent.
// Invalid values raise in the
// foundation unit test; the guest
// reaches valid values only. Labels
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

@interface GateLogicalTestViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSLogicalTest *_test;
    NSScriptWhoseTest *_base;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateLogicalTestViewController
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
    [title setText:@"LogicalTest"];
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

    // Plain init holds no operator and
    // no subtests.
    _base = [[NSScriptWhoseTest alloc] init];
    _test = [[NSLogicalTest alloc] init];
    check(_test != nil);
    check([_test isKindOfClass:
        [NSLogicalTest class]]);
    check([[_test description] containsString:
        @"operator: none"]);
    check([[_test description] containsString:
        @"tests: 0"]);

    [_stateLabel setText:
        gateLabel(@"LogicalTest Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Plain test is false; not of the
    // false base test is true, evaluated
    // for real and counted.
    check(![_test isTrue]);
    [_test initWithNotTestWithTest:_base];
    check([[_test description] containsString:
        @"operator: not"]);
    check([_test isTrue]);
    check([[_test description] containsString:
        @"evaluations: 1"]);
    check([[_test description] containsString:
        @"lastResult: true"]);
    check([[_base description] containsString:
        @"evaluations: 1"]);
    check([_test isEqual:_test]);
    check(![_test isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // And/or over held arrays, empty
    // and vacuously true, empty or
    // false; re-init clears; identity
    // equality and hash.
    NSLogicalTest *notBase =
        [[NSLogicalTest alloc]
            initWithNotTestWith:_base];
    NSArray *pair = [NSArray
        arrayWithObjects:notBase, _base, nil];
    NSLogicalTest *andTest =
        [[NSLogicalTest alloc]
            initWithAndTestWithTests:pair];
    check(![andTest isTrue]);
    NSLogicalTest *orTest =
        [[NSLogicalTest alloc]
            initWithOrTestWithTests:pair];
    check([orTest isTrue]);
    NSArray *empty = [NSArray array];
    NSLogicalTest *emptyAnd =
        [[NSLogicalTest alloc]
            initWithAndTestWithTests:empty];
    check([emptyAnd isTrue]);
    NSLogicalTest *emptyOr =
        [[NSLogicalTest alloc]
            initWithOrTestWithTests:empty];
    check(![emptyOr isTrue]);
    NSLogicalTest *singleAnd =
        [[NSLogicalTest alloc]
            initWithAndTestWith:notBase];
    check([singleAnd isTrue]);
    NSLogicalTest *singleOr =
        [[NSLogicalTest alloc]
            initWithOrTestWith:_base];
    check(![singleOr isTrue]);
    [_test init];
    check([[_test description] containsString:
        @"operator: none"]);
    check([[_test description] containsString:
        @"evaluations: 0"]);
    check(![_test isEqual:orTest]);
    check([_test hash] != [orTest hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateLogicalTestAppDelegate : NSObject {
    UIWindow *_window;
    GateLogicalTestViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateLogicalTestAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateLogicalTestViewController alloc] init];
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
                [GateLogicalTestAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
