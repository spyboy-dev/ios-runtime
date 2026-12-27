// App-gate fixture:
// slidertrackconfiguration edges.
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
    UISliderTrackConfiguration *_subject;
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
    [title setText:@"SliderTrackConfiguration"];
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
_subject = [[UISliderTrackConfiguration alloc] init];
    check(_subject != nil);
    check([[_subject ticks] count] == 0);
    check([_subject allowsTickValuesOnly]);
    check(doubleEq([_subject minimumEnabledValue], 0));
    check(doubleEq([_subject maximumEnabledValue], 1));
    check(doubleEq([_subject neutralValue], 0));
    check([_subject description] != nil);
    [_stateLabel setText:gateLabel(@"SliderTrackConfiguration Ready")];
}

- (void)runTapped:(UIButton *)sender {
UISliderTick *tick1 = [UISliderTick
        tickWithPosition:0 title:@"Low" image:nil];
    UISliderTick *tick2 = [UISliderTick
        tickWithPosition:1 title:@"High" image:nil];
    UISliderTrackConfiguration *made =
        [UISliderTrackConfiguration configurationWithTicks:
            [NSArray arrayWithObjects:tick1, tick2, nil]];
    check(made != nil && made != _subject);
    check([[made ticks] count] == 2);
    check([[made ticks] objectAtIndex:0] == tick1);
    check([[made ticks] objectAtIndex:1] == tick2);
    UISliderTrackConfiguration *numbered =
        [UISliderTrackConfiguration
            configurationWithNumberOfTicks:3];
    check([[numbered ticks] count] == 3);
    check(doubleEq([(UISliderTick *)[[numbered ticks]
        objectAtIndex:0] position], 0));
    check(doubleEq([(UISliderTick *)[[numbered ticks]
        objectAtIndex:1] position], 0.5));
    check(doubleEq([(UISliderTick *)[[numbered ticks]
        objectAtIndex:2] position], 1));
    [_subject setAllowsTickValuesOnly:NO];
    [_subject setMinimumEnabledValue:0.25];
    [_subject setMaximumEnabledValue:0.75];
    [_subject setNeutralValue:0.5];
    [_subject setTicks:[NSArray arrayWithObject:tick1]];
    check(![_subject allowsTickValuesOnly]);
    check(doubleEq([_subject minimumEnabledValue], 0.25));
    check(doubleEq([_subject maximumEnabledValue], 0.75));
    check(doubleEq([_subject neutralValue], 0.5));
    check([[_subject ticks] count] == 1);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
check([_subject isEqual:_subject]);
    check(![_subject isEqual:nil]);
    check([UISliderTrackConfiguration
        configurationWithTicks:nil] == nil);
    check([UISliderTrackConfiguration
        configurationWithNumberOfTicks:-1] == nil);
    [_subject setTicks:nil];
    check([[_subject ticks] count] == 1);
    [_subject setMinimumEnabledValue:2];
    check(doubleEq([_subject minimumEnabledValue], 0.25));
    [_subject setMaximumEnabledValue:0];
    check(doubleEq([_subject maximumEnabledValue], 0.75));
    [_subject init];
    check([[_subject ticks] count] == 0);
    check([_subject allowsTickValuesOnly]);
    check(doubleEq([_subject neutralValue], 0));
    UISliderTrackConfiguration *fresh =
        [[UISliderTrackConfiguration alloc] initWithCoder:nil];
    check(fresh != nil);
    check([[fresh ticks] count] == 0);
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
