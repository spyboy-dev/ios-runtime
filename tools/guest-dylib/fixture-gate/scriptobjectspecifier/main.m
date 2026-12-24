// App-gate fixture:
// NSScriptObjectSpecifier edges.
// Container class description,
// container specifier, key, descriptor
// and child held as real values
// in-process. No script is executed
// and no Apple Event is sent.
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

@interface GateScriptObjectSpecifierViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSScriptObjectSpecifier *_spec;
    NSScriptObjectSpecifier *_parent;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateScriptObjectSpecifierViewController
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
    [title setText:@"ScriptObjectSpecifier"];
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

    // Plain init holds nothing.
    _spec = [[NSScriptObjectSpecifier alloc] init];
    check(_spec != nil);
    check([_spec isKindOfClass:
        [NSScriptObjectSpecifier class]]);
    check([_spec containerClassDescription] == nil);
    check([_spec container] == nil);
    check([_spec child] == nil);
    check([_spec key] == nil);
    check([_spec keyClassDescription] == nil);
    check([_spec descriptor] == nil);
    check([_spec evaluationError] == nil);
    check([_spec evaluationErrorNumber] == 0);
    check(![_spec containerIsObjectBeingTested]);
    check(![_spec containerIsRangeContainerObject]);
    check([[_spec description] containsString:
        @"key: none"]);

    [_stateLabel setText:
        gateLabel(@"ScriptObjectSpecifier Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Full init holds validated values
    // and links the parent child.
    _parent = [[NSScriptObjectSpecifier alloc] init];
    NSScriptClassDescription *classDesc =
        [[NSScriptClassDescription alloc] init];
    [_spec initWithContainerClassDescription:classDesc
        containerSpecifier:_parent key:@"documents"];
    check([_spec containerClassDescription] ==
        classDesc);
    check([_spec container] == _parent);
    check([[_spec key]
        isEqualToString:@"documents"]);
    check([_parent child] == _spec);
    check([_spec descriptor] == nil);
    check([[_spec description] containsString:
        @"key: documents"]);
    [[NSScriptExecutionContext
        sharedScriptExecutionContext]
        setObjectBeingTested:_parent];
    check([_spec containerIsObjectBeingTested]);
    check(![_spec containerIsRangeContainerObject]);
    // Evaluation is honestly nil with
    // an error text, number stays 0.
    check([_spec objectsByEvaluatingSpecifier] ==
        nil);
    check([[_spec evaluationError] containsString:
        @"unavailable in-process"]);
    check([_spec evaluationErrorNumber] == 0);
    check([_spec isEqual:_spec]);
    check(![_spec isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Descriptor init holds it opaque;
    // re-init clears and unlinks child;
    // identity equality and hash.
    NSScriptObjectSpecifier *other =
        [[NSScriptObjectSpecifier alloc]
            initWithDescriptor:@"desc"];
    check(other != nil && other != _spec);
    check([[other descriptor]
        isEqualToString:@"desc"]);
    check([other key] == nil);
    [_spec init];
    check([_spec key] == nil);
    check([_spec container] == nil);
    check([_parent child] == nil);
    check([_spec evaluationError] == nil);
    check(![_spec isEqual:other]);
    check([_spec hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateScriptObjectSpecifierAppDelegate : NSObject {
    UIWindow *_window;
    GateScriptObjectSpecifierViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateScriptObjectSpecifierAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateScriptObjectSpecifierViewController alloc] init];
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
                [GateScriptObjectSpecifierAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
