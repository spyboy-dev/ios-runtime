// App-gate fixture: NSMetadataQuery edges.
// Query state in this guest process only: properties
// round-trip and starting posts the gathering
// notifications, but there is no Spotlight index or
// metadata daemon here and none is faked, so results
// stay empty and enumeration never calls its block. Labels plus swatch pixels (red ready, green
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

@interface GateMetadataQueryViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSMetadataQuery *_query;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateMetadataQueryViewController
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
    [title setText:@"NSMetadataQuery"];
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

    _query = [[NSMetadataQuery alloc] init];
    check([_query isKindOfClass:[NSMetadataQuery class]]);
    check([_query isKindOfClass:[NSObject class]]);
    check([_query predicate] == nil);
    check([_query searchScopes] == nil);
    check(![_query isStarted]);
    check(![_query isGathering]);
    check([_query notificationBatchingInterval] == 1.0);
    [_query setSearchScopes:@[@"NSMetadataQueryUserHomeScope"]];
    check([[_query searchScopes] count] == 1);
    check([[[_query searchScopes] objectAtIndex:0]
        isEqualToString:@"NSMetadataQueryUserHomeScope"]);
    [_query setDelegate:self];
    check([_query delegate] == self);
    [_query setOperationQueue:[NSOperationQueue mainQueue]];
    check([_query operationQueue] == [NSOperationQueue mainQueue]);
    [_query setNotificationBatchingInterval:2.5];
    check([_query notificationBatchingInterval] == 2.5);
    [_query disableUpdates];
    [_query enableUpdates];

    [_stateLabel setText:gateLabel(@"Query Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // No Spotlight index here: gathering finishes with
    // no results, never faked ones.
    check([_query startQuery]);
    check([_query isStarted]);
    check(![_query isGathering]);
    check(![_query startQuery]);
    check([_query resultCount] == 0);
    check([[_query results] count] == 0);
    check([[_query groupedResults] count] == 0);
    check([[_query valueLists] count] == 0);
    check([_query indexOfResult:@"x"] == NSNotFound);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Enumeration never calls its block (no results);
    // stop then restart works; clearing scopes sticks.
    g_flag = NO;
    [_query enumerateResultsUsingBlock:
        ^(id result, NSUInteger index, BOOL *stop) {
            g_flag = YES;
        }];
    check(!g_flag);
    [_query stopQuery];
    check([_query isStopped]);
    check(![_query isStarted]);
    check([_query startQuery]);
    [_query setSearchScopes:nil];
    check([_query searchScopes] == nil);
    [_query setDelegate:nil];
    check([_query delegate] == nil);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateMetadataQueryAppDelegate : NSObject {
    UIWindow *_window;
    GateMetadataQueryViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateMetadataQueryAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateMetadataQueryViewController alloc] init];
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
                [GateMetadataQueryAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
