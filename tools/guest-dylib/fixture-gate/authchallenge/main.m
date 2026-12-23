// App-gate fixture: NSURLAuthenticationChallenge
// edges. ProtectionSpace, proposedCredential,
// previousFailureCount, failureResponse and error
// held as real values; nil credential, response
// and error held as none; sender not retained and
// sender answers a fresh object; plain init nils
// and zero failures. Invalid input raises on the
// host, proven in foundation unit test. Labels
// plus swatch (red/green/blue).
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

@interface GateAuthChallengeViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLProtectionSpace *_space;
    NSURLCredential *_credential;
    NSHTTPURLResponse *_response;
    NSError *_error;
    NSURLAuthenticationChallenge *_challenge;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateAuthChallengeViewController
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
    [title setText:@"NSURLAuthenticationChallenge"];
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
        realm:nil
        authenticationMethod:
            NSURLAuthenticationMethodHTTPBasic];
    _credential = [[NSURLCredential alloc]
        initWithUser:@"gate-user" password:nil
        persistence:NSURLCredentialPersistenceForSession];
    NSURL *url = [NSURL URLWithString:
        @"https://example.com/private"];
    _response = [[NSHTTPURLResponse alloc]
        initWithURL:url statusCode:401
        HTTPVersion:@"HTTP/1.1" headerFields:nil];
    _error = [NSError errorWithDomain:@"GateDomain"
        code:401 userInfo:[NSDictionary
            dictionaryWithObject:@"Unauthorized"
            forKey:@"NSLocalizedDescription"]];
    _challenge = [[NSURLAuthenticationChallenge alloc]
        initWithProtectionSpace:_space
        proposedCredential:_credential
        previousFailureCount:2
        failureResponse:_response
        error:_error sender:nil];
    check(_challenge != nil);
    check([_challenge isKindOfClass:
        [NSURLAuthenticationChallenge class]]);
    check([_challenge protectionSpace] == _space);
    check([_challenge proposedCredential] == _credential);
    check([_challenge previousFailureCount] == 2);
    check([_challenge failureResponse] == _response);
    check([_challenge error] == _error);
    check([_challenge sender] != nil);
    check([_challenge sender] != _challenge);

    [_stateLabel setText:gateLabel(@"AuthChallenge Ready")];
}

- (void)runTapped:(UIButton *)sender {
    NSURLAuthenticationChallenge *copy = [_challenge copy];
    check(copy != nil);
    check(copy != _challenge);
    check([_challenge isEqual:copy]);
    check([_challenge hash] == [copy hash]);
    check([copy protectionSpace] == _space);
    check([copy previousFailureCount] == 2);
    check(![_challenge isEqual:nil]);
    check([[_challenge description]
        containsString:@"NSURLAuthenticationChallenge"]);
    check([[_challenge description]
        containsString:@"previousFailureCount: 2"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil credential, response and error held as
    // none; zero failures.
    NSURLAuthenticationChallenge *bare =
        [[NSURLAuthenticationChallenge alloc]
        initWithProtectionSpace:_space
        proposedCredential:nil
        previousFailureCount:0
        failureResponse:nil error:nil sender:nil];
    check(bare != nil);
    check([bare protectionSpace] == _space);
    check([bare proposedCredential] == nil);
    check([bare previousFailureCount] == 0);
    check([bare failureResponse] == nil);
    check([bare error] == nil);
    check(![_challenge isEqual:bare]);
    // Plain init: nils and zero failures.
    NSURLAuthenticationChallenge *plain =
        [[NSURLAuthenticationChallenge alloc] init];
    check(plain != nil);
    check([plain protectionSpace] == nil);
    check([plain proposedCredential] == nil);
    check([plain previousFailureCount] == 0);
    check([plain failureResponse] == nil);
    check([plain error] == nil);
    check(![plain isEqual:_challenge]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateAuthChallengeAppDelegate : NSObject {
    UIWindow *_window;
    GateAuthChallengeViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAuthChallengeAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateAuthChallengeViewController alloc] init];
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
                [GateAuthChallengeAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
