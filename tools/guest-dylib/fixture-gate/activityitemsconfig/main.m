// App-gate fixture:
// UIActivityItemsConfiguration edges.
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



@interface GateActivityItemsConfigViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIActivityItemsConfiguration *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateActivityItemsConfigViewController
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
    [title setText:@"ActivityItemsConfig"];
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

    // Plain init: no providers,
    // no objects, no local
    // object, no interactions.
    _subject = [[UIActivityItemsConfiguration alloc] init];
    check(_subject != nil);
    check([[_subject itemProviders] count] == 0);
    check([[_subject objects] count] == 0);
    check([_subject localObject] == nil);
    check([_subject supportedInteractions] == 0);


    [_stateLabel setText:
        gateLabel(@"ActivityItemsConfig Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Providers, local object
    // and interactions held
    // exactly; objects factory
    // holds its objects.
    id provider = [[NSItemProvider alloc]
        initWithObject:@"photo"];
    NSArray *providers =
        [NSArray arrayWithObjects:provider, nil];
    UIActivityItemsConfiguration *made =
        [[UIActivityItemsConfiguration alloc]
            initWithItemProviders:providers];
    check(made != nil);
    check([[made itemProviders] count] == 1);
    check([[made itemProviders] objectAtIndex:0]
        == provider);
    [made setLocalObject:@"local"];
    [made setSupportedInteractions:3];
    check([[made localObject]
        isEqualToString:@"local"]);
    check([made supportedInteractions] == 3);
    UIActivityItemsConfiguration *objects =
        [UIActivityItemsConfiguration
            activityItemsConfigurationWithObjects:
                [NSArray arrayWithObjects:@"a", @"b", nil]];
    check(objects != nil);
    check([[objects objects] count] == 2);
    check([[objects itemProviders] count] == 0);
    _subject = made;

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil arrays refused,
    // unknown interaction
    // refused, old values stay;
    // description names class.
    check([[UIActivityItemsConfiguration alloc]
        initWithItemProviders:nil] == nil);
    check([[UIActivityItemsConfiguration alloc]
        initWithObjects:nil] == nil);
    check([UIActivityItemsConfiguration
        activityItemsConfigurationWithObjects:nil]
        == nil);
    [_subject setSupportedInteractions:4];
    [_subject setSupportedInteractions:-1];
    check([_subject supportedInteractions] == 3);
    check([[ _subject description]
        containsString:@"UIActivityItemsConfiguration"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateActivityItemsConfigAppDelegate : NSObject {
    UIWindow *_window;
    GateActivityItemsConfigViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateActivityItemsConfigAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateActivityItemsConfigViewController alloc] init];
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
                [GateActivityItemsConfigAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
