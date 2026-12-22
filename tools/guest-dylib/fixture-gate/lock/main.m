// App-gate fixture: NSLock, NSRecursiveLock,
// NSCondition, NSConditionLock. The shape apps use:
// tryLock and lockBeforeDate: contention answers,
// recursive nesting counts, condition wait timeout
// keeping the lock, condition-lock integer gating
// with unlockWithCondition: handing over. Host checks
// exact labels plus swatch pixels (red ready, green
// run, blue edges). Every value is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

// Deadlines are fixed epoch dates: 1970 is past,
// 2100 is future, no clock reading involved.
#define PAST_DATE [NSDate dateWithTimeIntervalSince1970:0]
#define FUTURE_DATE \
    [NSDate dateWithTimeIntervalSince1970:4102444800]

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

@interface GateLockViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateLockViewController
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
    [title setText:@"NSLock"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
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

    // NSLock: name defaults nil and round-trips;
    // tryLock acquires once, then answers NO while
    // held; a free lock acquires before a past date.
    NSLock *lock = [[NSLock alloc] init];
    check(lock != nil);
    check([lock isKindOfClass:[NSObject class]]);
    check([lock name] == nil);
    [lock setName:@"gate-lock"];
    check([[lock name] isEqualToString:@"gate-lock"]);
    check([lock tryLock] == YES);
    check([lock tryLock] == NO);
    [lock unlock];
    check([lock lockBeforeDate:PAST_DATE] == YES);
    [lock unlock];

    // NSRecursiveLock nests: two locks plus a tryLock
    // need three unlocks before it is free again.
    NSRecursiveLock *rlock = [[NSRecursiveLock alloc] init];
    check([rlock isKindOfClass:[NSObject class]]);
    [rlock lock];
    [rlock lock];
    check([rlock tryLock] == YES);
    [rlock unlock];
    [rlock unlock];
    check([rlock tryLock] == YES);
    [rlock unlock];
    [rlock unlock];

    // NSCondition signal/broadcast need no lock held.
    NSCondition *cond = [[NSCondition alloc] init];
    check([cond isKindOfClass:[NSObject class]]);
    check([cond name] == nil);
    [cond signal];
    [cond broadcast];

    // NSConditionLock starts at its init condition;
    // a mismatched tryLockWhenCondition: answers NO
    // without locking, the match acquires, and
    // unlockWithCondition: sets the next condition.
    NSConditionLock *clock = [[NSConditionLock alloc]
        initWithCondition:7];
    check([clock isKindOfClass:[NSObject class]]);
    check([clock condition] == 7);
    check([clock tryLockWhenCondition:6] == NO);
    check([clock tryLockWhenCondition:7] == YES);
    [clock unlockWithCondition:9];
    check([clock condition] == 9);

    [_stateLabel setText:gateLabel(@"Lock Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // A held NSLock times out lockBeforeDate: NO and
    // tryLock NO; once unlocked both acquire again.
    NSLock *lock = [[NSLock alloc] init];
    [lock lock];
    check([lock lockBeforeDate:FUTURE_DATE] == NO);
    check([lock tryLock] == NO);
    [lock unlock];
    check([lock lockBeforeDate:FUTURE_DATE] == YES);
    [lock unlock];

    // NSCondition waitUntilDate: times out NO with
    // the lock still held; wait returns holding it;
    // one unlock frees it for the next lock.
    NSCondition *cond = [[NSCondition alloc] init];
    [cond setName:@"gate-cond"];
    check([[cond name] isEqualToString:@"gate-cond"]);
    [cond lock];
    check([cond waitUntilDate:PAST_DATE] == NO);
    [cond wait];
    [cond signal];
    [cond unlock];
    [cond lock];
    check([cond waitUntilDate:FUTURE_DATE] == NO);
    [cond unlock];

    // NSConditionLock lockWhenCondition: acquires on
    // the matching condition; while held tryLock is
    // NO; lockWhenCondition:beforeDate: acquires on
    // the handed-over condition even past the date.
    NSConditionLock *clock = [[NSConditionLock alloc]
        initWithCondition:9];
    [clock lockWhenCondition:9];
    check([clock tryLock] == NO);
    check([clock lockBeforeDate:FUTURE_DATE] == NO);
    [clock unlockWithCondition:3];
    check([clock lockWhenCondition:3
        beforeDate:PAST_DATE] == YES);
    [clock unlock];

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // setName:nil clears the name on all four.
    NSLock *lock = [[NSLock alloc] init];
    [lock setName:@"x"];
    [lock setName:nil];
    check([lock name] == nil);
    NSRecursiveLock *rlock = [[NSRecursiveLock alloc] init];
    [rlock setName:@"x"];
    [rlock setName:nil];
    check([rlock name] == nil);
    NSCondition *cond = [[NSCondition alloc] init];
    [cond setName:@"x"];
    [cond setName:nil];
    check([cond name] == nil);

    // A held recursive lock still acquires through
    // lockBeforeDate: and counts the extra hold.
    [rlock lock];
    check([rlock lockBeforeDate:PAST_DATE] == YES);
    [rlock unlock];
    check([rlock tryLock] == YES);
    [rlock unlock];
    [rlock unlock];

    // Default NSConditionLock condition is 0; a
    // mismatched beforeDate: answers NO and leaves
    // it unlocked, so tryLock still acquires.
    NSConditionLock *clock = [[NSConditionLock alloc] init];
    check([clock condition] == 0);
    check([clock lockWhenCondition:5
        beforeDate:FUTURE_DATE] == NO);
    check([clock tryLock] == YES);
    [clock unlockWithCondition:5];
    check([clock condition] == 5);
    check([clock lockBeforeDate:PAST_DATE] == YES);
    [clock unlock];

    // A name set before initWithCondition: survives
    // the init, which sets condition and unlocks.
    NSConditionLock *named = [[NSConditionLock alloc] init];
    [named setName:@"gate-clock"];
    named = [named initWithCondition:5];
    check([[named name] isEqualToString:@"gate-clock"]);
    check([named condition] == 5);
    check([named tryLockWhenCondition:5] == YES);
    [named unlock];

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateLockAppDelegate : NSObject {
    UIWindow *_window;
    GateLockViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateLockAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateLockViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateLockAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
