// App-gate fixture:
// NSRangeSpecifier edges. Container
// class description, container
// specifier, key and start and end
// specifiers held as real values; no
// object graph evaluated, no Apple
// Event built or sent. Invalid values
// raise in the foundation unit test;
// the guest reaches valid values only.
// Labels plus swatch (red/green/blue).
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

@interface GateRangeSpecifierViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSRangeSpecifier *_spec;
    NSScriptObjectSpecifier *_start;
    NSScriptObjectSpecifier *_end;
    NSScriptObjectSpecifier *_parent;
    id _classDesc;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateRangeSpecifierViewController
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
    [title setText:@"RangeSpecifier"];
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

    // Plain init holds no start or end.
    _start = [[NSIndexSpecifier alloc] init];
    _end = [[NSIndexSpecifier alloc] init];
    _parent = [[NSScriptObjectSpecifier alloc] init];
    _classDesc = [[NSScriptClassDescription alloc] init];
    _spec = [[NSRangeSpecifier alloc] init];
    check(_spec != nil);
    check([_spec isKindOfClass:
        [NSRangeSpecifier class]]);
    check([_spec key] == nil);
    check([_spec startSpecifier] == nil);
    check([_spec endSpecifier] == nil);
    check([[_spec description] containsString:
        @"start: none"]);

    [_stateLabel setText:
        gateLabel(@"RangeSpecifier Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Range init holds validated
    // values and start/end,
    // and links the parent child;
    // evaluation nil with error text.
    [_spec initWithContainerClassDescription:_classDesc
        containerSpecifier:_parent
        key:@"paragraphs" start:_start end:_end];
    check([[_spec key] isEqualToString:@"paragraphs"]);
    check([_spec startSpecifier] == _start);
    check([_spec endSpecifier] == _end);
    check([_spec container] == _parent);
    check([_spec containerClassDescription] == _classDesc);
    check([_parent child] == _spec);
    check([[_spec description] containsString:
        @"start: held"]);
    check([_spec objectsByEvaluatingSpecifier] == nil);
    check([[_spec evaluationError] containsString:
        @"unavailable in-process"]);
    check([_spec evaluationErrorNumber] == 0);
    check([_spec isEqual:_spec]);
    check(![_spec isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Swapped range held, usable as a
    // specifier-test
    // specifier; re-init clears;
    // identity equality and hash.
    [_spec initWithContainerClassDescription:_classDesc
        containerSpecifier:_parent
        key:@"paragraphs"
        startSpecifier:_end endSpecifier:_start];
    check([_spec startSpecifier] == _end);
    check([_spec endSpecifier] == _start);
    NSSpecifierTest *test =
        [[NSSpecifierTest alloc]
            initWithObjectSpecifier:_spec
            comparisonOperator:0
            testObject:@"paragraphs"];
    check(![test isTrue]);
    NSRangeSpecifier *other =
        [[NSRangeSpecifier alloc] init];
    check(other != nil && other != _spec);
    [_spec init];
    check([_spec key] == nil);
    check([_spec startSpecifier] == nil);
    check([_spec endSpecifier] == nil);
    check([_parent child] == nil);
    check(![_spec isEqual:other]);
    check([_spec hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateRangeSpecifierAppDelegate : NSObject {
    UIWindow *_window;
    GateRangeSpecifierViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateRangeSpecifierAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateRangeSpecifierViewController alloc] init];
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
                [GateRangeSpecifierAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
