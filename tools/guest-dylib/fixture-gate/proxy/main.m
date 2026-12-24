// App-gate fixture: NSProxy
// edges. Root class with no
// NSObject superclass, identity
// equality, no copy; the base
// proxy forwards nothing and
// invents no method signature.
// Forwarding raises in the
// foundation unit test; the
// guest reaches valid values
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

@interface GateProxyViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSProxy *_proxy;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateProxyViewController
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
    [title setText:@"Proxy"];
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

    // Root class: no superclass,
    // isProxy, weak references
    // allowed, identity equality.
    _proxy = [[NSProxy alloc] init];
    check(_proxy != nil);
    check([_proxy isKindOfClass:[NSProxy class]]);
    check(![_proxy isKindOfClass:[NSObject class]]);
    check([_proxy superclass] == nil);
    check([_proxy isProxy]);
    check([_proxy allowsWeakReference]);
    check([_proxy retainWeakReference]);
    check([_proxy isEqual:_proxy]);
    check(![_proxy isEqual:nil]);

    [_stateLabel setText:
        gateLabel(@"Proxy Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Responds only to its own
    // selectors, no method
    // signature invented.
    check([_proxy respondsToSelector:
        @selector(forwardInvocation:)]);
    check([_proxy respondsToSelector:
        @selector(methodSignatureForSelector:)]);
    check(![_proxy respondsToSelector:
        @selector(count)]);
    check([_proxy methodSignatureForSelector:
        @selector(count)] == nil);
    check([[_proxy description] length] > 0);
    check([[_proxy debugDescription] length] > 0);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // A second proxy is not equal,
    // hash is identity, re-init
    // clears counts, finalize is a
    // no-op. Forwarding raises and
    // is proven in the foundation
    // unit test.
    NSProxy *other = [[NSProxy alloc] init];
    check(other != nil && other != _proxy);
    check(![_proxy isEqual:other]);
    check([_proxy hash] != [other hash]);
    [_proxy init];
    [_proxy finalize];
    check([_proxy isProxy]);
    check([[_proxy description] length] > 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateProxyAppDelegate : NSObject {
    UIWindow *_window;
    GateProxyViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateProxyAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateProxyViewController alloc] init];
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
                [GateProxyAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
