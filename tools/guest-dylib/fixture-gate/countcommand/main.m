// App-gate fixture:
// NSCountCommand edges. Held
// command description and
// receivers specifier as real
// values in-process; execution
// counts the held receivers
// specifier entry; no object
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

@interface GateCountCommandViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSCountCommand *_spec;
    NSScriptObjectSpecifier *_parent;
    id _cmdDesc;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateCountCommandViewController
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
    [title setText:@"CountCommand"];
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

    // Plain init holds none, counts 0.
    _parent = [[NSScriptObjectSpecifier alloc] init];
    _cmdDesc = [[NSScriptCommandDescription alloc] init];
    _spec = [[NSCountCommand alloc] init];
    check(_spec != nil);
    check([_spec isKindOfClass:
        [NSCountCommand class]]);
    check([_spec commandDescription] == nil);
    check([_spec receiversSpecifier] == nil);
    check(![_spec isWellFormed]);
    check([[_spec executeCommand] intValue] == 0);
    check([[_spec description] containsString:
        @"count: 0"]);

    [_stateLabel setText:
        gateLabel(@"CountCommand Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Held receivers specifier
    // counts 1, description held
    // makes it well formed.
    [_spec initWithCommandDescription:_cmdDesc];
    check([_spec commandDescription] == _cmdDesc);
    check([_spec isWellFormed]);
    [_spec setReceiversSpecifier:_parent];
    check([_spec receiversSpecifier] == _parent);
    check([[_spec evaluatedReceivers] count] == 1);
    check([[_spec executeCommand] intValue] == 1);
    check([[_spec performDefaultImplementation]
        intValue] == 1);
    check([[_spec description] containsString:
        @"count: 1"]);
    check([_spec isEqual:_spec]);
    check(![_spec isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Error number held, suspend
    // and resume, re-init clears
    // and counts 0; identity
    // equality and hash.
    [_spec setScriptErrorNumber:7];
    check([_spec scriptErrorNumber] == 7);
    check([_spec suspendExecution]);
    [_spec resumeExecutionWithResult:nil];
    NSCountCommand *other =
        [[NSCountCommand alloc] init];
    check(other != nil && other != _spec);
    [_spec init];
    check([_spec receiversSpecifier] == nil);
    check([[_spec executeCommand] intValue] == 0);
    check(![_spec isEqual:other]);
    check([_spec hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateCountCommandAppDelegate : NSObject {
    UIWindow *_window;
    GateCountCommandViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCountCommandAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCountCommandViewController alloc] init];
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
                [GateCountCommandAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
