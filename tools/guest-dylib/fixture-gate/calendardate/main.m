// App-gate fixture:
// NSCalendarDate edges.
// Reference-date seconds,
// calendar format and time zone
// held as real values in-process;
// components, adding, parsing
// and formatting computed for
// real in the held zone. Invalid
// values raise in the foundation
// unit test; the guest reaches
// valid values only. Labels plus
// swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSTimeZone (GateCalendarDate)
+ (NSTimeZone *)timeZoneWithName:(NSString *)name;
- (NSString *)name;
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

@interface GateCalendarDateViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSCalendarDate *_date;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateCalendarDateViewController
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
    [title setText:@"CalendarDate"];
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

    // Known wall time in UTC:
    // components and description
    // computed for real.
    NSTimeZone *utc =
        [NSTimeZone timeZoneWithName:@"UTC"];
    check(utc != nil);
    _date = [[NSCalendarDate alloc]
        initWithYear:2026 month:12 day:24
        hour:10 minute:30 second:15
        timeZone:utc];
    check(_date != nil);
    check([_date isKindOfClass:
        [NSCalendarDate class]]);
    check([_date isKindOfClass:[NSDate class]]);
    check([_date yearOfCommonEra] == 2026);
    check([_date monthOfYear] == 12);
    check([_date dayOfMonth] == 24);
    check([_date dayOfWeek] == 4);
    check([_date dayOfYear] == 358);
    check([_date hourOfDay] == 10);
    check([_date minuteOfHour] == 30);
    check([_date secondOfMinute] == 15);
    check([[_date description]
        isEqualToString:
            @"2026-12-24 10:30:15 +0000"]);
    check([[_date calendarFormat]
        isEqualToString:@"%Y-%m-%d %H:%M:%S %z"]);
    check([[[_date timeZone] name]
        isEqualToString:@"UTC"]);

    [_stateLabel setText:
        gateLabel(@"CalendarDate Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Formatting, parsing round
    // trip, adding and the
    // component difference.
    check([[_date descriptionWithCalendarFormat:
        @"%A %B %e %Y"]
        isEqualToString:
            @"Thursday December 24 2026"]);
    NSCalendarDate *parsed =
        [NSCalendarDate
            dateWithString:@"2026-12-24 10:30:15 +0000"
            calendarFormat:@"%Y-%m-%d %H:%M:%S %z"];
    check(parsed != nil);
    check([_date isEqual:parsed]);
    check([_date hash] == [parsed hash]);
    NSCalendarDate *later =
        [_date dateByAddingYears:1 months:2 days:3
            hours:4 minutes:5 seconds:6];
    check(later != nil);
    NSInteger years = -1, months = -1, days = -1;
    NSInteger hours = -1, minutes = -1, seconds = -1;
    [later years:&years months:&months days:&days
        hours:&hours minutes:&minutes
        seconds:&seconds sinceDate:_date];
    check(years == 1 && months == 2 && days == 3);
    check(hours == 4 && minutes == 5 && seconds == 6);
    [_date setCalendarFormat:@"%Y/%m/%d"];
    check([[_date description]
        isEqualToString:@"2026/12/24"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Failing parse answers nil
    // with old values staying;
    // month-end clamp; re-init
    // clears the held format.
    check([_date initWithString:@"junk"
        calendarFormat:@"%Y"] == nil);
    check([_date yearOfCommonEra] == 2026);
    NSTimeZone *utc =
        [NSTimeZone timeZoneWithName:@"UTC"];
    NSCalendarDate *jan31 =
        [NSCalendarDate dateWithYear:2027 month:1
            day:31 hour:0 minute:0 second:0
            timeZone:utc];
    NSCalendarDate *feb =
        [jan31 dateByAddingYears:0 months:1 days:0
            hours:0 minutes:0 seconds:0];
    check([feb monthOfYear] == 2);
    check([feb dayOfMonth] == 28);
    [_date init];
    check([[_date calendarFormat]
        isEqualToString:@"%Y-%m-%d %H:%M:%S %z"]);
    check([[_date description] length] > 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateCalendarDateAppDelegate : NSObject {
    UIWindow *_window;
    GateCalendarDateViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCalendarDateAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCalendarDateViewController alloc] init];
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
                [GateCalendarDateAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
