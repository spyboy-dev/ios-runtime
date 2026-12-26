// App-gate fixture:
// handlers edges.
// Values held real; nothing
// shown, run or faked.
// Labels plus swatch
// (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);
@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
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

static BOOL doubleEq(double a, double b) {
    double d = a - b;
    if (d < 0) d = -d;
    return d < 0.001;
}



@interface GateViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIFocusHaloEffect *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateViewController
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
    [title setText:@"FocusHaloEffect"];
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
_subject = [[UIFocusHaloEffect alloc]
        initWithRoundedRect:CGRectMake(10, 20, 100, 50)
        cornerRadius:12 curve:1];
    check(_subject != nil);
    check(doubleEq([_subject rect].origin.x, 10));
    check(doubleEq([_subject rect].size.width, 100));
    check(doubleEq([_subject cornerRadius], 12));
    check([_subject curve] == 1);
    check([_subject position] == 0);
    check([_subject automatic] == 0);
    check([_subject outside] == 1);
    check([_subject inside] == 2);
    check([_subject containerView] == nil);
    check([_subject referenceView] == nil);
    [_stateLabel setText:gateLabel(@"FocusHaloEffect Ready")];
}

- (void)runTapped:(UIButton *)sender {
    id container = [[UIView alloc] init];
    id reference = [[UIView alloc] init];
    [_subject setContainerView:container];
    [_subject setReferenceView:reference];
    [_subject setPosition:2];
    check([_subject containerView] == container);
    check([_subject referenceView] == reference);
    check([_subject position] == 2);
    check([_subject effect] == _subject);
    id path = [[UIView alloc] init];
    id byPath = [UIFocusHaloEffect effectWithPath:path];
    check(byPath != nil);
    check([byPath path] == path);
    id byRect = [UIFocusHaloEffect
        effectWithRect:CGRectMake(1, 2, 30, 40)];
    check(byRect != nil);
    check(doubleEq([byRect rect].size.height, 40));
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    check([[UIFocusHaloEffect alloc] initWithPath:nil] == nil);
    check([UIFocusHaloEffect effectWithPath:nil] == nil);
    check([[UIFocusHaloEffect alloc]
        initWithRect:CGRectMake(0, 0, -1, 10)] == nil);
    check([[UIFocusHaloEffect alloc]
        initWithRoundedRect:CGRectMake(0, 0, 10, 10)
        cornerRadius:-1 curve:0] == nil);
    check([[UIFocusHaloEffect alloc]
        initWithRoundedRect:CGRectMake(0, 0, 10, 10)
        cornerRadius:4 curve:9] == nil);
    check([[UIFocusHaloEffect alloc]
        initWithRawValue:9] == nil);
    [_subject setPosition:9];
    check([_subject position] == 2);
    check([_subject isEqual:_subject]);
    [_subject init];
    check([_subject position] == 0);
    check([_subject containerView] == nil);
    check(doubleEq([_subject cornerRadius], 0));
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateAppDelegate : NSObject {
    UIWindow *_window;
    GateViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateViewController alloc] init];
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
                [GateAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
