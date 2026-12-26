// App-gate fixture:
// UIBandSelectionInteraction edges.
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



@interface GateBandSelectionViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIBandSelectionInteraction *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateBandSelectionViewController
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
    [title setText:@"BandSelection"];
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

    // Plain init: enabled, state
    // possible, zero rect, no
    // modifier flags, no
    // handlers.
    _subject = [[UIBandSelectionInteraction alloc] init];
    check(_subject != nil);
    check([_subject isEnabled] == YES);
    check([_subject state] == 0);
    check(doubleEq([_subject selectionRect].size.width, 0));
    check(doubleEq([_subject selectionRect].size.height, 0));
    check([_subject initialModifierFlags] == 0);
    check([_subject selectionHandler] == nil);
    check([_subject shouldBeginHandler] == nil);

    [_stateLabel setText:
        gateLabel(@"BandSelection Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Handler held exactly;
    // disabling and should-begin
    // handler held; state and
    // rect stay (no selection
    // run or faked).
    NSString *handler = @"selection-handler";
    UIBandSelectionInteraction *made =
        [[UIBandSelectionInteraction alloc]
            initWithSelectionHandler:handler];
    check(made != nil);
    check([made selectionHandler] == handler);
    [made setEnabled:NO];
    check([made isEnabled] == NO);
    NSString *shouldBegin = @"should-begin";
    [made setShouldBeginHandler:shouldBegin];
    check([made shouldBeginHandler] == shouldBegin);
    check([made state] == 0);
    check(doubleEq([made selectionRect].origin.x, 0));
    _subject = made;

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil selection handler
    // refused; old values stay;
    // description names class.
    check([[UIBandSelectionInteraction alloc]
        initWithSelectionHandler:nil] == nil);
    check([_subject selectionHandler] != nil);
    check([_subject isEnabled] == NO);
    check([[_subject description]
        containsString:@"UIBandSelectionInteraction"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateBandSelectionAppDelegate : NSObject {
    UIWindow *_window;
    GateBandSelectionViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateBandSelectionAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateBandSelectionViewController alloc] init];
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
                [GateBandSelectionAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
