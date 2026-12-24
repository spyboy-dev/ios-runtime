// App-gate fixture:
// NSExtensionContext edges.
// Input items, completed items,
// cancel error, open URL, widget
// mode and notification actions
// held as real values in-process;
// no extension host, so nothing
// is presented, dismissed, opened
// or broadcast and no completion
// handler is called. Invalid
// values raise in the foundation
// unit test; the guest reaches
// valid values only. Labels plus
// swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
@end

@interface NSError (GateExtensionContext)
+ (NSError *)errorWithDomain:(NSString *)domain
    code:(NSInteger)code
    userInfo:(NSDictionary *)dict;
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

@interface GateExtensionContextViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSExtensionContext *_context;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateExtensionContextViewController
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
    [title setText:@"ExtensionContext"];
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

    // Plain init holds no items,
    // compact widget mode, zero
    // hosted sizes, no intent.
    _context = [[NSExtensionContext alloc] init];
    check(_context != nil);
    check([_context isKindOfClass:
        [NSExtensionContext class]]);
    check([[_context inputItems] count] == 0);
    check([_context intent] == nil);
    check([_context widgetActiveDisplayMode] == 0);
    check([_context
        widgetLargestAvailableDisplayMode] == 0);
    check([_context
        hostedViewMaximumAllowedSize].width == 0);
    check([_context notificationActions] == nil);

    [_stateLabel setText:
        gateLabel(@"ExtensionContext Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Held input items, completion,
    // cancel, open and widget mode;
    // no host acts on any of them
    // and no handler is called.
    NSArray *items =
        [NSArray arrayWithObject:@"item"];
    [_context initWithInputItems:items];
    check([[_context inputItems] count] == 1);
    [_context completeRequestReturningItems:items
        completionHandler:nil];
    NSError *error =
        [NSError errorWithDomain:@"Gate" code:7
            userInfo:nil];
    check(error != nil);
    [_context cancelRequestWithError:error];
    NSURL *url = [NSURL URLWithString:
        @"https://example.com/open"];
    check(url != nil);
    [_context openURL:url completionHandler:nil];
    [_context setWidgetLargestAvailableDisplayMode:1];
    check([_context
        widgetLargestAvailableDisplayMode] == 1);
    check([_context
        widgetMaximumSizeForDisplayMode:1].height == 0);
    [_context setNotificationActions:items];
    check([[_context notificationActions] count] == 1);
    check([[_context description] length] > 0);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Notification and media calls
    // record only; re-init clears
    // held values; identity
    // equality and hash.
    [_context performNotificationDefaultAction];
    [_context dismissNotificationContentExtension];
    [_context mediaPlayingStarted];
    [_context mediaPlayingPaused];
    NSExtensionContext *other =
        [[NSExtensionContext alloc] init];
    check(other != nil && other != _context);
    [_context init];
    check([[_context inputItems] count] == 0);
    check([_context
        widgetLargestAvailableDisplayMode] == 0);
    check([_context notificationActions] == nil);
    check([_context isEqual:_context]);
    check(![_context isEqual:other]);
    check(![_context isEqual:nil]);
    check([_context hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateExtensionContextAppDelegate : NSObject {
    UIWindow *_window;
    GateExtensionContextViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateExtensionContextAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateExtensionContextViewController alloc] init];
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
                [GateExtensionContextAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
