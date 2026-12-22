// App-gate fixture: Iso8601. The NSISO8601DateFormatter
// shape nearly every real app uses for API timestamps:
// default internet date-time in GMT, a set time zone
// shifting wall time with a signed offset suffix, option
// shapes (full date, basic, space, fractional, week),
// the class one-shot, copy independence, and strict
// option-matched parsing. Host checks exact labels plus
// swatch pixels (red ready, green zone, blue parse).
// Every instant is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSDate (GateIso8601)
+ (NSDate *)dateWithTimeIntervalSince1970:(NSTimeInterval)interval;
- (NSTimeInterval)timeIntervalSince1970;
@end

@interface NSTimeZone (GateIso8601)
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

// 2023-11-14 22:13:20 UTC, a Tuesday.
static const NSTimeInterval kEpoch = 1700000000.0;

@interface GateIso8601ViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSDate *_date;
    NSISO8601DateFormatter *_formatter;
}
- (void)zoneTapped:(UIButton *)sender;
- (void)parseTapped:(UIButton *)sender;
@end

@implementation GateIso8601ViewController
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
    [title setText:@"Iso8601"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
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

    [self buttonWithTitle:@"Zone" x:60
        action:@selector(zoneTapped:) inView:view];
    [self buttonWithTitle:@"Parse" x:220
        action:@selector(parseTapped:) inView:view];

    _date = [NSDate dateWithTimeIntervalSince1970:kEpoch];
    _formatter = [[NSISO8601DateFormatter alloc] init];

    // Defaults: internet date-time options, GMT zone,
    // Z suffix. Nil answers nil.
    check([_formatter formatOptions] ==
        NSISO8601DateFormatWithInternetDateTime);
    check([[[_formatter timeZone] name] isEqualToString:@"UTC"]);
    check([[_formatter stringFromDate:_date]
        isEqualToString:@"2023-11-14T22:13:20Z"]);
    check([_formatter stringFromDate:nil] == nil);
    check([_formatter dateFromString:nil] == nil);

    // Option shapes.
    [_formatter setFormatOptions:NSISO8601DateFormatWithFullDate];
    check([[_formatter stringFromDate:_date]
        isEqualToString:@"2023-11-14"]);
    [_formatter setFormatOptions:
        NSISO8601DateFormatWithInternetDateTime |
        NSISO8601DateFormatWithSpaceBetweenDateAndTime];
    check([[_formatter stringFromDate:_date]
        isEqualToString:@"2023-11-14 22:13:20Z"]);
    [_formatter setFormatOptions:0];
    check([[_formatter stringFromDate:_date] isEqualToString:@""]);
    [_formatter setFormatOptions:NSISO8601DateFormatWithWeekOfYear];
    check([[_formatter stringFromDate:_date]
        isEqualToString:@"2023-W46-2"]);
    [_formatter setFormatOptions:
        NSISO8601DateFormatWithInternetDateTime |
        NSISO8601DateFormatWithFractionalSeconds];
    NSDate *fractional = [NSDate
        dateWithTimeIntervalSince1970:kEpoch + 0.1234];
    check([[_formatter stringFromDate:fractional]
        isEqualToString:@"2023-11-14T22:13:20.123Z"]);
    NSDate *rounded = [NSDate
        dateWithTimeIntervalSince1970:kEpoch + 0.9999];
    check([[_formatter stringFromDate:rounded]
        isEqualToString:@"2023-11-14T22:13:21.000Z"]);
    [_formatter setFormatOptions:
        NSISO8601DateFormatWithInternetDateTime];

    [_stateLabel setText:gateLabel(@"Iso8601 Ready")];
}

