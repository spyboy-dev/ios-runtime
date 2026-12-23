// App-gate fixture:
// NSScriptSuiteRegistry edges.
// Loaded suites, registered
// descriptions and loaded bundles held
// as real values in-process; suite
// dictionaries parsed for real. No
// scriptSuite or aete resource is read
// and no Apple Event is sent. Invalid
// values raise in the foundation unit
// test; the guest reaches valid values
// only. Labels plus swatch
// (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSBundle : NSObject
+ (NSBundle *)mainBundle;
@end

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

@interface GateScriptSuiteRegistryViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSScriptSuiteRegistry *_reg;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateScriptSuiteRegistryViewController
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
    [title setText:@"ScriptSuiteRegistry"];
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

    // Plain init holds no suites.
    _reg = [[NSScriptSuiteRegistry alloc] init];
    check(_reg != nil);
    check([_reg isKindOfClass:
        [NSScriptSuiteRegistry class]]);
    check([[_reg suiteNames] count] == 0);
    check([_reg appleEventCodeForSuite:@"MySuite"] == 0);
    check([_reg suiteForAppleEventCode:0x4d795374] ==
        nil);
    check([_reg bundleForSuite:@"MySuite"] == nil);
    check([_reg aeteResource:@"MySuite"] == nil);
    check([_reg classDescriptionsInSuite:@"MySuite"] ==
        nil);
    check([_reg commandDescriptionsInSuite:@"MySuite"] ==
        nil);
    check([_reg
        classDescriptionWithAppleEventCode:0x63446f63] ==
        nil);
    check([[NSScriptSuiteRegistry shared] isKindOfClass:
        [NSScriptSuiteRegistry class]]);
    check([NSScriptSuiteRegistry shared] ==
        [NSScriptSuiteRegistry
            sharedScriptSuiteRegistry]);
    check([[_reg description] containsString:
        @"registered: 0"]);

    [_stateLabel setText:
        gateLabel(@"ScriptSuiteRegistry Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Suite dictionary parsed for real;
    // descriptions cached real objects.
    NSDictionary *docEntry = [NSDictionary
        dictionaryWithObjectsAndKeys:
            @"cDoc", @"AppleEventCode", nil];
    NSDictionary *classes = [NSDictionary
        dictionaryWithObjectsAndKeys:
            docEntry, @"document", nil];
    NSDictionary *openEntry = [NSDictionary
        dictionaryWithObjectsAndKeys:
            @"aevt", @"AppleEventClassCode",
            @"odoc", @"AppleEventCode", nil];
    NSDictionary *commands = [NSDictionary
        dictionaryWithObjectsAndKeys:
            openEntry, @"open", nil];
    NSDictionary *suiteDict = [NSDictionary
        dictionaryWithObjectsAndKeys:
            @"MySuite", @"Name",
            @"MySt", @"AppleEventCode",
            classes, @"Classes",
            commands, @"Commands", nil];
    NSBundle *bundle = [NSBundle mainBundle];
    check(bundle != nil);
    [_reg loadSuiteWith:suiteDict from:bundle];
    check([[_reg suiteNames] count] == 1);
    check([[[_reg suiteNames] objectAtIndex:0]
        isEqualToString:@"MySuite"]);
    check([_reg appleEventCodeForSuite:@"MySuite"] ==
        0x4d795374);
    check([[_reg suiteForAppleEventCode:0x4d795374]
        isEqualToString:@"MySuite"]);
    check([_reg bundleForSuite:@"MySuite"] == bundle);
    check([_reg aeteResource:@"MySuite"] == nil);
    NSArray *classDescs =
        [_reg classDescriptionsInSuite:@"MySuite"];
    check([classDescs count] == 1);
    NSScriptClassDescription *docDesc =
        [classDescs objectAtIndex:0];
    check([[docDesc className]
        isEqualToString:@"document"]);
    check([docDesc appleEventCode] == 0x63446f63);
    check([_reg
        classDescriptionWithAppleEventCode:0x63446f63] ==
        docDesc);
    NSArray *cmdDescs =
        [_reg commandDescriptionsInSuite:@"MySuite"];
    check([cmdDescs count] == 1);
    NSScriptCommandDescription *openDesc =
        [cmdDescs objectAtIndex:0];
    check([[openDesc commandName]
        isEqualToString:@"open"]);
    check([_reg
        commandDescriptionWithAppleEventClass:0x61657674
        andAppleEventCode:0x6f646f63] == openDesc);
    check([[_reg description] containsString:
        @"suites: MySuite"]);
    check([_reg isEqual:_reg]);
    check(![_reg isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // register: folds a class description
    // into its suite; setShared: replaces
    // the shared registry; re-init clears;
    // identity equality and hash.
    NSDictionary *widgetDict = [NSDictionary
        dictionaryWithObjectsAndKeys:
            @"cWid", @"AppleEventCode", nil];
    NSScriptClassDescription *widget =
        [[NSScriptClassDescription alloc]
            initWithSuiteName:@"OtherSuite"
            className:@"widget"
            dictionary:widgetDict];
    [_reg register:widget];
    check([[_reg suiteNames] count] == 2);
    check([_reg
        classDescriptionWithAppleEventCode:0x63576964] ==
        widget);
    [_reg loadSuitesFrom:[NSBundle mainBundle]];
    check([[_reg suiteNames] count] == 2);
    [NSScriptSuiteRegistry setShared:_reg];
    check([NSScriptSuiteRegistry shared] == _reg);
    NSScriptSuiteRegistry *other =
        [[NSScriptSuiteRegistry alloc] init];
    check(other != nil && other != _reg);
    [_reg init];
    check([[_reg suiteNames] count] == 0);
    check([_reg appleEventCodeForSuite:@"MySuite"] == 0);
    check(![_reg isEqual:other]);
    check([_reg hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateScriptSuiteRegistryAppDelegate : NSObject {
    UIWindow *_window;
    GateScriptSuiteRegistryViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateScriptSuiteRegistryAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateScriptSuiteRegistryViewController alloc] init];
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
                [GateScriptSuiteRegistryAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
