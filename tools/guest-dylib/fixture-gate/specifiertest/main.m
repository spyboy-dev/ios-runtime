// App-gate fixture:
// NSSpecifierTest edges. Held object
// specifier, comparison operator and
// test object as real values
// in-process; specifier evaluation
// yields no objects so isTrue is
// false. No script is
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

@interface GateSpecifierTestViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSSpecifierTest *_test;
    NSScriptObjectSpecifier *_spec;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateSpecifierTestViewController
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
    [title setText:@"SpecifierTest"];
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

    // Plain init holds no specifier, no
    // operator and no test object.
    _spec = [[NSScriptObjectSpecifier alloc] init];
    _test = [[NSSpecifierTest alloc] init];
    check(_test != nil);
    check([_test isKindOfClass:
        [NSSpecifierTest class]]);
    check([[_test description] containsString:
        @"specifier: none"]);
    check([[_test description] containsString:
        @"operator: none"]);

    [_stateLabel setText:
        gateLabel(@"SpecifierTest Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Held specifier/operator/test
    // object; evaluation yields no
    // objects so isTrue false, counted.
    [_test initWithObjectSpecifier:_spec
        comparisonOperator:0
        testObject:@"hello"];
    check([[_test description] containsString:
        @"specifier: held"]);
    check([[_test description] containsString:
        @"operator: equalTo"]);
    check([[_test description] containsString:
        @"testObject: held"]);
    check(![_test isTrue]);
    check([[_test description] containsString:
        @"evaluations: 1"]);
    check([_test isEqual:_test]);
    check(![_test isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // test: form with contains, usable
    // as a logical subtest (not of it is
    // true); re-init clears; identity
    // equality and hash.
    [_test initWithObjectSpecifier:_spec
        comparisonOperator:7
        test:@"hello"];
    check([[_test description] containsString:
        @"operator: contains"]);
    NSLogicalTest *notTest =
        [[NSLogicalTest alloc]
            initWithNotTestWithTest:_test];
    check([notTest isTrue]);
    NSSpecifierTest *other =
        [[NSSpecifierTest alloc] init];
    check(other != nil && other != _test);
    check(![other isTrue]);
    [_test init];
    check([[_test description] containsString:
        @"operator: none"]);
    check([[_test description] containsString:
        @"evaluations: 0"]);
    check(![_test isEqual:other]);
    check([_test hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateSpecifierTestAppDelegate : NSObject {
    UIWindow *_window;
    GateSpecifierTestViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateSpecifierTestAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateSpecifierTestViewController alloc] init];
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
                [GateSpecifierTestAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
