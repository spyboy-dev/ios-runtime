// App-gate fixture:
// NSAppleScript edges.
// Source text held as a real
// value in-process; no OSA
// component, so compile answers
// NO and execute answers nil and
// nothing is compiled or
// executed. Invalid values raise
// in the foundation unit test;
// the guest reaches valid values
// only. Labels plus swatch
// (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)fileURLWithPath:(NSString *)path;
@end

@interface NSAttributedString : NSObject
- (NSString *)string;
- (NSUInteger)length;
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

@interface GateAppleScriptViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSAppleScript *_script;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateAppleScriptViewController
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
    [title setText:@"AppleScript"];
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

    // Plain init holds no source,
    // not compiled, no error held.
    _script = [[NSAppleScript alloc] init];
    check(_script != nil);
    check([_script isKindOfClass:
        [NSAppleScript class]]);
    check([_script source] == nil);
    check([_script richTextSource] == nil);
    check(![_script isCompiled]);
    check([_script errorNumber] == 0);
    check([_script errorMessage] == nil);
    check([_script errorRange].length == 0);

    [_stateLabel setText:
        gateLabel(@"AppleScript Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Source and rich text held;
    // compile NO, execute nil.
    [_script initWithSource:@"return 42"];
    check([[_script source]
        isEqualToString:@"return 42"]);
    check([[[_script richTextSource] string]
        isEqualToString:@"return 42"]);
    check(![_script compileAndReturnError:
        (NSDictionary **)0]);
    check(![_script isCompiled]);
    check([_script executeAndReturnError:
        (NSDictionary **)0] == nil);
    NSAppleEventDescriptor *event =
        [NSAppleEventDescriptor
            appleEventWithEventClass:'core'
            eventID:'getd'
            targetDescriptor:
                [NSAppleEventDescriptor currentProcess]
            returnID:-1
            transactionID:0];
    check([_script executeAppleEvent:event
        error:(NSDictionary **)0] == nil);
    check([_script isEqual:_script]);
    check(![_script isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Missing-file contents init
    // answers nil, source staying;
    // re-init clears; identity
    // equality and hash.
    NSURL *missing = [NSURL fileURLWithPath:
        @"/nonexistent/gate.applescript"];
    check([_script initWithContentsOfURL:missing
        error:(NSDictionary **)0] == nil);
    check([[_script source]
        isEqualToString:@"return 42"]);
    NSAppleScript *other =
        [[NSAppleScript alloc] init];
    check(other != nil && other != _script);
    [_script init];
    check([_script source] == nil);
    check(![_script isEqual:other]);
    check([_script hash] != [other hash]);
    check([[_script description] length] > 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateAppleScriptAppDelegate : NSObject {
    UIWindow *_window;
    GateAppleScriptViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAppleScriptAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateAppleScriptViewController alloc] init];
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
                [GateAppleScriptAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
