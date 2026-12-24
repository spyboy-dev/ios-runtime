// App-gate fixture: NSScriptCommand edges.
// Command description, arguments, direct
// parameter, receivers specifier and
// script error state held as real values
// in-process. The base command has no
// verb implementation in-process, so
// execute answers nil and no Apple Event
// is sent or received. Invalid values
// raise in the foundation unit test; the
// guest reaches valid values only. Labels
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

@interface GateScriptCommandViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSScriptCommand *_command;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateScriptCommandViewController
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
    [title setText:@"ScriptCommand"];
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

    // Plain init: nothing held, not well
    // formed, empty evaluations, current nil.
    check([NSScriptCommand currentCommand] == nil);
    _command = [[NSScriptCommand alloc] init];
    check(_command != nil);
    check([_command isKindOfClass:[NSScriptCommand class]]);
    check([_command commandDescription] == nil);
    check([_command arguments] == nil);
    check([_command directParameter] == nil);
    check(![_command isWellFormed]);
    check([_command scriptErrorNumber] == 0);
    check([[_command evaluatedArguments] count] == 0);
    check([[_command evaluatedReceivers] count] == 0);
    check([[_command description] containsString:
        @"commandDescription: none"]);

    [_stateLabel setText:
        gateLabel(@"ScriptCommand Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Description, arguments, direct
    // parameter, receivers and script error
    // held; execute answers nil; suspend
    // and resume hold state.
    NSObject *descObj = [[NSObject alloc] init];
    [_command initWithCommandDescription:descObj];
    check([_command isWellFormed]);
    check([_command commandDescription] == descObj);
    NSDictionary *arguments = [NSDictionary
        dictionaryWithObjectsAndKeys:
            [NSNumber numberWithInt:5], @"count", nil];
    [_command setArguments:arguments];
    check([_command arguments] == arguments);
    check([_command evaluatedArguments] == arguments);
    [_command setDirectParameter:@"target"];
    check([[_command directParameter]
        isEqualToString:@"target"]);
    NSObject *specifier = [[NSObject alloc] init];
    [_command setReceiversSpecifier:specifier];
    check([[_command evaluatedReceivers] count] == 1);
    check([_command executeCommand] == nil);
    check([_command performDefaultImplementation] == nil);
    check([_command suspendExecution]);
    [_command resumeExecutionWithResult:@"done"];
    check([[_command description] containsString:
        @"suspended: false"]);
    [_command setScriptErrorNumber:-1728];
    [_command setScriptErrorString:@"no such object"];
    check([_command scriptErrorNumber] == -1728);
    check([[_command scriptErrorString]
        isEqualToString:@"no such object"]);
    check([_command isEqual:_command]);
    check(![_command isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil clears a setter; re-init clears
    // everything; identity equality and hash.
    NSScriptCommand *other =
        [[NSScriptCommand alloc] init];
    check(other != nil && other != _command);
    [_command setDirectParameter:nil];
    check([_command directParameter] == nil);
    [_command init];
    check(![_command isWellFormed]);
    check([_command arguments] == nil);
    check([_command scriptErrorNumber] == 0);
    check([[_command evaluatedReceivers] count] == 0);
    check(![_command isEqual:other]);
    check([_command hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateScriptCommandAppDelegate : NSObject {
    UIWindow *_window;
    GateScriptCommandViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateScriptCommandAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateScriptCommandViewController alloc] init];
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
                [GateScriptCommandAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
