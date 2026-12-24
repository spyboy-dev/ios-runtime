// App-gate fixture:
// NSAppleEventManager edges.
// Handlers, current/reply events
// and suspended events held as
// real values in-process;
// dispatchRaw answers NO and no
// Apple Event is received or sent.
// Invalid values raise in the
// foundation unit test; the guest
// reaches valid values only.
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

@interface GateAppleEventManagerViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSAppleEventManager *_manager;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateAppleEventManagerViewController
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
    [title setText:@"AppleEventManager"];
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

    // Shared singleton, no current
    // or reply event held.
    _manager = [NSAppleEventManager shared];
    check(_manager != nil);
    check([_manager isKindOfClass:
        [NSAppleEventManager class]]);
    check([NSAppleEventManager shared] == _manager);
    check([NSAppleEventManager
        sharedAppleEventManager] == _manager);
    check([_manager currentAppleEvent] == nil);
    check([_manager currentReplyAppleEvent] == nil);

    [_stateLabel setText:
        gateLabel(@"AppleEventManager Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Handler register, replace and
    // remove; dispatchRaw answers NO
    // with current staying nil;
    // suspend and resume by ID.
    [_manager setEventHandler:self
        andSelector:@selector(handleEvent:withReply:)
        forEventClass:'core' andEventID:'getd'];
    [_manager setEventHandler:self
        andSelector:@selector(handleOther:withReply:)
        forEventClass:'core' andEventID:'getd'];
    [_manager removeEventHandlerForEventClass:'core'
        andEventID:'getd'];
    [_manager setEventHandler:self
        andSelector:@selector(handleEvent:withReply:)
        forEventClass:'aevt' andEventID:'oapp'];
    check(![_manager
        dispatchRawAppleEvent:(const void *)0x1234
        withRawReply:(void *)0x5678
        handlerRefCon:7]);
    check([_manager currentAppleEvent] == nil);
    NSAppleEventManagerSuspensionID first =
        [_manager suspendCurrentAppleEvent];
    check(first > 0);
    check([_manager appleEventForSuspensionID:first]
        == nil);
    check([_manager
        replyAppleEventForSuspensionID:first] == nil);
    [_manager
        setCurrentAppleEventAndReplyEventWithSuspensionID:
            first];
    check([_manager currentAppleEvent] == nil);
    [_manager resumeWithSuspensionID:first];
    NSAppleEventManagerSuspensionID second =
        [_manager suspendCurrentAppleEvent];
    check(second > first);
    [_manager resumeWithSuspensionID:second];
    check([_manager isEqual:_manager]);
    check(![_manager isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Fresh manager, re-init clears
    // held values and suspension
    // counter; identity equality
    // and hash.
    NSAppleEventManager *other =
        [[NSAppleEventManager alloc] init];
    check(other != nil && other != _manager);
    [other setEventHandler:self
        andSelector:@selector(handleEvent:withReply:)
        forEventClass:'core' andEventID:'getd'];
    check([other suspendCurrentAppleEvent] == 1);
    [other init];
    check([other currentAppleEvent] == nil);
    check([other suspendCurrentAppleEvent] == 1);
    [other resumeWithSuspensionID:1];
    check(![other isEqual:_manager]);
    check([other hash] != [_manager hash]);
    check([[other description] length] > 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateAppleEventManagerAppDelegate : NSObject {
    UIWindow *_window;
    GateAppleEventManagerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAppleEventManagerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateAppleEventManagerViewController alloc] init];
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
                [GateAppleEventManagerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
