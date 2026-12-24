// App-gate fixture:
// NSTermOfAddress edges.
// Kind, language identifier
// and pronouns held as real
// values in-process; no user
// profile or localization
// engine here, so currentUser
// invents no profile and the
// localized factory holds its
// values only. Invalid values
// raise in the foundation unit
// test; the guest reaches
// valid values only. Labels
// plus swatch (red/green/blue).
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


@interface GateTermOfAddressViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSTermOfAddress *_term;
    NSMorphologyPronoun *_pronouns;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateTermOfAddressViewController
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
    [title setText:@"TermOfAddress"];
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

    // Plain init: kind none,
    // language and pronouns nil.
    _term = [[NSTermOfAddress alloc] init];
    check(_term != nil);
    check([_term languageIdentifier] == nil);
    check([_term pronouns] == nil);
    check([[_term description]
        containsString:@"kind: none"]);

    [_stateLabel setText:
        gateLabel(@"TermOfAddress Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Class kinds are fresh
    // instances; localized holds
    // language and pronouns.
    NSTermOfAddress *feminine =
        [NSTermOfAddress feminine];
    check(feminine != nil);
    check(feminine != _term);
    check([[feminine description]
        containsString:@"kind: feminine"]);
    check([feminine languageIdentifier] == nil);
    check([feminine pronouns] == nil);
    NSTermOfAddress *current =
        [NSTermOfAddress currentUser];
    check([[current description]
        containsString:@"kind: currentUser"]);
    check([current languageIdentifier] == nil);
    check([current pronouns] == nil);
    _pronouns = [[NSMorphologyPronoun alloc] init];
    NSTermOfAddress *localized = [NSTermOfAddress
        localizedForLanguageIdentifier:@"en"
        withPronouns:_pronouns];
    check(localized != nil);
    check([[localized languageIdentifier]
        isEqualToString:@"en"]);
    check([localized pronouns] == _pronouns);
    check([[localized description]
        containsString:@"kind: localized"]);
    check([[localized description]
        containsString:@"language: en"]);
    check([[localized description]
        containsString:@"pronouns: set"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Other kinds, re-init
    // clears, identity.
    NSTermOfAddress *masculine =
        [NSTermOfAddress masculine];
    check([[masculine description]
        containsString:@"kind: masculine"]);
    NSTermOfAddress *neutral =
        [NSTermOfAddress neutral];
    check([[neutral description]
        containsString:@"kind: neutral"]);
    check(masculine != neutral);
    [_term init];
    check([_term languageIdentifier] == nil);
    check([_term pronouns] == nil);
    check([[_term description]
        containsString:@"kind: none"]);
    check([_term isEqual:_term]);
    check([[_term description] length] > 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateTermOfAddressAppDelegate : NSObject {
    UIWindow *_window;
    GateTermOfAddressViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateTermOfAddressAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateTermOfAddressViewController alloc] init];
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
                [GateTermOfAddressAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
