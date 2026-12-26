// App-gate fixture:
// handlers edges.
// Values held real; nothing
// shown, run or faked.
// Labels plus swatch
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

static BOOL doubleEq(double a, double b) {
    double d = a - b;
    if (d < 0) d = -d;
    return d < 0.001;
}



@interface GateViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIResolvedShape *_subject;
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
    [title setText:@"ResolvedShape"];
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
    _subject = [[UIResolvedShape alloc] init];
    check(_subject != nil);
    check([_subject shape] == nil);
    check([_subject path] == nil);
    check(doubleEq([_subject boundingRect].size.width, 0));
    _subject = [[UIResolvedShape alloc]
        initWithShape:@"shape-token" path:@"path-token"
        boundingRect:CGRectMake(10, 20, 100, 80)];
    check(_subject != nil);
    check([[_subject shape] isEqual:@"shape-token"]);
    check([[_subject path] isEqual:@"path-token"]);
    check(doubleEq([_subject boundingRect].origin.x, 10));
    check(doubleEq([_subject boundingRect].size.height, 80));
    check([[UIResolvedShape alloc]
        initWithShape:nil path:nil
        boundingRect:CGRectMake(0, 0, -1, 4)] == nil);
    [_stateLabel setText:gateLabel(@"ResolvedShape Ready")];
}

- (void)runTapped:(UIButton *)sender {
    UIResolvedShape *inset =
        [_subject shapeByApplyingInset:5];
    check(inset != nil && inset != _subject);
    check(doubleEq([inset boundingRect].origin.x, 15));
    check(doubleEq([inset boundingRect].origin.y, 25));
    check(doubleEq([inset boundingRect].size.width, 90));
    check(doubleEq([inset boundingRect].size.height, 70));
    check([[_subject shape] isEqual:@"shape-token"]);
    check(doubleEq([_subject boundingRect].size.width, 100));
    UIResolvedShape *insets = [_subject
        shapeByApplyingInsets:
            NSDirectionalEdgeInsetsMake(1, 2, 3, 4)];
    check(doubleEq([insets boundingRect].origin.x, 12));
    check(doubleEq([insets boundingRect].origin.y, 21));
    check(doubleEq([insets boundingRect].size.width, 94));
    check(doubleEq([insets boundingRect].size.height, 76));
    UIResolvedShape *clamped =
        [_subject shapeByApplyingInset:1000];
    check(doubleEq([clamped boundingRect].size.width, 0));
    check([_subject shapeByApplyingInset:-1] == nil);
    [_subject setShape:nil];
    check([_subject shape] == nil);
    [_subject setBoundingRect:CGRectMake(1, 2, 3, 4)];
    check(doubleEq([_subject boundingRect].size.width, 3));
    [_subject setBoundingRect:CGRectMake(0, 0, -1, 4)];
    check(doubleEq([_subject boundingRect].size.width, 3));
    UIResolvedShape *copy = [_subject copy];
    check(copy != nil && copy != _subject);
    check([[copy path] isEqual:@"path-token"]);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    check([_subject isEqual:_subject]);
    check(![_subject isEqual:nil]);
    [_subject init];
    check([_subject path] == nil);
    check(doubleEq([_subject boundingRect].size.width, 0));
    UIResolvedShape *fresh =
        [[UIResolvedShape alloc] initWithCoder:nil];
    check(fresh != nil);
    check([fresh shape] == nil);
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
