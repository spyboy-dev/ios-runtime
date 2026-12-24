// App-gate fixture:
// NSCreateCommand edges. Held
// command description and
// arguments as real values
// in-process;
// createClassDescription and
// resolvedKeyDictionary derive
// from the arguments
// CreateClassDescription and
// KeyDictionary entries;
// execution answers nil, nothing
// created; no object graph
// evaluated, no Apple Event built
// or sent. Invalid values raise
// in the foundation unit test;
// the guest reaches valid values
// only.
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

@interface GateCreateCommandViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSCreateCommand *_spec;
    id _classDesc;
    NSDictionary *_keyDict;
    id _cmdDesc;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateCreateCommandViewController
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
    [title setText:@"CreateCommand"];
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
    // resolved dictionary empty,
    // execution nil.
    _cmdDesc = [[NSScriptCommandDescription alloc] init];
    _classDesc =
        [[NSScriptClassDescription alloc] init];
    _keyDict = [NSDictionary
        dictionaryWithObject:@"gate"
        forKey:@"name"];
    _spec = [[NSCreateCommand alloc] init];
    check(_spec != nil);
    check([_spec isKindOfClass:
        [NSCreateCommand class]]);
    check([_spec commandDescription] == nil);
    check([_spec arguments] == nil);
    check([_spec createClassDescription] == nil);
    check([[_spec resolvedKeyDictionary] count]
        == 0);
    check(![_spec isWellFormed]);
    check([_spec executeCommand] == nil);
    check([[_spec description] containsString:
        @"create: none"]);

    [_stateLabel setText:
        gateLabel(@"CreateCommand Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // CreateClassDescription and
    // KeyDictionary arguments held
    // for real; description held
    // makes it well formed;
    // execution nil.
    [_spec initWithCommandDescription:_cmdDesc];
    check([_spec commandDescription] == _cmdDesc);
    check([_spec isWellFormed]);
    NSDictionary *args = [NSDictionary
        dictionaryWithObjectsAndKeys:
            _classDesc, @"CreateClassDescription",
            _keyDict, @"KeyDictionary", nil];
    [_spec setArguments:args];
    check([_spec arguments] == args);
    check([_spec createClassDescription]
        == _classDesc);
    check([_spec resolvedKeyDictionary]
        == _keyDict);
    check([[[_spec resolvedKeyDictionary]
        objectForKey:@"name"]
        isEqualToString:@"gate"]);
    check([[_spec description] containsString:
        @"create: held"]);
    check([_spec executeCommand] == nil);
    check([_spec performDefaultImplementation]
        == nil);
    check([_spec isEqual:_spec]);
    check(![_spec isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Error number held, suspend
    // and resume, re-init clears
    // arguments; identity equality
    // and hash.
    [_spec setScriptErrorNumber:7];
    check([_spec scriptErrorNumber] == 7);
    check([_spec suspendExecution]);
    [_spec resumeExecutionWithResult:nil];
    NSCreateCommand *other =
        [[NSCreateCommand alloc] init];
    check(other != nil && other != _spec);
    [_spec init];
    check([_spec arguments] == nil);
    check([_spec createClassDescription] == nil);
    check([[_spec resolvedKeyDictionary] count]
        == 0);
    check([_spec executeCommand] == nil);
    check(![_spec isEqual:other]);
    check([_spec hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateCreateCommandAppDelegate : NSObject {
    UIWindow *_window;
    GateCreateCommandViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCreateCommandAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCreateCommandViewController alloc] init];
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
                [GateCreateCommandAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
