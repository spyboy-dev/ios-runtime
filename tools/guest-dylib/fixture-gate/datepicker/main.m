// App-gate fixture: DatePicker. A booking screen picks a
// day with UIDatePicker in date mode, bounded two days
// either side of the initial date. The gate taps the wheel
// below center to step forward (twice to the maximum, once
// more against the clamp), resets programmatically, then
// taps above center to step back; the label follows the
// valueChanged handler each time.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

// 2026-01-15 12:00 UTC; bounds are two days either side.
static const NSTimeInterval kInitial = 1768478400.0;
static const NSTimeInterval kDay = 86400.0;

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

// Civil date from days since 1970 (Howard Hinnant's
// algorithm), so the label reads like a real booking app
// without depending on NSDateFormatter.
static void civilFromDays(long z, long *year, long *month, long *day) {
    z += 719468;
    long era = (z >= 0 ? z : z - 146096) / 146097;
    long doe = z - era * 146097;
    long yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    long y = yoe + era * 400;
    long doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    long mp = (5 * doy + 2) / 153;
    *day = doy - (153 * mp + 2) / 5 + 1;
    *month = mp + (mp < 10 ? 3 : -9);
    *year = y + (*month <= 2 ? 1 : 0);
}

static NSString *labelForInterval(NSTimeInterval interval) {
    long days = (long)(interval / kDay);
    long year, month, day;
    civilFromDays(days, &year, &month, &day);
    return [NSString stringWithFormat:@"Date: %04ld-%02ld-%02ld",
                                      year, month, day];
}

@interface GateDatePickerViewController : UIViewController {
    UIDatePicker *_picker;
    UILabel *_dateLabel;
    NSInteger _changes;
}
- (void)dateChanged:(UIDatePicker *)sender;
- (void)reset:(UIButton *)sender;
@end

@implementation GateDatePickerViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Book a day"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _dateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 140, 350, 30)];
    [_dateLabel setFont:[UIFont systemFontOfSize:18]];
    [_dateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_dateLabel];

    _picker = [[UIDatePicker alloc] initWithFrame:CGRectMake(20, 260, 350, 216)];
    check([_picker datePickerMode] == UIDatePickerModeDateAndTime);
    [_picker setDatePickerMode:UIDatePickerModeDate];
    check([_picker datePickerMode] == UIDatePickerModeDate);
    [_picker setPreferredDatePickerStyle:UIDatePickerStyleWheels];
    check([_picker preferredDatePickerStyle] == UIDatePickerStyleWheels);
    check([_picker datePickerStyle] == UIDatePickerStyleWheels);
    [_picker setMinimumDate:
        [NSDate dateWithTimeIntervalSince1970:kInitial - 2 * kDay]];
    [_picker setMaximumDate:
        [NSDate dateWithTimeIntervalSince1970:kInitial + 2 * kDay]];
    check([[_picker minimumDate] timeIntervalSince1970] ==
          kInitial - 2 * kDay);
    check([[_picker maximumDate] timeIntervalSince1970] ==
          kInitial + 2 * kDay);
    [_picker setMinuteInterval:15];
    check([_picker minuteInterval] == 15);
    [_picker setMinuteInterval:7];
    check([_picker minuteInterval] == 15);
    [_picker setCountDownDuration:3600];
    check([_picker countDownDuration] == 3600);
    check([_picker calendar] != nil);
    check([_picker locale] != nil);
    check([_picker timeZone] != nil);
    NSLocale *locale = [_picker locale];
    [_picker setLocale:locale];
    check([_picker locale] == locale);

    [_picker addTarget:self action:@selector(dateChanged:)
        forControlEvents:UIControlEventValueChanged];
    [_picker setDate:[NSDate dateWithTimeIntervalSince1970:kInitial]];
    check([[_picker date] timeIntervalSince1970] == kInitial);
    // Programmatic setDate: never fires valueChanged, and
    // a date past the maximum clamps to the maximum.
    [_picker setDate:[NSDate dateWithTimeIntervalSince1970:
        kInitial + 30 * kDay] animated:YES];
    check([[_picker date] timeIntervalSince1970] == kInitial + 2 * kDay);
    [_picker setDate:[NSDate dateWithTimeIntervalSince1970:kInitial]];
    check(_changes == 0);
    [_dateLabel setText:labelForInterval(kInitial)];
    [view addSubview:_picker];

    UIButton *reset = [UIButton buttonWithType:UIButtonTypeSystem];
    [reset setFrame:CGRectMake(95, 520, 200, 50)];
    [reset setTitle:@"Reset" forState:UIControlStateNormal];
    [reset setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [reset setBackgroundColor:[UIColor systemBlueColor]];
    [reset addTarget:self action:@selector(reset:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:reset];
}
- (void)dateChanged:(UIDatePicker *)sender {
    _changes++;
    [_dateLabel setText:
        labelForInterval([[sender date] timeIntervalSince1970])];
}
- (void)reset:(UIButton *)sender {
    // Two wheel steps fired valueChanged; the third tap
    // against the maximum clamp must not have fired.
    if (_changes != 2) {
        [_dateLabel setText:
            [NSString stringWithFormat:@"Reset: bad %ld", (long)_changes]];
        return;
    }
    [_picker setDate:[NSDate dateWithTimeIntervalSince1970:kInitial]];
    [_dateLabel setText:labelForInterval(kInitial)];
}
@end

@interface GateDatePickerAppDelegate : NSObject {
    UIWindow *_window;
    GateDatePickerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDatePickerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDatePickerViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateDatePickerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
