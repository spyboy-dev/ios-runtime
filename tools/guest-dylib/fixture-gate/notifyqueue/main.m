// App-gate fixture: NSNotificationQueue edges. Queued
// notifications in this guest process only, posted
// through the queue's center. ASAP/idle wait for a
// run-loop pass, PostNow posts at once, coalescing
// and dequeue match by name/sender, custom modes
// wait for their mode. No cross-process or
// distributed notification service here, none faked.
// Labels plus swatch pixels (red ready, green run,
// blue edges). Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSRunLoop : NSObject
+ (NSRunLoop *)mainRunLoop;
- (void)runUntilDate:(NSDate *)date;
- (BOOL)runMode:(NSString *)mode beforeDate:(NSDate *)date;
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

static NSNotification *taggedNote(NSInteger tag) {
    return [NSNotification
        notificationWithName:@"GateQueueNote" object:nil
        userInfo:[NSDictionary dictionaryWithObject:
            [NSNumber numberWithInteger:tag] forKey:@"tag"]];
}

@interface GateNotifyQueueViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSNotificationQueue *_queue;
    NSInteger _count;
    NSInteger _lastTag;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateNotifyQueueViewController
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

- (void)note:(NSNotification *)note {
    check([[note name] isEqualToString:@"GateQueueNote"]);
    _count++;
    _lastTag = [[[note userInfo] objectForKey:@"tag"]
        integerValue];
}

- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    UILabel *title = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"NSNotificationQueue"];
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

    [[NSNotificationCenter defaultCenter]
        addObserver:self selector:@selector(note:)
               name:@"GateQueueNote" object:nil];
    _queue = [NSNotificationQueue defaultQueue];
    check(_queue != nil);
    check(_queue == [NSNotificationQueue defaultQueue]);
    check([_queue isKindOfClass:
        [NSNotificationQueue class]]);
    check([_queue isKindOfClass:[NSObject class]]);
    // Two ASAP entries coalesce on name and sender:
    // nothing posts until the run loop runs.
    [_queue enqueueNotification:taggedNote(1)
                   postingStyle:NSPostASAP];
    [_queue enqueueNotification:taggedNote(2)
                   postingStyle:NSPostASAP];
    check(_count == 0);

    [_stateLabel setText:gateLabel(@"Queue Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [[NSRunLoop mainRunLoop] runUntilDate:[NSDate date]];
    check(_count == 1);
    check(_lastTag == 2);
    // PostNow posts at once.
    [_queue enqueueNotification:taggedNote(3)
                   postingStyle:NSPostNow];
    check(_count == 2);
    check(_lastTag == 3);
    // Idle entry dequeued by name never posts.
    NSNotification *idle = taggedNote(4);
    [_queue enqueueNotification:idle
                   postingStyle:NSPostWhenIdle
                   coalesceMask:NSNotificationNoCoalescing
                       forModes:nil];
    [_queue dequeueNotificationsMatching:idle
        coalesceMask:NSNotificationCoalescingOnName];
    [[NSRunLoop mainRunLoop] runUntilDate:[NSDate date]];
    check(_count == 2);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Custom-mode entry waits for its mode.
    [_queue enqueueNotification:taggedNote(5)
                   postingStyle:NSPostASAP
                   coalesceMask:NSNotificationNoCoalescing
                       forModes:@[@"GateQueueMode"]];
    [[NSRunLoop mainRunLoop] runUntilDate:[NSDate date]];
    check(_count == 2);
    [[NSRunLoop mainRunLoop] runMode:@"GateQueueMode"
                          beforeDate:[NSDate date]];
    check(_count == 3);
    check(_lastTag == 5);
    // A queue on an independent center does not reach
    // default-center observers; plain init does.
    NSNotificationCenter *ind =
        [[NSNotificationCenter alloc] init];
    NSNotificationQueue *indQueue =
        [[NSNotificationQueue alloc]
            initWithNotificationCenter:ind];
    check(indQueue != nil && indQueue != _queue);
    [indQueue enqueueNotification:taggedNote(6)
                     postingStyle:NSPostNow];
    check(_count == 3);
    NSNotificationQueue *plain =
        [[NSNotificationQueue alloc] init];
    [plain enqueueNotification:taggedNote(7)
                  postingStyle:NSPostNow];
    check(_count == 4);
    check(_lastTag == 7);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateNotifyQueueAppDelegate : NSObject {
    UIWindow *_window;
    GateNotifyQueueViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateNotifyQueueAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateNotifyQueueViewController alloc] init];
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
                [GateNotifyQueueAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
