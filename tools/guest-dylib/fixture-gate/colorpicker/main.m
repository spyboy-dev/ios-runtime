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



@interface GateColorPickerViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIColorPickerViewController *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateColorPickerViewController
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
    [title setText:@"ColorPicker"];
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
    _subject = [[UIColorPickerViewController alloc] init];
    check(_subject != nil);
    check([_subject selectedColor] == nil);
    check([_subject delegate] == nil);
    check([_subject supportsAlpha] == YES);
    check([_subject supportsEyedropper] == YES);
    check(doubleEq([_subject maximumLinearExposure], 1));
    [_stateLabel setText:gateLabel(@"ColorPicker Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setSelectedColor:[UIColor redColor]];
    check([_subject selectedColor] != nil);
    [_subject setDelegate:self];
    check([_subject delegate] == self);
    [_subject setSupportsAlpha:NO];
    check([_subject supportsAlpha] == NO);
    [_subject setSupportsEyedropper:NO];
    check([_subject supportsEyedropper] == NO);
    [_subject setMaximumLinearExposure:4];
    check(doubleEq([_subject maximumLinearExposure], 4));
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    [_subject setSelectedColor:nil];
    check([_subject selectedColor] != nil);
    [_subject setMaximumLinearExposure:-1];
    check(doubleEq([_subject maximumLinearExposure], 4));
    check([_subject isEqual:_subject]);
    check([[_subject description]
        containsString:@"supportsAlpha=0"]);
    [_subject setDelegate:nil];
    check([_subject delegate] == nil);
    [_subject initWithNibName:@"Picker" bundle:nil];
    check([_subject selectedColor] == nil);
    check([_subject supportsAlpha] == YES);
    check(doubleEq([_subject maximumLinearExposure], 1));
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateColorPickerAppDelegate : NSObject {
    UIWindow *_window;
    GateColorPickerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateColorPickerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateColorPickerViewController alloc] init];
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
                [GateColorPickerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
