// App-gate fixture:
// NSDataAsset edges.
// Name, data and type held
// real; no asset catalog is
// loaded or faked.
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



@interface GateDataAssetViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSDataAsset *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateDataAssetViewController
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
    [title setText:@"DataAsset"];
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

    // Plain init: empty name, no
    // data, nothing invented.
    _subject = [[NSDataAsset alloc] init];
    check(_subject != nil);
    check([[_subject name] length] == 0);
    check([_subject data] == nil);
    check([_subject typeIdentifier] == nil);


    [_stateLabel setText:
        gateLabel(@"DataAsset Ready")];
}

- (void)runTapped:(UIButton *)sender {

    // Name-only init holds the
    // name; no catalog loaded, so
    // data stays nil. Supplied
    // data and type held exactly.
    NSDataAsset *asset =
        [[NSDataAsset alloc]
            initWithName:@"Payload"];
    check(asset != nil);
    check([[asset name]
        isEqualToString:@"Payload"]);
    check([asset data] == nil);
    NSData *bytes =
        [NSData dataWithBytes:"\x01\x02\x03\x04"
                       length:4];
    NSDataAsset *full =
        [[NSDataAsset alloc]
            initWithName:@"Payload"
                    data:bytes
          typeIdentifier:@"public.data"];
    check(full != nil);
    check([[full data] length] == 4);
    check([[full typeIdentifier]
        isEqualToString:@"public.data"]);
    check([[_subject name] length] == 0);


    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {

    // Nil name or data is refused
    // and old values stay;
    // description names the class.
    NSDataAsset *bad =
        [[NSDataAsset alloc]
            initWithName:nil];
    check(bad == nil);
    bad = [[NSDataAsset alloc]
        initWithName:@"x"
                data:nil
      typeIdentifier:@"public.data"];
    check(bad == nil);
    check([[_subject name] length] == 0);
    check([[_subject description]
        containsString:@"NSDataAsset"]);


    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateDataAssetAppDelegate : NSObject {
    UIWindow *_window;
    GateDataAssetViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDataAssetAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDataAssetViewController alloc] init];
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
                [GateDataAssetAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
