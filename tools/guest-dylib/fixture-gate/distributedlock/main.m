// App-gate fixture:
// NSDistributedLock edges. Path, held
// state and lock date held as real values
// in-process with contention by path
// across lock objects in this process; no
// lock directory is created on disk and
// no other process is arbitrated with.
// Invalid values raise in the foundation
// unit test; the guest reaches valid
// values only.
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

@interface GateDistributedLockViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSDistributedLock *_lock;
    NSDistributedLock *_other;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateDistributedLockViewController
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
    [title setText:@"DistributedLock"];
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

    // Plain init: no path, no lock, no date.
    _lock = [[NSDistributedLock alloc] init];
    check(_lock != nil);
    check([_lock isKindOfClass:
        [NSDistributedLock class]]);
    check([_lock lockDate] == nil);
    check([[_lock description]
        containsString:@"NSDistributedLock"]);
    check([[_lock description]
        containsString:@"path: none"]);
    check([[_lock description]
        containsString:@"locked: false"]);

    [_stateLabel setText:
        gateLabel(@"DistributedLock Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Path init holds the path unlocked;
    // tryLock holds for real with a date and
    // a second lock at the same path
    // contends in this process.
    _lock = [[NSDistributedLock alloc]
        initWithPath:@"/tmp/gate.distlock"];
    check([_lock lockDate] == nil);
    check([_lock tryLock]);
    check(![_lock tryLock]);
    check([_lock lockDate] != nil);
    check([[_lock lockDate]
        isKindOfClass:[NSDate class]]);
    check([[_lock description]
        containsString:@"locked: true"]);
    _other = [NSDistributedLock
        lockWithPath:@"/tmp/gate.distlock"];
    check(_other != nil && _other != _lock);
    check(![_other tryLock]);
    check([_other lockDate] != nil);
    // A different path does not contend.
    NSDistributedLock *free = [NSDistributedLock
        lockWithPath:@"/tmp/gate.distlock2"];
    check([free tryLock]);
    check([_lock isEqual:_lock]);
    check(![_lock isEqual:_other]);
    check(![_lock isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // unlock releases; the contender wins.
    [_lock unlock];
    check([_lock lockDate] == nil);
    check([_other tryLock]);
    check([_other lockDate] != nil);
    // breakLock breaks every hold at the
    // path; the first lock then wins again.
    [_lock breakLock];
    check([_other lockDate] == nil);
    check([_lock tryLock]);
    check([_lock lockDate] != nil);
    check(![_lock isEqual:_other]);
    check([_lock hash] != [_other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateDistributedLockAppDelegate : NSObject {
    UIWindow *_window;
    GateDistributedLockViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDistributedLockAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDistributedLockViewController alloc] init];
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
                [GateDistributedLockAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
