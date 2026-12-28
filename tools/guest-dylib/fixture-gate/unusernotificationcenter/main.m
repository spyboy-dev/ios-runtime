// App-gate fixture:
// unusernotificationcenter edges.
// Values held real; nothing
// shown, run or faked.
// Labels plus swatch
// (red/green/blue).
#import "GuestUIKit.h"
#import "GuestUserNotifications.h"
@interface NSDateComponents : NSObject
- (void)setHour:(NSInteger)hour;
- (NSInteger)hour;
- (void)setMinute:(NSInteger)minute;
- (NSInteger)minute;
@end


@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSSet : NSObject
+ (NSSet *)setWithObjects:(id)firstObject, ...;
- (NSUInteger)count;
- (BOOL)containsObject:(id)object;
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

static BOOL doubleEq(double a, double b) {
    double d = a - b;
    if (d < 0) d = -d;
    return d < 0.001;
}



@interface GateViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UNUserNotificationCenter *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateViewController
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
    [title setText:@"UserNotificationCenter"];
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
    _subject =
        [UNUserNotificationCenter currentNotificationCenter];
    check(_subject != nil);
    check(_subject ==
        [UNUserNotificationCenter currentNotificationCenter]);
    check([_subject delegate] == nil);
    check([_subject supportsContentExtensions] == NO);
    check([_subject badgeCount] == 0);
    [_stateLabel setText:gateLabel(@"UserNotificationCenter Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setDelegate:self];
    check([_subject delegate] == self);
    static BOOL badgeDone; badgeDone = NO;
    [_subject setBadgeCount:3
        withCompletionHandler:^(id error) {
            badgeDone = (error == nil);
        }];
    check(badgeDone);
    check([_subject badgeCount] == 3);
    static BOOL granted; granted = YES;
    [_subject requestAuthorizationWithOptions:7
        completionHandler:^(BOOL g, id error) {
            granted = g;
            check(error == nil);
        }];
    check(granted == NO);
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    UNUserNotificationCenter *fresh =
        [[UNUserNotificationCenter alloc] init];
    check([fresh delegate] == nil);
    check([fresh notificationCategories] == nil);
    check([fresh badgeCount] == 0);
    static NSInteger pending; pending = -1;
    [fresh getPendingNotificationRequestsWithCompletionHandler:
        ^(NSArray *requests) {
            pending = (NSInteger)[requests count];
        }];
    check(pending == 0);
    static NSInteger delivered; delivered = -1;
    [fresh getDeliveredNotificationsWithCompletionHandler:
        ^(NSArray *notifications) {
            delivered = (NSInteger)[notifications count];
        }];
    check(delivered == 0);
    static NSInteger auth; auth = -1;
    [fresh getNotificationSettingsWithCompletionHandler:
        ^(UNNotificationSettings *settings) {
            auth = [settings authorizationStatus];
        }];
    check(auth == 0);
    [fresh removeAllPendingNotificationRequests];
    [fresh removeAllDeliveredNotifications];
    UNUserNotificationCenter *coded =
        [[UNUserNotificationCenter alloc] initWithCoder:nil];
    check(coded != nil && [coded badgeCount] == 0);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}

@end

@interface GateAppDelegate : NSObject {
    UIWindow *_window;
    GateViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateViewController alloc] init];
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
                [GateAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
