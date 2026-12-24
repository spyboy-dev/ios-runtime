// App-gate fixture:
// NSGarbageCollector edges.
// Enabled flag, collect counts
// and disabled pointers held as
// real values in-process; no
// garbage collector here, so
// nothing is collected,
// isCollecting stays NO and the
// zone is nil. Invalid values
// raise in the foundation unit
// test; the guest reaches valid
// values only. Labels plus
// swatch (red/green/blue).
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

@interface GateGarbageCollectorViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSGarbageCollector *_collector;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateGarbageCollectorViewController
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
    [title setText:@"GarbageCollector"];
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

    // Plain init disabled, not
    // collecting, nil zone; the
    // default collector is shared.
    _collector = [[NSGarbageCollector alloc] init];
    check(_collector != nil);
    check([_collector isKindOfClass:
        [NSGarbageCollector class]]);
    check(![_collector isEnabled]);
    check(![_collector isCollecting]);
    check([_collector zone] == 0);
    check([NSGarbageCollector defaultCollector] ==
        [NSGarbageCollector defaultCollector]);
    check([NSGarbageCollector defaultCollector] != nil);

    [_stateLabel setText:
        gateLabel(@"GarbageCollector Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Enable, collect counts and
    // disabled pointers record
    // only; nothing is collected.
    [_collector enable];
    check([_collector isEnabled]);
    [_collector collectIfNeeded];
    [_collector collectExhaustively];
    check(![_collector isCollecting]);
    static int gatePointer;
    [_collector disableCollectorForPointer:&gatePointer];
    [_collector disableCollectorForPointer:&gatePointer];
    check([[_collector description] length] > 0);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Disable, pointer re-enable
    // and re-init clear held
    // values; identity equality
    // and hash.
    [_collector disable];
    check(![_collector isEnabled]);
    static int gatePointer2;
    [_collector enableCollectorForPointer:&gatePointer2];
    NSGarbageCollector *other =
        [[NSGarbageCollector alloc] init];
    check(other != nil && other != _collector);
    [_collector enable];
    [_collector init];
    check(![_collector isEnabled]);
    check(![_collector isCollecting]);
    check([_collector isEqual:_collector]);
    check(![_collector isEqual:other]);
    check(![_collector isEqual:nil]);
    check([_collector hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateGarbageCollectorAppDelegate : NSObject {
    UIWindow *_window;
    GateGarbageCollectorViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateGarbageCollectorAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateGarbageCollectorViewController alloc] init];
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
                [GateGarbageCollectorAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