- (void)zoneTapped:(UIButton *)sender {
    // A set zone shifts wall time and prints its offset;
    // nil resets to GMT.
    [_formatter setTimeZone:
        [NSTimeZone timeZoneWithName:@"Asia/Kolkata"]];
    check([[[_formatter timeZone] name]
        isEqualToString:@"Asia/Kolkata"]);
    check([[_formatter stringFromDate:_date]
        isEqualToString:@"2023-11-15T03:43:20+05:30"]);
    [_formatter setTimeZone:
        [NSTimeZone timeZoneWithName:@"Europe/Berlin"]];
    check([[_formatter stringFromDate:_date]
        isEqualToString:@"2023-11-14T23:13:20+01:00"]);
    [_formatter setTimeZone:
        [NSTimeZone timeZoneWithName:@"America/New_York"]];
    check([[_formatter stringFromDate:_date]
        isEqualToString:@"2023-11-14T17:13:20-05:00"]);

    // Basic form: no separators anywhere.
    [_formatter setTimeZone:
        [NSTimeZone timeZoneWithName:@"Asia/Kolkata"]];
    [_formatter setFormatOptions:
        NSISO8601DateFormatWithYear |
        NSISO8601DateFormatWithMonth |
        NSISO8601DateFormatWithDay |
        NSISO8601DateFormatWithTime |
        NSISO8601DateFormatWithTimeZone];
    check([[_formatter stringFromDate:_date]
        isEqualToString:@"20231115T034320+0530"]);

    // Class one-shot; nil zone is GMT.
    NSString *oneShot = [NSISO8601DateFormatter
        stringFromDate:_date
        timeZone:[NSTimeZone timeZoneWithName:@"Asia/Kolkata"]
        formatOptions:NSISO8601DateFormatWithInternetDateTime];
    check([oneShot isEqualToString:@"2023-11-15T03:43:20+05:30"]);
    NSString *oneShotGmt = [NSISO8601DateFormatter
        stringFromDate:_date timeZone:nil
        formatOptions:NSISO8601DateFormatWithFullDate];
    check([oneShotGmt isEqualToString:@"2023-11-14"]);

    // Copy is distinct and independent.
    NSISO8601DateFormatter *copy = [_formatter copy];
    check(copy != _formatter);
    [copy setFormatOptions:NSISO8601DateFormatWithFullDate];
    check([_formatter formatOptions] !=
        NSISO8601DateFormatWithFullDate);
    check([[copy stringFromDate:_date]
        isEqualToString:@"2023-11-15"]);

    [_formatter setTimeZone:nil];
    [_formatter setFormatOptions:
        NSISO8601DateFormatWithInternetDateTime];
    check([[_formatter stringFromDate:_date]
        isEqualToString:@"2023-11-14T22:13:20Z"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Zone Done")];
}

- (void)parseTapped:(UIButton *)sender {
    // Exact round-trips, offset forms included.
    NSDate *parsed = [_formatter
        dateFromString:@"2023-11-14T22:13:20Z"];
    check([parsed timeIntervalSince1970] == kEpoch);
    parsed = [_formatter
        dateFromString:@"2023-11-15T03:43:20+05:30"];
    check([parsed timeIntervalSince1970] == kEpoch);
    parsed = [_formatter
        dateFromString:@"2023-11-15T03:43:20+0530"];
    check([parsed timeIntervalSince1970] == kEpoch);

    // Strict shapes: fractional needs its option,
    // date-only needs no withTime, garbage is nil.
    check([_formatter
        dateFromString:@"2023-11-14T22:13:20.123Z"] == nil);
    check([_formatter dateFromString:@"2023-11-14"] == nil);
    check([_formatter dateFromString:@"not a date"] == nil);
    [_formatter setFormatOptions:
        NSISO8601DateFormatWithInternetDateTime |
        NSISO8601DateFormatWithFractionalSeconds];
    parsed = [_formatter
        dateFromString:@"2023-11-14T22:13:20.123Z"];
    check(parsed != nil);
    check([parsed timeIntervalSince1970] > kEpoch + 0.122);
    check([parsed timeIntervalSince1970] < kEpoch + 0.124);

    // Full-date formatter: date-only at zone midnight,
    // full date-time rejected.
    [_formatter setFormatOptions:NSISO8601DateFormatWithFullDate];
    parsed = [_formatter dateFromString:@"2023-11-14"];
    check([parsed timeIntervalSince1970] == 1699920000.0);
    check([_formatter
        dateFromString:@"2023-11-14T22:13:20Z"] == nil);
    [_formatter setTimeZone:
        [NSTimeZone timeZoneWithName:@"Asia/Kolkata"]];
    parsed = [_formatter dateFromString:@"2023-11-14"];
    check([parsed timeIntervalSince1970] == 1699920000.0 - 19800.0);

    // Zone-less reads as wall time in the formatter zone;
    // a suffix is rejected without withTimeZone.
    [_formatter setFormatOptions:
        NSISO8601DateFormatWithInternetDateTime &
        ~NSISO8601DateFormatWithTimeZone];
    parsed = [_formatter dateFromString:@"2023-11-15T03:43:20"];
    check([parsed timeIntervalSince1970] == kEpoch);
    check([_formatter
        dateFromString:@"2023-11-14T22:13:20Z"] == nil);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Parse Done")];
}
@end

@interface GateIso8601AppDelegate : NSObject {
    UIWindow *_window;
    GateIso8601ViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateIso8601AppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateIso8601ViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateIso8601AppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
