// App-gate fixture: NSFileProviderManager edges.
// The domain registry lives in this guest process only:
// add, remove, and list are real registry operations,
// documentStorageURL is a real per-domain directory, and
// signaling an enumerator answers
// NSFileProviderErrorDomain server-unreachable (-1003)
// because no file-provider daemon exists here and none
// is faked. Labels plus swatch pixels (red ready, green
// run, blue edges). Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_fail_lines[8];
static BOOL g_flag;
static id g_item;
static id g_error;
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

@interface GateFileProviderViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSFileProviderDomain *_alpha;
    NSFileProviderDomain *_beta;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateFileProviderViewController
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
    [title setText:@"NSFileProviderManager"];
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

    _alpha = [[NSFileProviderDomain alloc]
        initWithIdentifier:@"com.example.alpha"
               displayName:@"Alpha"];
    _beta = [[NSFileProviderDomain alloc]
        initWithIdentifier:@"com.example.beta"
               displayName:@"Beta"
        pathRelativeToDocumentStorage:@"docs"];
    check([_alpha isKindOfClass:[NSFileProviderDomain class]]);
    check([_alpha isKindOfClass:[NSObject class]]);
    check([[_alpha identifier]
        isEqualToString:@"com.example.alpha"]);
    check([[_alpha displayName] isEqualToString:@"Alpha"]);
    check([_alpha pathRelativeToDocumentStorage] == nil);
    check([[_beta pathRelativeToDocumentStorage]
        isEqualToString:@"docs"]);
    NSFileProviderDomain *alphaAgain =
        [[NSFileProviderDomain alloc]
            initWithIdentifier:@"com.example.alpha"
                   displayName:@"Alpha Again"];
    check([_alpha isEqual:alphaAgain]);
    check([_alpha hash] == [alphaAgain hash]);
    check(![_alpha isEqual:_beta]);

    NSFileProviderManager *manager =
        [NSFileProviderManager defaultManager];
    check(manager == [NSFileProviderManager defaultManager]);
    check([manager isKindOfClass:[NSFileProviderManager class]]);
    check([manager domain] == nil);
    check([[[manager documentStorageURL] path]
        isEqualToString:@"/tmp/fileprovider/default"]);

    [_stateLabel setText:gateLabel(@"Provider Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Registry starts empty in this process.
    g_flag = NO;
    g_item = nil;
    g_error = nil;
    [NSFileProviderManager
        getDomainsWithCompletionHandler:
            ^(NSArray *domains, id error) {
                g_flag = YES;
                g_item = domains;
                g_error = error;
            }];
    check(g_flag);
    check(g_error == nil);
    check([g_item count] == 0);

    g_flag = NO;
    g_error = nil;
    [NSFileProviderManager addDomain:_alpha
        completionHandler:^(id error) {
            g_flag = YES;
            g_error = error;
        }];
    check(g_flag);
    check(g_error == nil);
    [NSFileProviderManager addDomain:_beta
        completionHandler:^(id error) { g_error = error; }];
    check(g_error == nil);

    g_item = nil;
    [NSFileProviderManager
        getDomainsWithCompletionHandler:
            ^(NSArray *domains, id error) {
                g_item = domains;
                g_error = error;
            }];
    check(g_error == nil);
    check([g_item count] == 2);
    check([g_item objectAtIndex:0] == _alpha);
    check([g_item objectAtIndex:1] == _beta);

    NSFileProviderManager *scoped =
        [NSFileProviderManager managerForDomain:_beta];
    check([scoped domain] == _beta);
    check([[[scoped documentStorageURL] path]
        isEqualToString:
            @"/tmp/fileprovider/com.example.beta/docs"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Signaling needs the daemon that is not here.
    NSFileProviderManager *scoped =
        [NSFileProviderManager managerForDomain:_alpha];
    g_flag = NO;
    g_error = nil;
    [scoped signalEnumeratorForContainerItemIdentifier:
            @"NSFileProviderRootContainerItemIdentifier"
        completionHandler:^(id error) {
            g_flag = YES;
            g_error = error;
        }];
    check(g_flag);
    check([[g_error domain]
        isEqualToString:@"NSFileProviderErrorDomain"]);
    check([g_error code] == -1003);

    // Re-adding an identifier replaces it in place.
    NSFileProviderDomain *alphaAgain =
        [[NSFileProviderDomain alloc]
            initWithIdentifier:@"com.example.alpha"
                   displayName:@"Alpha Again"];
    [NSFileProviderManager addDomain:alphaAgain
        completionHandler:^(id error) { g_error = error; }];
    check(g_error == nil);
    g_item = nil;
    [NSFileProviderManager
        getDomainsWithCompletionHandler:
            ^(NSArray *domains, id error) {
                g_item = domains;
                g_error = error;
            }];
    check([g_item count] == 2);
    check([g_item objectAtIndex:0] == alphaAgain);
    check([g_item objectAtIndex:1] == _beta);

    // Remove works once; removing again is noSuchItem.
    [NSFileProviderManager removeDomain:_beta
        completionHandler:^(id error) { g_error = error; }];
    check(g_error == nil);
    [NSFileProviderManager removeDomain:_beta
        completionHandler:^(id error) { g_error = error; }];
    check([[g_error domain]
        isEqualToString:@"NSFileProviderErrorDomain"]);
    check([g_error code] == -1000);
    g_item = nil;
    [NSFileProviderManager
        getDomainsWithCompletionHandler:
            ^(NSArray *domains, id error) {
                g_item = domains;
                g_error = error;
            }];
    check([g_item count] == 1);
    check([g_item objectAtIndex:0] == alphaAgain);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateFileProviderAppDelegate : NSObject {
    UIWindow *_window;
    GateFileProviderViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateFileProviderAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateFileProviderViewController alloc] init];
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
                [GateFileProviderAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
