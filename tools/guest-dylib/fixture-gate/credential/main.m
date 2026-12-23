// App-gate fixture: NSURLCredential edges. User,
// password and persistence are held as real values;
// nil password is no password, empty password is a
// password, identity form holds certificates with
// identity nil (no SecIdentity model), plain init is
// empty user / no password / persistence None, and
// the password never appears in description.
// Invalid input raises on the host and is proven in
// the foundation unit test instead of here. Labels
// plus swatch pixels (red ready, green run, blue
// edges).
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

@interface GateCredentialViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLCredential *_cred;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateCredentialViewController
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
    [title setText:@"NSURLCredential"];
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

    _cred = [[NSURLCredential alloc]
        initWithUser:@"gate-user"
        password:@"gate-secret"
        persistence:NSURLCredentialPersistenceForSession];
    check(_cred != nil);
    check([_cred isKindOfClass:[NSURLCredential class]]);
    check([[_cred user] isEqualToString:@"gate-user"]);
    check([[_cred password] isEqualToString:@"gate-secret"]);
    check([_cred hasPassword]);
    check([_cred persistence] ==
        NSURLCredentialPersistenceForSession);
    check([_cred identity] == nil);
    check([[_cred certificates] count] == 0);

    [_stateLabel setText:gateLabel(@"Credential Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Copy distinct, equal, same hash; description
    // names class/user/persistence, never password.
    NSURLCredential *copy = [_cred copy];
    check(copy != nil);
    check(copy != _cred);
    check([_cred isEqual:copy]);
    check([_cred hash] == [copy hash]);
    check([[copy user] isEqualToString:@"gate-user"]);
    check([copy hasPassword]);
    check([copy persistence] == 1);
    check(![_cred isEqual:nil]);
    check([[_cred description]
        containsString:@"NSURLCredential"]);
    check([[_cred description]
        containsString:@"persistence: 1"]);
    check(![[_cred description]
        containsString:@"gate-secret"]);
    // Factory, nil password: no password held.
    NSURLCredential *bare = [NSURLCredential
        credentialWithUser:@"gate-user"
        password:nil
        persistence:NSURLCredentialPersistenceNone];
    check(bare != nil);
    check([[bare user] isEqualToString:@"gate-user"]);
    check(![bare hasPassword]);
    check([bare password] == nil);
    check([bare persistence] == 0);
    check(![_cred isEqual:bare]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Empty password is a password.
    NSURLCredential *blank = [NSURLCredential
        credentialWithUser:@"gate-user"
        password:@""
        persistence:NSURLCredentialPersistenceSynchronizable];
    check([blank hasPassword]);
    check([[blank password] length] == 0);
    check([blank persistence] == 3);
    // Identity form holds certificates in a fresh
    // array each call; identity nil, no password.
    NSArray *certs = [NSArray arrayWithObject:@"cert-placeholder"];
    NSURLCredential *ident = [NSURLCredential
        credentialWithIdentity:nil
        certificates:certs
        persistence:NSURLCredentialPersistencePermanent];
    check(ident != nil);
    check([[ident user] length] == 0);
    check(![ident hasPassword]);
    check([ident identity] == nil);
    check([[ident certificates] count] == 1);
    check([ident certificates] != [ident certificates]);
    check([ident persistence] == 2);
    // Plain init and trust form: empty user, no
    // password, persistence None, equal to each other.
    NSURLCredential *plain = [[NSURLCredential alloc] init];
    check(plain != nil);
    check([[plain user] length] == 0);
    check(![plain hasPassword]);
    check([plain password] == nil);
    check([plain persistence] == 0);
    NSURLCredential *trust =
        [NSURLCredential credentialForTrust:nil];
    check(trust != nil);
    check([plain isEqual:trust]);
    check(![plain isEqual:_cred]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateCredentialAppDelegate : NSObject {
    UIWindow *_window;
    GateCredentialViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCredentialAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCredentialViewController alloc] init];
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
                [GateCredentialAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
