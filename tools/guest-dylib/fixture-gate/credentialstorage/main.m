// App-gate fixture: NSURLCredentialStorage
// edges. Credentials and defaults held as real
// values keyed by protection space equality and
// credential user; nil default clears; remove
// drops the credential; plain init empty.
// Invalid input raises on the host, proven in
// foundation unit test. Labels plus swatch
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

@interface GateCredentialStorageViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLProtectionSpace *_space;
    NSURLCredential *_credential;
    NSURLCredentialStorage *_storage;
    NSURLCredentialStorage *_copy;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateCredentialStorageViewController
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
    [title setText:@"NSURLCredentialStorage"];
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

    _space = [[NSURLProtectionSpace alloc]
        initWithHost:@"example.com" port:443
        protocol:NSURLProtectionSpaceHTTPS
        realm:nil
        authenticationMethod:
            NSURLAuthenticationMethodHTTPBasic];
    _credential = [[NSURLCredential alloc]
        initWithUser:@"gate-user" password:nil
        persistence:NSURLCredentialPersistenceForSession];
    _storage = [[NSURLCredentialStorage alloc] init];
    check(_storage != nil);
    check([_storage isKindOfClass:
        [NSURLCredentialStorage class]]);
    check([[_storage credentialsForProtectionSpace:_space]
        count] == 0);
    check([_storage defaultCredentialForProtectionSpace:
        _space] == nil);
    check([[_storage allCredentials] count] == 0);
    NSURLCredentialStorage *shared =
        [NSURLCredentialStorage sharedCredentialStorage];
    check(shared != nil);
    check([shared isKindOfClass:
        [NSURLCredentialStorage class]]);
    check(shared == [NSURLCredentialStorage
        sharedCredentialStorage]);

    [_stateLabel setText:gateLabel(@"CredentialStorage Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_storage setCredential:_credential
        forProtectionSpace:_space];
    [_storage setDefaultCredential:_credential
        forProtectionSpace:_space];
    NSDictionary *held = [_storage
        credentialsForProtectionSpace:_space];
    check([held count] == 1);
    check([held objectForKey:@"gate-user"] == _credential);
    check([_storage defaultCredentialForProtectionSpace:
        _space] == _credential);
    check([[_storage allCredentials] count] == 1);
    _copy = [_storage copy];
    check(_copy != nil);
    check(_copy != _storage);
    check([_storage isEqual:_copy]);
    check([_storage hash] == [_copy hash]);
    check(![_storage isEqual:nil]);
    check([[_storage description]
        containsString:@"NSURLCredentialStorage"]);
    check([[_storage description]
        containsString:@"credentials: 1"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil default clears; remove with nil options
    // drops the credential.
    [_storage setDefaultCredential:nil
        forProtectionSpace:_space];
    check([_storage defaultCredentialForProtectionSpace:
        _space] == nil);
    [_storage removeCredential:_credential
        forProtectionSpace:_space options:nil];
    check([[_storage credentialsForProtectionSpace:_space]
        count] == 0);
    check([[_storage allCredentials] count] == 0);
    check(![_storage isEqual:_copy]);
    // Two-argument remove drops it too.
    [_storage setCredential:_credential
        forProtectionSpace:_space];
    check([[_storage credentialsForProtectionSpace:_space]
        count] == 1);
    [_storage removeCredential:_credential
        forProtectionSpace:_space];
    check([[_storage credentialsForProtectionSpace:_space]
        count] == 0);
    // Emptied storage equals a plain empty one.
    NSURLCredentialStorage *plain =
        [[NSURLCredentialStorage alloc] init];
    check([_storage isEqual:plain]);
    check([_storage hash] == [plain hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateCredentialStorageAppDelegate : NSObject {
    UIWindow *_window;
    GateCredentialStorageViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCredentialStorageAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCredentialStorageViewController alloc] init];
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
                [GateCredentialStorageAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
