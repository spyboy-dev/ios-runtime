// App-gate fixture: NSAssertionHandler edges.
// +currentHandler is held in the current thread's
// threadDictionary under NSAssertionHandlerKey
// (@"NSAssertionHandler"); a custom handler installed
// there is returned as-is and removing it creates a
// fresh one. handleFailure... is not called here
// because an uncaught failure ends the guest call on
// the host (proven in the foundation unit test
// instead). Labels plus swatch pixels (red ready,
// green run, blue edges). Fixed values.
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

@interface GateAssertionViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSAssertionHandler *_current;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateAssertionViewController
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
    [title setText:@"NSAssertionHandler"];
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

    _current = [NSAssertionHandler currentHandler];
    check(_current != nil);
    check([_current isKindOfClass:[NSAssertionHandler class]]);
    check([_current isKindOfClass:[NSObject class]]);
    check([NSAssertionHandler currentHandler] == _current);
    NSMutableDictionary *dict =
        [[NSThread currentThread] threadDictionary];
    check(dict != nil);
    check([dict objectForKey:@"NSAssertionHandler"] == _current);

    [_stateLabel setText:gateLabel(@"Assertion Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // A custom handler installed under the key is
    // returned as-is by +currentHandler.
    NSMutableDictionary *dict =
        [[NSThread currentThread] threadDictionary];
    NSAssertionHandler *custom =
        [[NSAssertionHandler alloc] init];
    check(custom != nil);
    check(custom != _current);
    [dict setObject:custom forKey:@"NSAssertionHandler"];
    check([NSAssertionHandler currentHandler] == custom);
    // Removing it makes the next call create a fresh,
    // then stable, handler.
    [dict removeObjectForKey:@"NSAssertionHandler"];
    NSAssertionHandler *fresh =
        [NSAssertionHandler currentHandler];
    check(fresh != nil);
    check(fresh != custom);
    check([NSAssertionHandler currentHandler] == fresh);
    check([dict objectForKey:@"NSAssertionHandler"] == fresh);
    _current = fresh;

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Plain init: distinct instance, identity equality.
    NSAssertionHandler *plain =
        [[NSAssertionHandler alloc] init];
    check(plain != nil);
    check(plain != _current);
    check([plain isEqual:plain]);
    check(![plain isEqual:_current]);
    check([plain hash] == [plain hash]);
    check([[plain description]
        containsString:@"NSAssertionHandler"]);
    check([[NSThread currentThread] threadDictionary] != nil);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateAssertionAppDelegate : NSObject {
    UIWindow *_window;
    GateAssertionViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAssertionAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateAssertionViewController alloc] init];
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
                [GateAssertionAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
