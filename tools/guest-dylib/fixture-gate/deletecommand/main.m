// App-gate fixture:
// NSDeleteCommand edges. Held
// command description and
// receivers specifier as real
// values in-process;
// setReceiversSpecifier: splits a
// host specifier (container becomes
// receivers, passed becomes key);
// execution answers nil, nothing
// deleted; no object
// graph evaluated, no Apple
// Event built or sent. Invalid
// values raise in the foundation
// unit test; the guest reaches
// valid values only.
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

@interface GateDeleteCommandViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSDeleteCommand *_spec;
    NSScriptObjectSpecifier *_parent;
    NSScriptObjectSpecifier *_child;
    id _cmdDesc;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateDeleteCommandViewController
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
    [title setText:@"DeleteCommand"];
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

    // Plain init holds none,
    // execution answers nil.
    _parent = [[NSScriptObjectSpecifier alloc] init];
    _child = [[NSScriptObjectSpecifier alloc]
        initWithContainerSpecifier:_parent
        key:@"documents"];
    _cmdDesc = [[NSScriptCommandDescription alloc] init];
    _spec = [[NSDeleteCommand alloc] init];
    check(_spec != nil);
    check([_spec isKindOfClass:
        [NSDeleteCommand class]]);
    check([_spec commandDescription] == nil);
    check([_spec receiversSpecifier] == nil);
    check([_spec keySpecifier] == nil);
    check(![_spec isWellFormed]);
    check([_spec executeCommand] == nil);
    check([[_spec description] containsString:
        @"delete: none"]);

    [_stateLabel setText:
        gateLabel(@"DeleteCommand Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // setReceiversSpecifier: splits
    // child: parent becomes
    // receivers, child becomes key;
    // description held makes it
    // well formed; execution nil.
    [_spec initWithCommandDescription:_cmdDesc];
    check([_spec commandDescription] == _cmdDesc);
    check([_spec isWellFormed]);
    [_spec setReceiversSpecifier:_child];
    check([_spec receiversSpecifier] == _parent);
    check([_spec keySpecifier] == _child);
    check([[_spec evaluatedReceivers] count] == 1);
    check([_spec executeCommand] == nil);
    check([_spec performDefaultImplementation]
        == nil);
    check([[_spec description] containsString:
        @"delete: held"]);
    check([_spec isEqual:_spec]);
    check(![_spec isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Error number held, suspend
    // and resume, re-init clears
    // receivers and key; identity
    // equality and hash.
    [_spec setScriptErrorNumber:7];
    check([_spec scriptErrorNumber] == 7);
    check([_spec suspendExecution]);
    [_spec resumeExecutionWithResult:nil];
    NSDeleteCommand *other =
        [[NSDeleteCommand alloc] init];
    check(other != nil && other != _spec);
    [_spec init];
    check([_spec receiversSpecifier] == nil);
    check([_spec keySpecifier] == nil);
    check([_spec executeCommand] == nil);
    check(![_spec isEqual:other]);
    check([_spec hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateDeleteCommandAppDelegate : NSObject {
    UIWindow *_window;
    GateDeleteCommandViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDeleteCommandAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDeleteCommandViewController alloc] init];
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
                [GateDeleteCommandAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
