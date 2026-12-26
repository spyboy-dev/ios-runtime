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
    UIRegion *_subject;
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
    [title setText:@"Region"];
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
    _subject = [[UIRegion alloc] init];
    check(_subject != nil);
    check(![_subject containsPoint:CGPointMake(0, 0)]);
    _subject = [[UIRegion alloc] initWithRadius:10];
    check(_subject != nil);
    check([_subject containsPoint:CGPointMake(6, 8)]);
    check(![_subject contains:CGPointMake(11, 0)]);
    check([[UIRegion alloc] initWithRadius:-1] == nil);
    UIRegion *infinite = [UIRegion infiniteRegion];
    check(infinite != nil);
    check([infinite containsPoint:
        CGPointMake(9999, -9999)]);
    [_stateLabel setText:gateLabel(@"Region Ready")];
}

- (void)runTapped:(UIButton *)sender {
    UIRegion *rect = [[UIRegion alloc]
        initWithSize:CGSizeMake(20, 10)];
    check(rect != nil);
    check([rect containsPoint:CGPointMake(10, 5)]);
    check(![rect containsPoint:CGPointMake(0, 6)]);
    check([[UIRegion alloc]
        initWithSize:CGSizeMake(-1, 10)] == nil);
    UIRegion *inverse = [_subject inverseRegion];
    check(![inverse containsPoint:CGPointMake(0, 0)]);
    check([inverse containsPoint:CGPointMake(20, 0)]);
    UIRegion *unionRegion =
        [_subject regionByUnionWithRegion:rect];
    check([unionRegion containsPoint:CGPointMake(0, 9)]);
    check([unionRegion containsPoint:CGPointMake(9, 4)]);
    check(![unionRegion containsPoint:CGPointMake(9, 9)]);
    UIRegion *inter = [_subject byIntersectionWith:rect];
    check([inter containsPoint:CGPointMake(0, 4)]);
    check(![inter containsPoint:CGPointMake(0, 9)]);
    UIRegion *diff =
        [_subject regionByDifferenceFromRegion:rect];
    check([diff containsPoint:CGPointMake(0, 9)]);
    check(![diff containsPoint:CGPointMake(0, 0)]);
    check([_subject regionByUnionWithRegion:nil] == nil);
    UIRegion *copy = [_subject copy];
    check(copy != nil && copy != _subject);
    check([copy containsPoint:CGPointMake(0, 9)]);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    check([_subject isEqual:_subject]);
    check(![_subject isEqual:nil]);
    [_subject init];
    check(![_subject containsPoint:CGPointMake(0, 0)]);
    UIRegion *fresh =
        [[UIRegion alloc] initWithCoder:nil];
    check(fresh != nil);
    check(![fresh containsPoint:CGPointMake(0, 0)]);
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
