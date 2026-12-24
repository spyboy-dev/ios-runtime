// App-gate fixture:
// NSPurgeableData edges.
// Real bytes with access
// count and discarded flag;
// discard drops bytes only
// at zero access. Labels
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


@interface GatePurgeableDataViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSPurgeableData *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GatePurgeableDataViewController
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
    [title setText:@"PurgeableData"];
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

    // initWithLength: starts
    // accessed at count one.
    _subject =
        [[NSPurgeableData alloc] initWithLength:4];
    check(_subject != nil);
    check([_subject length] == 4);
    check(![_subject isContentDiscarded]);
    check([[_subject description]
        containsString:@"accessCount: 1"]);

    [_stateLabel setText:
        gateLabel(@"PurgeableData Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Append real bytes while
    // accessed; discard while
    // accessed does nothing.
    NSData *extra =
        [NSData dataWithBytes:"\x01\x02" length:2];
    [_subject appendData:extra];
    check([_subject length] == 6);
    [_subject discardContentIfPossible];
    check(![_subject isContentDiscarded]);
    check([_subject length] == 6);
    check([_subject beginContentAccess]);
    check([[_subject description]
        containsString:@"accessCount: 2"]);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Balance access to zero,
    // then discard drops the
    // bytes and begin answers NO.
    [_subject endContentAccess];
    [_subject endContentAccess];
    [_subject discardContentIfPossible];
    check([_subject isContentDiscarded]);
    check([[_subject description]
        containsString:@"length: 0"]);
    check([[_subject description]
        containsString:@"discarded: true"]);
    check(![_subject beginContentAccess]);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GatePurgeableDataAppDelegate : NSObject {
    UIWindow *_window;
    GatePurgeableDataViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GatePurgeableDataAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GatePurgeableDataViewController alloc] init];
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
                [GatePurgeableDataAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
