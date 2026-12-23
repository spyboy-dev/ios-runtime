// App-gate fixture:
// NSScriptCommandDescription edges.
// Suite name, command name and suite
// dictionary held as real values
// in-process; queries read the held
// dictionary and createCommandInstance
// makes a real command holding this
// description. No suite is loaded and
// no Apple Event is sent. Invalid
// values raise in the foundation unit
// test; the guest reaches valid values
// only. Labels plus swatch
// (red/green/blue).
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

@interface GateScriptCommandDescriptionViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSScriptCommandDescription *_desc;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateScriptCommandDescriptionViewController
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
    [title setText:@"ScriptCommandDescription"];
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

    // Plain init: nothing held, empty
    // queries.
    _desc = [[NSScriptCommandDescription alloc] init];
    check(_desc != nil);
    check([_desc isKindOfClass:
        [NSScriptCommandDescription class]]);
    check([_desc suiteName] == nil);
    check([_desc commandName] == nil);
    check([_desc commandClassName] == nil);
    check([_desc appleEventClassCode] == 0);
    check([_desc appleEventCode] == 0);
    check([[_desc argumentNames] count] == 0);
    check([_desc returnType] == nil);
    check([[_desc description] containsString:
        @"suite: none"]);

    [_stateLabel setText:
        gateLabel(@"ScriptCommandDescription Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Suite dictionary held and read real;
    // createCommandInstance holds this
    // description.
    NSDictionary *countArg = [NSDictionary
        dictionaryWithObjectsAndKeys:
            @"cnt ", @"AppleEventCode",
            @"integer", @"Type",
            @"YES", @"Optional", nil];
    NSDictionary *arguments = [NSDictionary
        dictionaryWithObjectsAndKeys:
            countArg, @"count", nil];
    NSDictionary *result = [NSDictionary
        dictionaryWithObjectsAndKeys:
            @"text", @"Type",
            @"ctxt", @"AppleEventCode", nil];
    NSDictionary *suiteDict = [NSDictionary
        dictionaryWithObjectsAndKeys:
            @"MyCountCommand", @"CommandClass",
            @"core", @"AppleEventClassCode",
            @"getd", @"AppleEventCode",
            arguments, @"Arguments",
            result, @"Result", nil];
    [_desc initWithSuiteName:@"Standard Suite"
        commandName:@"count" dictionary:suiteDict];
    check([[_desc suiteName]
        isEqualToString:@"Standard Suite"]);
    check([[_desc commandName]
        isEqualToString:@"count"]);
    check([[_desc commandClassName]
        isEqualToString:@"MyCountCommand"]);
    check([_desc appleEventClassCode] == 0x636f7265);
    check([_desc appleEventCode] == 0x67657464);
    check([[_desc argumentNames] count] == 1);
    check([_desc appleEventCodeForArgumentWithName:
        @"count"] == 0x636e7420);
    check([[_desc typeForArgumentWithName:@"count"]
        isEqualToString:@"integer"]);
    check([_desc isOptionalArgumentWithName:@"count"]);
    check([[_desc returnType]
        isEqualToString:@"text"]);
    check([_desc appleEventCodeForReturnType]
        == 0x63747874);
    NSScriptCommand *cmd =
        [_desc createCommandInstance];
    check(cmd != nil);
    check([cmd commandDescription] == _desc);
    check([cmd isWellFormed]);
    check([_desc isEqual:_desc]);
    check(![_desc isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Re-init clears everything; identity
    // equality and hash.
    NSScriptCommandDescription *other =
        [[NSScriptCommandDescription alloc] init];
    check(other != nil && other != _desc);
    [_desc init];
    check([_desc suiteName] == nil);
    check([_desc commandName] == nil);
    check([_desc appleEventCode] == 0);
    check([[_desc argumentNames] count] == 0);
    check([[_desc description] containsString:
        @"dictionary: none"]);
    check(![_desc isEqual:other]);
    check([_desc hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateScriptCommandDescriptionAppDelegate : NSObject {
    UIWindow *_window;
    GateScriptCommandDescriptionViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateScriptCommandDescriptionAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateScriptCommandDescriptionViewController alloc] init];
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
                [GateScriptCommandDescriptionAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
