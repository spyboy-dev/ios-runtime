// App-gate fixture: NSScriptClassDescription
// edges. Suite name, class name and the
// suite dictionary held as real values
// in-process; key, Apple-event-code and
// command queries read the held dictionary.
// No scripting suite is loaded from disk
// and no Apple Event is sent. Invalid
// values raise in the foundation unit
// test; the guest reaches valid values
// only. Labels plus swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);
SEL sel_registerName(const char *name);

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

@interface GateScriptClassDescriptionViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSScriptClassDescription *_desc;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateScriptClassDescriptionViewController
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
    [title setText:@"ScriptClassDescription"];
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

    // Plain init: no names, no dictionary,
    // event code 0, empty key arrays.
    _desc = [[NSScriptClassDescription alloc] init];
    check(_desc != nil);
    check([_desc isKindOfClass:
        [NSScriptClassDescription class]]);
    check([_desc suiteName] == nil);
    check([_desc className] == nil);
    check([_desc appleEventCode] == 0);
    check([[_desc attributeKeys] count] == 0);
    check([[_desc toManyRelationshipKeys] count] == 0);
    check(![_desc hasPropertyForKey:@"name"]);
    check(![_desc supportsCommand:@"countKids"]);
    check([[_desc description] containsString:
        @"NSScriptClassDescription"]);
    check([[_desc description] containsString:
        @"suite: none"]);
    check([[_desc description] containsString:
        @"dictionary: none"]);

    [_stateLabel setText:
        gateLabel(@"ScriptClassDescription Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // initWithSuiteName:className:dictionary:
    // holds validated real values; queries
    // read the held dictionary.
    NSDictionary *nameEntry = [NSDictionary
        dictionaryWithObjectsAndKeys:
            @"pnam", @"AppleEventCode",
            @"NSString", @"Type",
            @"r", @"Access", nil];
    NSDictionary *attrs = [NSDictionary
        dictionaryWithObjectsAndKeys:
            nameEntry, @"name", nil];
    NSDictionary *cmdEntry = [NSDictionary
        dictionaryWithObjectsAndKeys:
            @"handleKids:", @"Selector", nil];
    NSDictionary *commands = [NSDictionary
        dictionaryWithObjectsAndKeys:
            cmdEntry, @"countKids", nil];
    NSDictionary *suiteDict = [NSDictionary
        dictionaryWithObjectsAndKeys:
            @"cDoc", @"AppleEventCode",
            attrs, @"Attributes",
            commands, @"Commands", nil];
    [_desc initWithSuiteName:@"MySuite"
        className:@"document" dictionary:suiteDict];
    check([[_desc suiteName] isEqualToString:@"MySuite"]);
    check([[_desc className] isEqualToString:@"document"]);
    check([_desc appleEventCode] == 0x63446f63);
    check([_desc matchesAppleEventCode:0x63446f63]);
    check(![_desc matchesAppleEventCode:1]);
    check([[_desc attributeKeys] count] == 1);
    check([_desc hasPropertyForKey:@"name"]);
    check([_desc isReadOnlyKey:@"name"]);
    check(![_desc hasWritablePropertyForKey:@"name"]);
    check([_desc appleEventCodeForKey:@"name"]
        == 0x706e616d);
    check([[_desc typeForKey:@"name"]
        isEqualToString:@"NSString"]);
    check([[_desc keyWithAppleEventCode:0x706e616d]
        isEqualToString:@"name"]);
    check([_desc supportsCommand:@"countKids"]);
    check([_desc selectorForCommand:@"countKids"]
        == sel_registerName("handleKids:"));
    check([_desc isEqual:_desc]);
    check(![_desc isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Re-init clears names and dictionary;
    // identity equality and hash.
    NSScriptClassDescription *other =
        [[NSScriptClassDescription alloc] init];
    check(other != nil && other != _desc);
    [_desc init];
    check([_desc suiteName] == nil);
    check([_desc className] == nil);
    check([_desc appleEventCode] == 0);
    check([[_desc attributeKeys] count] == 0);
    check(![_desc hasPropertyForKey:@"name"]);
    check([[_desc description] containsString:
        @"dictionary: none"]);
    check(![_desc isEqual:other]);
    check([_desc hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateScriptClassDescriptionAppDelegate : NSObject {
    UIWindow *_window;
    GateScriptClassDescriptionViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateScriptClassDescriptionAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateScriptClassDescriptionViewController alloc] init];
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
                [GateScriptClassDescriptionAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
