// App-gate fixture: NSBackgroundActivityScheduler edges.
// Identifier and scheduling values are real values held
// in this guest process only. No background-activity
// daemon here, none faked, so a scheduled block is
// recorded in-process and never invoked; shouldDefer is
// YES while pending, invalidate drops it. Labels plus
// swatch pixels (red ready, green run, blue edges).
// Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_fail_lines[8];
static BOOL g_block_ran = NO;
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

@interface GateBGActivityViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSBackgroundActivityScheduler *_scheduler;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateBGActivityViewController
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
    [title setText:@"NSBackgroundActivityScheduler"];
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

    _scheduler = [[NSBackgroundActivityScheduler alloc]
        initWithIdentifier:@"com.example.gate.activity"];
    check(_scheduler != nil);
    check([_scheduler isKindOfClass:
        [NSBackgroundActivityScheduler class]]);
    check([_scheduler isKindOfClass:[NSObject class]]);
    check([[_scheduler identifier]
        isEqualToString:@"com.example.gate.activity"]);
    check(![_scheduler repeats]);
    check([_scheduler interval] == 0);
    check([_scheduler tolerance] == 0);
    check([_scheduler qualityOfService] == 9);
    check(![_scheduler shouldDefer]);
    check(NSBackgroundActivityResultFinished == 0);
    check(NSBackgroundActivityResultDeferred == 1);

    [_stateLabel setText:gateLabel(@"Activity Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_scheduler setRepeats:YES];
    [_scheduler setInterval:3600];
    [_scheduler setTolerance:600];
    [_scheduler setQualityOfService:17];
    check([_scheduler repeats]);
    check([_scheduler interval] == 3600);
    check([_scheduler tolerance] == 600);
    check([_scheduler qualityOfService] == 17);
    // Recorded in-process only; no daemon grants it, so
    // the block does not run and shouldDefer is YES.
    [_scheduler scheduleWithBlock:
        ^(NSBackgroundActivityCompletionHandler done) {
            g_block_ran = YES;
            done(NSBackgroundActivityResultFinished);
        }];
    check(!g_block_ran);
    check([_scheduler shouldDefer]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Invalidate drops the pending block, idempotently.
    [_scheduler invalidate];
    check(![_scheduler shouldDefer]);
    check(!g_block_ran);
    [_scheduler invalidate];
    check(![_scheduler shouldDefer]);
    check([[_scheduler identifier]
        isEqualToString:@"com.example.gate.activity"]);
    // A fresh scheduler has the defaults again.
    NSBackgroundActivityScheduler *fresh =
        [[NSBackgroundActivityScheduler alloc]
            initWithIdentifier:@"com.example.gate.other"];
    check(![fresh repeats]);
    check([fresh qualityOfService] == 9);
    check(![fresh shouldDefer]);
    check(![fresh isEqual:_scheduler]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateBGActivityAppDelegate : NSObject {
    UIWindow *_window;
    GateBGActivityViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateBGActivityAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateBGActivityViewController alloc] init];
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
                [GateBGActivityAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
