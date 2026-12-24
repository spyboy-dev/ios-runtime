// App-gate fixture: NSUserNotification edges.
// Writable fields held as real
// values, delivery facts stay
// undelivered, no daemon faked.
// Invalid values raise in the
// foundation unit test; the
// guest reaches valid values
// only.
// Labels plus swatch
// (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSDateComponents : NSObject
@end
@interface NSTimeZone (GateUserNotification)
+ (NSTimeZone *)localTimeZone;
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

@interface GateUserNotificationViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSUserNotification *_note;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateUserNotificationViewController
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
    [title setText:@"UserNotification"];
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

    // Defaults: fields nil,
    // action button on, reply
    // off, undelivered.
    _note = [[NSUserNotification alloc] init];
    check(_note != nil);
    check([_note identifier] == nil);
    check([_note title] == nil);
    check([_note subtitle] == nil);
    check([_note informativeText] == nil);
    check([_note contentImage] == nil);
    check([_note soundName] == nil);
    check([_note deliveryDate] == nil);
    check([_note actualDeliveryDate] == nil);
    check([_note userInfo] == nil);
    check([_note response] == nil);
    check([_note additionalActions] == nil);
    check([_note additionalActivationAction] == nil);
    check([_note hasActionButton]);
    check(![_note hasReplyButton]);
    check(![_note isPresented]);
    check(![_note isRemote]);
    check([_note activationType] == 0);

    [_stateLabel setText:
        gateLabel(@"UserNotification Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Writable fields round-trip.
    [_note setIdentifier:@"note-1"];
    [_note setTitle:@"Hello"];
    [_note setSubtitle:@"Sub"];
    [_note setInformativeText:@"Body text"];
    [_note setSoundName:@"Glass"];
    [_note setActionButtonTitle:@"Open"];
    [_note setOtherButtonTitle:@"Later"];
    [_note setResponsePlaceholder:@"Reply here"];
    check([[_note identifier]
        isEqualToString:@"note-1"]);
    check([[_note title] isEqualToString:@"Hello"]);
    check([[_note subtitle] isEqualToString:@"Sub"]);
    check([[_note informativeText]
        isEqualToString:@"Body text"]);
    check([[_note soundName]
        isEqualToString:@"Glass"]);
    check([[_note actionButtonTitle]
        isEqualToString:@"Open"]);
    check([[_note otherButtonTitle]
        isEqualToString:@"Later"]);
    check([[_note responsePlaceholder]
        isEqualToString:@"Reply here"]);
    NSDate *date = [NSDate
        dateWithTimeIntervalSince1970:1000];
    [_note setDeliveryDate:date];
    check([_note deliveryDate] == date);
    NSDateComponents *repeat =
        [[NSDateComponents alloc] init];
    [_note setDeliveryRepeatInterval:repeat];
    check([_note deliveryRepeatInterval] == repeat);
    NSTimeZone *zone =
        [NSTimeZone localTimeZone];
    [_note setDeliveryTimeZone:zone];
    check([_note deliveryTimeZone] == zone);
    NSDictionary *info = [NSDictionary
        dictionaryWithObject:@"v" forKey:@"k"];
    [_note setUserInfo:info];
    check([_note userInfo] == info);
    NSArray *actions =
        [NSArray arrayWithObject:_note];
    [_note setAdditionalActions:actions];
    check([_note additionalActions] == actions);
    [_note setHasActionButton:NO];
    [_note setHasReplyButton:YES];
    check(![_note hasActionButton]);
    check([_note hasReplyButton]);
    check([[_note description]
        containsString:@"title: Hello"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Copy holds the same fields,
    // identity equality, nil
    // clears, re-init defaults.
    NSUserNotification *copy = [_note copy];
    check(copy != nil && copy != _note);
    check([[copy title] isEqualToString:@"Hello"]);
    check([_note isEqual:_note]);
    check(![_note isEqual:copy]);
    [_note setTitle:nil];
    check([_note title] == nil);
    [_note setContentImage:nil];
    check([_note contentImage] == nil);
    [_note init];
    check([_note identifier] == nil);
    check([_note hasActionButton]);
    check(![_note hasReplyButton]);
    check([_note activationType] == 0);
    check([[_note description] length] > 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateUserNotificationAppDelegate : NSObject {
    UIWindow *_window;
    GateUserNotificationViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateUserNotificationAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateUserNotificationViewController alloc] init];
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
                [GateUserNotificationAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
