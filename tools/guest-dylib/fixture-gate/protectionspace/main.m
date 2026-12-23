// App-gate fixture: NSURLProtectionSpace edges.
// Host, port, protocol or proxy type, realm and
// authenticationMethod held as real values; nil
// realm is no realm, proxy form protocol nil with
// isProxy, receivesCredentialSecurely only https,
// serverTrust nil, distinguishedNames fresh empty
// array, plain init empty values port 0. Invalid
// input raises on the host, proven in foundation
// unit test. Labels plus swatch (red/green/blue).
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

@interface GateProtectionSpaceViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLProtectionSpace *_space;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateProtectionSpaceViewController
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
    [title setText:@"NSURLProtectionSpace"];
    [title setFont:[UIFont boldSystemFontOfSize:24]];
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

    _space = [[NSURLProtectionSpace alloc]
        initWithHost:@"example.com" port:443
        protocol:NSURLProtectionSpaceHTTPS
        realm:@"gate-realm"
        authenticationMethod:
            NSURLAuthenticationMethodHTTPBasic];
    check(_space != nil);
    check([_space isKindOfClass:
        [NSURLProtectionSpace class]]);
    check([[_space host] isEqualToString:@"example.com"]);
    check([_space port] == 443);
    check([[_space protocol] isEqualToString:@"https"]);
    check([[_space realm] isEqualToString:@"gate-realm"]);
    check([[_space authenticationMethod] isEqualToString:
        @"NSURLAuthenticationMethodHTTPBasic"]);
    check(![_space isProxy]);
    check([_space proxyType] == nil);
    check([_space receivesCredentialSecurely]);
    check([_space serverTrust] == nil);
    check([[_space distinguishedNames] count] == 0);
    check([_space distinguishedNames] !=
        [_space distinguishedNames]);

    [_stateLabel setText:gateLabel(@"ProtectionSpace Ready")];
}

- (void)runTapped:(UIButton *)sender {
    NSURLProtectionSpace *copy = [_space copy];
    check(copy != nil);
    check(copy != _space);
    check([_space isEqual:copy]);
    check([_space hash] == [copy hash]);
    check([[copy host] isEqualToString:@"example.com"]);
    check([copy port] == 443);
    check(![_space isEqual:nil]);
    check([[_space description]
        containsString:@"NSURLProtectionSpace"]);
    check([[_space description]
        containsString:@"example.com"]);
    check([[_space description]
        containsString:@"port: 443"]);
    // Proxy form: protocol nil, proxyType held,
    // isProxy, nil realm, https proxy secure.
    NSURLProtectionSpace *proxy =
        [[NSURLProtectionSpace alloc]
        initWithProxyHost:@"example.com" port:8080
        type:NSURLProtectionSpaceHTTPSProxy realm:nil
        authenticationMethod:
            NSURLAuthenticationMethodHTTPBasic];
    check(proxy != nil);
    check([proxy isProxy]);
    check([proxy protocol] == nil);
    check([[proxy proxyType] isEqualToString:@"https"]);
    check([proxy realm] == nil);
    check([proxy receivesCredentialSecurely]);
    check(![_space isEqual:proxy]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // http direct space is not secure; nil realm.
    NSURLProtectionSpace *plainHttp =
        [[NSURLProtectionSpace alloc]
        initWithHost:@"example.com" port:80
        protocol:NSURLProtectionSpaceHTTP realm:nil
        authenticationMethod:
            NSURLAuthenticationMethodDefault];
    check(![plainHttp receivesCredentialSecurely]);
    check([plainHttp realm] == nil);
    check(![plainHttp isProxy]);
    // Plain init: empty host/protocol/method, port 0.
    NSURLProtectionSpace *plain =
        [[NSURLProtectionSpace alloc] init];
    check(plain != nil);
    check([[plain host] length] == 0);
    check([plain port] == 0);
    check([[plain protocol] length] == 0);
    check([plain realm] == nil);
    check([[plain authenticationMethod] length] == 0);
    check(![plain isProxy]);
    check([plain proxyType] == nil);
    check(![plain receivesCredentialSecurely]);
    check([plain serverTrust] == nil);
    check(![plain isEqual:_space]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateProtectionSpaceAppDelegate : NSObject {
    UIWindow *_window;
    GateProtectionSpaceViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateProtectionSpaceAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateProtectionSpaceViewController alloc] init];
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
                [GateProtectionSpaceAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
