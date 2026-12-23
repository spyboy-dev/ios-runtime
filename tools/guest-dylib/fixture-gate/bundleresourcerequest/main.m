// App-gate fixture:
// NSBundleResourceRequest edges.
// Tags, bundle, loading priority, accessing
// state and progress held as real values
// in-process; no on-demand pack download,
// so begin only moves accessing state.
// Invalid values raise in the foundation
// unit test; the guest reaches valid values
// only. Labels plus swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
@interface NSSet : NSObject
+ (NSSet *)setWithObjects:(id)firstObject, ...;
- (NSUInteger)count;
- (BOOL)containsObject:(id)object;
@end
@interface NSBundle : NSObject
+ (NSBundle *)mainBundle;
@end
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

@interface GateBundleResourceRequestViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSBundleResourceRequest *_request;
    NSBundleResourceRequest *_other;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateBundleResourceRequestViewController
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
    [title setText:@"BundleResourceRequest"];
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

    // Plain init holds no tags, priority 0.5,
    // not accessing, main bundle fallback.
    _request = [[NSBundleResourceRequest alloc] init];
    check(_request != nil);
    check([_request isKindOfClass:
        [NSBundleResourceRequest class]]);
    check([[_request tags] count] == 0);
    check([_request loadingPriority] > 0.49);
    check([_request loadingPriority] < 0.51);
    check([_request bundle] != nil);
    check([[_request description]
        containsString:@"NSBundleResourceRequest"]);
    check([[_request description]
        containsString:@"tags: []"]);
    check([[_request description]
        containsString:@"accessing: false"]);
    check([[_request description]
        containsString:@"bundle: none"]);

    [_stateLabel setText:gateLabel(@"BundleResourceRequest Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Tags init holds real deduplicated tags.
    NSSet *tags = [NSSet setWithObjects:
        @"level1", @"level1", @"music", nil];
    _other = [[NSBundleResourceRequest alloc]
        initWithTags:tags];
    check(_other != nil);
    check([[_other tags] count] == 2);
    check([[_other tags] containsObject:@"level1"]);
    check([[_other tags] containsObject:@"music"]);
    check([[_other description]
        containsString:@"tags: [level1, music]"]);
    // Priority is a real held value.
    [_other setLoadingPriority:0.9];
    check([_other loadingPriority] > 0.89);
    check([_other loadingPriority] < 0.91);
    // Accessing state moves, progress is held,
    // end clears accessing.
    [_other beginAccessingResourcesWithCompletionHandler:nil];
    check([[_other description]
        containsString:@"accessing: true"]);
    check([_other progress] != nil);
    check([_other progress] == [_other progress]);
    [_other endAccessingResources];
    check([[_other description]
        containsString:@"accessing: false"]);
    check([_request isEqual:_request]);
    check(![_request isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Bundle init holds the real bundle.
    NSBundle *bundle = [NSBundle mainBundle];
    check(bundle != nil);
    NSSet *tags = [NSSet setWithObjects:@"level1", nil];
    NSBundleResourceRequest *bundled =
        [[NSBundleResourceRequest alloc]
            initWithTags:tags bundle:bundle];
    check(bundled != nil);
    check([bundled bundle] == bundle);
    check([[bundled description]
        containsString:@"bundle: set"]);
    // Conditionally-begin moves accessing too.
    [bundled
        conditionallyBeginAccessingResourcesWithCompletionHandler:nil];
    check([[bundled description]
        containsString:@"accessing: true"]);
    [bundled endAccessingResources];
    check([[bundled description]
        containsString:@"accessing: false"]);
    // A second request is not equal and
    // hashes differently.
    check(![_request isEqual:_other]);
    check([_request hash] != [_other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateBundleResourceRequestAppDelegate : NSObject {
    UIWindow *_window;
    GateBundleResourceRequestViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateBundleResourceRequestAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateBundleResourceRequestViewController alloc] init];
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
                [GateBundleResourceRequestAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
