// App-gate fixture:
// NSScriptExecutionContext edges. Top
// level object, object being tested and
// range container object held as real
// values in-process on the shared
// context. No script is executed.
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

@interface GateScriptExecutionContextViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSScriptExecutionContext *_ctx;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateScriptExecutionContextViewController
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
    [title setText:@"ScriptExecutionContext"];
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

    // Shared context one singleton; plain
    // init holds nothing.
    check([NSScriptExecutionContext
        sharedScriptExecutionContext] ==
        [NSScriptExecutionContext
        sharedScriptExecutionContext]);
    _ctx = [[NSScriptExecutionContext alloc] init];
    check(_ctx != nil);
    check([_ctx isKindOfClass:
        [NSScriptExecutionContext class]]);
    check([_ctx topLevelObject] == nil);
    check([_ctx objectBeingTested] == nil);
    check([_ctx rangeContainerObject] == nil);
    check([[_ctx description] containsString:
        @"topLevelObject: none"]);

    [_stateLabel setText:
        gateLabel(@"ScriptExecutionContext Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Setters hold validated values.
    [_ctx setTopLevelObject:@"top"];
    [_ctx setObjectBeingTested:@"tested"];
    [_ctx setRangeContainerObject:@"range"];
    check([[_ctx topLevelObject]
        isEqualToString:@"top"]);
    check([[_ctx objectBeingTested]
        isEqualToString:@"tested"]);
    check([[_ctx rangeContainerObject]
        isEqualToString:@"range"]);
    check([[_ctx description] containsString:
        @"topLevelObject: held"]);
    check([_ctx isEqual:_ctx]);
    check(![_ctx isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil clears; re-init clears all;
    // identity equality and hash.
    NSScriptExecutionContext *other =
        [[NSScriptExecutionContext alloc] init];
    check(other != nil && other != _ctx);
    [_ctx setObjectBeingTested:nil];
    check([_ctx objectBeingTested] == nil);
    [_ctx init];
    check([_ctx topLevelObject] == nil);
    check([_ctx rangeContainerObject] == nil);
    check(![_ctx isEqual:other]);
    check([_ctx hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateScriptExecutionContextAppDelegate : NSObject {
    UIWindow *_window;
    GateScriptExecutionContextViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateScriptExecutionContextAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateScriptExecutionContextViewController alloc] init];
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
                [GateScriptExecutionContextAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
