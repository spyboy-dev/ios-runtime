// App-gate fixture: NSProcessInfo edges.
// +processInfo is the singleton; processName is held
// after setProcessName:, arguments/environment are
// copies, the guest OS version is 18.0.0, activity
// tokens live until ended, and the automatic
// termination support flag round-trips. Invalid input
// raises on the host and is proven in the foundation
// unit test instead of here. Labels plus swatch
// pixels (red ready, green run, blue edges).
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

@interface GateProcessInfoViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSProcessInfo *_info;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateProcessInfoViewController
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
    [title setText:@"NSProcessInfo"];
    [title setFont:[UIFont boldSystemFontOfSize:24]];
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

    _info = [NSProcessInfo processInfo];
    check(_info != nil);
    check([_info isKindOfClass:[NSProcessInfo class]]);
    check([_info isKindOfClass:[NSObject class]]);
    check([NSProcessInfo processInfo] == _info);
    check([[_info processName] length] > 0);
    check([_info arguments] != nil);
    check([_info environment] != nil);
    check([_info processIdentifier] > 0);
    check([[_info hostName] length] > 0);
    check([[_info userName] length] > 0);

    [_stateLabel setText:gateLabel(@"ProcessInfo Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Held process name after setProcessName:.
    [_info setProcessName:@"GateProcessInfo"];
    check([[_info processName]
        isEqualToString:@"GateProcessInfo"]);
    // Fresh argument/environment copies each call.
    check([_info arguments] != [_info arguments]);
    check([_info environment] != [_info environment]);
    // Guest OS version held at 18.0.0.
    NSOperatingSystemVersion version =
        [_info operatingSystemVersion];
    check(version.majorVersion == 18);
    check(version.minorVersion == 0);
    check(version.patchVersion == 0);
    NSOperatingSystemVersion older = {17, 9, 9};
    NSOperatingSystemVersion newer = {18, 0, 1};
    check([_info isOperatingSystemAtLeastVersion:older]);
    check(![_info isOperatingSystemAtLeastVersion:newer]);
    check([[_info operatingSystemVersionString]
        containsString:@"18.0"]);
    check([_info operatingSystem] == 5);
    check([[_info operatingSystemName]
        isEqualToString:@"NSMACHOperatingSystem"]);
    check(![_info isMacCatalystApp]);
    check(![_info isiOSAppOnMac]);
    // Host readings and standing nominal state.
    check([_info systemUptime] > 0);
    check([_info physicalMemory] > 0);
    check([_info processorCount] >= 1);
    check([_info activeProcessorCount] >= 1);
    check([_info activeProcessorCount] <=
        [_info processorCount]);
    check([_info thermalState] == 0);
    check(![_info isLowPowerModeEnabled]);
    check(![[_info globallyUniqueString]
        isEqualToString:[_info globallyUniqueString]]);
    // Activity token lives until ended.
    id token = [_info beginActivityWithOptions:0x00FFFFFF
        reason:@"gate activity"];
    check(token != nil);
    [_info endActivity:token];

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Plain init: distinct instance, same process state.
    NSProcessInfo *plain = [[NSProcessInfo alloc] init];
    check(plain != nil);
    check(plain != _info);
    check([plain isEqual:plain]);
    check(![plain isEqual:_info]);
    check([plain hash] == [plain hash]);
    check([[plain description]
        containsString:@"NSProcessInfo"]);
    check([[plain processName]
        isEqualToString:@"GateProcessInfo"]);
    // Termination holds and the support flag.
    [_info disableSuddenTermination];
    [_info enableSuddenTermination];
    [_info disableAutomaticTermination:@"gate"];
    [_info enableAutomaticTermination:@"gate"];
    check(![_info automaticTerminationSupportEnabled]);
    [_info setAutomaticTerminationSupportEnabled:YES];
    check([plain automaticTerminationSupportEnabled]);
    [_info setAutomaticTerminationSupportEnabled:NO];
    check(![_info automaticTerminationSupportEnabled]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateProcessInfoAppDelegate : NSObject {
    UIWindow *_window;
    GateProcessInfoViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateProcessInfoAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateProcessInfoViewController alloc] init];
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
                [GateProcessInfoAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
