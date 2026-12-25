// App-gate fixture:
// UIAccessibilityCustomRotor edges.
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



@interface GateCustomRotorViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIAccessibilityCustomRotor *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateCustomRotorViewController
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
    [title setText:@"CustomRotor"];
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

    // Plain init: no name, no
    // attributed name, type zero,
    // no block, nothing invented.
    _subject = [[UIAccessibilityCustomRotor alloc] init];
    check(_subject != nil);
    check([_subject name] == nil);
    check([_subject attributedName] == nil);
    check([_subject systemRotorType] == 0);
    check([_subject itemSearchBlock] == nil);


    [_stateLabel setText:
        gateLabel(@"CustomRotor Ready")];
}

- (void)runTapped:(UIButton *)sender {

    // Name and block held exactly;
    // setters move them. System
    // type held as given.
    id block = [[NSObject alloc] init];
    UIAccessibilityCustomRotor *rotor =
        [[UIAccessibilityCustomRotor alloc]
            initWithName:@"Headings"
         itemSearchBlock:block];
    check(rotor != nil);
    check([[rotor name]
        isEqualToString:@"Headings"]);
    check([rotor itemSearchBlock] == block);
    [rotor setName:@"Links"];
    check([[rotor name]
        isEqualToString:@"Links"]);
    [rotor setItemSearchBlock:nil];
    check([rotor itemSearchBlock] == nil);
    UIAccessibilityCustomRotor *sys =
        [[UIAccessibilityCustomRotor alloc]
            initWithSystemType:3
               itemSearchBlock:block];
    check(sys != nil);
    check([sys systemRotorType] == 3);
    check([sys name] == nil);
    check([_subject name] == nil);


    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {

    // Nil name and negative type
    // refused, old values stay;
    // description names the class.
    UIAccessibilityCustomRotor *bad =
        [[UIAccessibilityCustomRotor alloc]
            initWithName:nil
         itemSearchBlock:nil];
    check(bad == nil);
    UIAccessibilityCustomRotor *neg =
        [[UIAccessibilityCustomRotor alloc]
            initWithSystemType:-1
               itemSearchBlock:nil];
    check(neg == nil);
    [_subject setName:@"Keep"];
    [_subject setName:nil];
    check([[_subject name]
        isEqualToString:@"Keep"]);
    check([[_subject description]
        containsString:@"UIAccessibilityCustomRotor"]);


    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateCustomRotorAppDelegate : NSObject {
    UIWindow *_window;
    GateCustomRotorViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCustomRotorAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCustomRotorViewController alloc] init];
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
                [GateCustomRotorAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
