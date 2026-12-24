// App-gate fixture:
// NSSpellServer edges.
// Delegate, language and vendor
// held as real values
// in-process; no spell server
// or user dictionary here, so
// register and run record only
// and answer NO. Invalid values
// raise in the foundation unit
// test; the guest reaches valid
// values only. Labels plus
// swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)fileURLWithPath:(NSString *)path;
- (NSString *)path;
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


@interface GateSpellServerViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSSpellServer *_server;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateSpellServerViewController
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
    [title setText:@"SpellServer"];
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

    // Plain init: delegate nil.
    _server = [[NSSpellServer alloc] init];
    check(_server != nil);
    check([_server delegate] == nil);

    [_stateLabel setText:
        gateLabel(@"SpellServer Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Delegate held; register and
    // word check record and answer
    // NO; run records only.
    [_server setDelegate:self];
    check([_server delegate] == self);
    check([_server registerLanguage:@"en"
        byVendor:@"Example"] == NO);
    check([_server
        isWordInUserDictionaries:@"hello"
        caseSensitive:YES] == NO);
    [_server run];
    check([[_server description]
        containsString:@"language: en"]);
    check([[_server description]
        containsString:@"vendor: Example"]);
    check([[_server description]
        containsString:@"registrations: 1"]);
    check([[_server description]
        containsString:@"runs: 1"]);
    check([[_server description]
        containsString:@"checks: 1"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil delegate clears, re-init
    // clears, identity.
    [_server setDelegate:nil];
    check([_server delegate] == nil);
    [_server init];
    check([[_server description]
        containsString:@"registrations: 0"]);
    check([[_server description]
        containsString:@"language: none"]);
    check([_server registerLanguage:@"fr"
        byVendor:@"Example"] == NO);
    check([[_server description]
        containsString:@"language: fr"]);
    check([_server isEqual:_server]);
    check([[_server description] length] > 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateSpellServerAppDelegate : NSObject {
    UIWindow *_window;
    GateSpellServerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateSpellServerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateSpellServerViewController alloc] init];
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
                [GateSpellServerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
