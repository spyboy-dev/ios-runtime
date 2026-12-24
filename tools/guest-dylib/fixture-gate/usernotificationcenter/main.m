// App-gate fixture:
// NSUserNotificationCenter
// edges. Delegate and
// scheduled and delivered
// lists real in-process, no
// notification daemon faked:
// scheduling records, deliver
// marks presented. Invalid
// values raise in the
// foundation unit test; the
// guest reaches valid values
// only. Labels plus swatch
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


@interface GateUserNotificationCenterViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSUserNotificationCenter *_center;
    NSUserNotification *_note;
    NSUserNotification *_other;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateUserNotificationCenterViewController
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

    // Default center shared,
    // delegate nil, lists empty.
    _center = [NSUserNotificationCenter
        defaultUserNotificationCenter];
    check(_center != nil);
    check([NSUserNotificationCenter
        defaultUserNotificationCenter] == _center);
    check([_center delegate] == nil);
    check([[_center scheduledNotifications] count] == 0);
    check([[_center deliveredNotifications] count] == 0);
    _note = [[NSUserNotification alloc] init];
    [_note setTitle:@"Hello"];
    _other = [[NSUserNotification alloc] init];
    [_other setTitle:@"Later"];

    [_stateLabel setText:
        gateLabel(@"UserNotificationCenter Ready")];
}

- (void)runTapped:(UIButton *)sender {

    // Delegate round-trips.
    // Schedule records both and
    // dedupes; deliver moves one
    // to delivered, presented.
    [_center setDelegate:_note];
    check([_center delegate] == _note);
    [_center scheduleNotification:_note];
    [_center scheduleNotification:_note];
    [_center scheduleNotification:_other];
    check([[_center scheduledNotifications] count] == 2);
    check([[_center scheduledNotifications]
        objectAtIndex:0] == _note);
    check(![_note isPresented]);
    [_center deliverNotification:_note];
    check([[_center scheduledNotifications] count] == 1);
    check([[_center deliveredNotifications] count] == 1);
    check([[_center deliveredNotifications]
        objectAtIndex:0] == _note);
    check([_note isPresented]);
    check([_note actualDeliveryDate] != nil);
    check([[_center description]
        containsString:@"delivered: 1"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {

    // Remove delivered clears
    // presented; remove scheduled;
    // remove all; delegate nil.
    [_center deliverNotification:_other];
    check([[_center deliveredNotifications] count] == 2);
    [_center removeDeliveredNotification:_note];
    check([[_center deliveredNotifications] count] == 1);
    check(![_note isPresented]);
    check([_note actualDeliveryDate] == nil);
    [_center scheduleNotification:_note];
    check([[_center scheduledNotifications] count] == 1);
    [_center removeScheduledNotification:_note];
    check([[_center scheduledNotifications] count] == 0);
    [_center removeAllDeliveredNotifications];
    check([[_center deliveredNotifications] count] == 0);
    check(![_other isPresented]);
    [_center setDelegate:nil];
    check([_center delegate] == nil);
    check([_center isEqual:_center]);
    check([[_center description] length] > 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateUserNotificationCenterAppDelegate : NSObject {
    UIWindow *_window;
    GateUserNotificationCenterViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateUserNotificationCenterAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateUserNotificationCenterViewController alloc] init];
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
                [GateUserNotificationCenterAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
