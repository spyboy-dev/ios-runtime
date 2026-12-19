// App-gate fixture: Date. The NSDate/NSDateFormatter/
// NSTimeZone/NSLocale shape nearly every real app uses for
// timestamps: a fixed epoch instant formatted in UTC and
// in Asia/Kolkata, parsed back, compared, shifted, and
// bounded by distantPast/distantFuture. NSDate and friends
// are host Foundation classes (see GuestUIKit.h); this
// fixture proves them end to end through guest dispatch,
// which no earlier gate did (gate-datepicker only carries
// a picker date, gate-timer only fire dates). Format
// switches to a named pattern, Parse reads a leap day
// back to its exact epoch. Host side checks the exact
// label plus swatch pixels (red fresh, green after
// Format, blue after Parse). Every instant is fixed, so
// labels are exact with no wall-clock waiting.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSDate (GateDate)
+ (NSDate *)dateWithTimeIntervalSinceReferenceDate:(NSTimeInterval)interval;
+ (NSDate *)dateWithTimeInterval:(NSTimeInterval)interval
                       sinceDate:(NSDate *)date;
+ (NSDate *)distantPast;
+ (NSDate *)distantFuture;
- (id)initWithTimeIntervalSince1970:(NSTimeInterval)interval;
- (NSTimeInterval)timeIntervalSinceReferenceDate;
- (NSTimeInterval)timeIntervalSinceDate:(NSDate *)date;
- (NSDate *)dateByAddingTimeInterval:(NSTimeInterval)interval;
- (NSDate *)earlierDate:(NSDate *)date;
- (NSDate *)laterDate:(NSDate *)date;
- (NSInteger)compare:(NSDate *)date;
- (BOOL)isEqualToDate:(NSDate *)date;
@end

@interface NSTimeZone (GateDate)
+ (NSTimeZone *)timeZoneWithName:(NSString *)name;
+ (NSTimeZone *)timeZoneForSecondsFromGMT:(NSInteger)seconds;
- (NSString *)name;
- (NSInteger)secondsFromGMT;
- (NSInteger)secondsFromGMTForDate:(NSDate *)date;
- (BOOL)isEqualToTimeZone:(NSTimeZone *)timeZone;
@end

@interface NSLocale (GateDate)
+ (NSLocale *)localeWithLocaleIdentifier:(NSString *)identifier;
- (NSString *)localeIdentifier;
- (NSString *)languageCode;
- (NSString *)countryCode;
@end

@interface NSDateFormatter : NSObject
- (NSString *)stringFromDate:(NSDate *)date;
- (NSDate *)dateFromString:(NSString *)string;
- (NSString *)dateFormat;
- (void)setDateFormat:(NSString *)format;
- (NSLocale *)locale;
- (void)setLocale:(NSLocale *)locale;
- (NSTimeZone *)timeZone;
- (void)setTimeZone:(NSTimeZone *)timeZone;
@end

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
#define check(condition) do { \
    if (!(condition)) { \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

// 2023-11-14 22:13:20 UTC, a Tuesday.
static const NSTimeInterval kEpoch = 1700000000.0;

@interface GateDateViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_formatButton;
    UIButton *_parseButton;
    NSDate *_date;
    NSDateFormatter *_formatter;
}
- (void)formatTapped:(UIButton *)sender;
- (void)parseTapped:(UIButton *)sender;
@end

@implementation GateDateViewController
- (UIButton *)buttonWithTitle:(NSString *)title x:(double)x
                       action:(SEL)action inView:(UIView *)view {
    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(x, 550, 80, 50)];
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

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Date"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _swatch = [[UIView alloc] initWithFrame:CGRectMake(20, 180, 350, 120)];
    [_swatch setBackgroundColor:[UIColor redColor]];
    [view addSubview:_swatch];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 330, 350, 40)];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];

    // NSDate arithmetic on a fixed instant.
    _date = [NSDate dateWithTimeIntervalSince1970:kEpoch];
    check(_date != nil);
    check([_date timeIntervalSince1970] == kEpoch);
    check([_date timeIntervalSinceReferenceDate] == kEpoch - 978307200.0);
    NSDate *same = [[NSDate alloc] initWithTimeIntervalSince1970:kEpoch];
    check([_date isEqualToDate:same]);
    check([_date compare:same] == 0);
    NSDate *hourLater = [_date dateByAddingTimeInterval:3600];
    check([hourLater timeIntervalSince1970] == kEpoch + 3600);
    check([hourLater timeIntervalSinceDate:_date] == 3600);
    check([_date timeIntervalSinceDate:hourLater] == -3600);
    check([_date compare:hourLater] == -1);
    check([hourLater compare:_date] == 1);
    check(![_date isEqualToDate:hourLater]);
    check([_date earlierDate:hourLater] == _date);
    check([_date laterDate:hourLater] == hourLater);
    NSDate *shifted = [NSDate dateWithTimeInterval:-60 sinceDate:_date];
    check([shifted timeIntervalSince1970] == kEpoch - 60);
    NSDate *reference =
        [NSDate dateWithTimeIntervalSinceReferenceDate:kEpoch - 978307200.0];
    check([reference isEqualToDate:_date]);
    check([[NSDate distantPast] compare:_date] == -1);
    check([[NSDate distantFuture] compare:_date] == 1);
    check([NSDate date] != nil);

    // NSTimeZone: named zones and fixed offsets.
    NSTimeZone *utc = [NSTimeZone timeZoneWithName:@"UTC"];
    check(utc != nil);
    check([[utc name] isEqualToString:@"UTC"]);
    check([utc secondsFromGMT] == 0);
    check([utc secondsFromGMTForDate:_date] == 0);
    NSTimeZone *kolkata = [NSTimeZone timeZoneWithName:@"Asia/Kolkata"];
    check(kolkata != nil);
    check([[kolkata name] isEqualToString:@"Asia/Kolkata"]);
    check([kolkata secondsFromGMT] == 19800);
    check([kolkata secondsFromGMTForDate:_date] == 19800);
    check(![utc isEqualToTimeZone:kolkata]);
    check([utc isEqualToTimeZone:[NSTimeZone timeZoneWithName:@"UTC"]]);
    check([NSTimeZone timeZoneWithName:@"No/SuchZone"] == nil);
    NSTimeZone *fixed = [NSTimeZone timeZoneForSecondsFromGMT:19800];
    check(fixed != nil);
    check([fixed secondsFromGMT] == 19800);

    // NSLocale round-trip.
    NSLocale *posix = [NSLocale localeWithLocaleIdentifier:@"en_US_POSIX"];
    check(posix != nil);
    check([[posix localeIdentifier] isEqualToString:@"en_US_POSIX"]);
    check([[posix languageCode] isEqualToString:@"en"]);
    check([[posix countryCode] isEqualToString:@"US"]);

    // NSDateFormatter in UTC: format, parse back, reject
    // garbage and a non-leap Feb 29.
    _formatter = [[NSDateFormatter alloc] init];
    check(_formatter != nil);
    [_formatter setLocale:posix];
    check([[[_formatter locale] localeIdentifier]
        isEqualToString:@"en_US_POSIX"]);
    [_formatter setTimeZone:utc];
    check([[[_formatter timeZone] name] isEqualToString:@"UTC"]);
    [_formatter setDateFormat:@"yyyy-MM-dd HH:mm:ss"];
    check([[_formatter dateFormat] isEqualToString:@"yyyy-MM-dd HH:mm:ss"]);
    NSString *utcText = [_formatter stringFromDate:_date];
    check([utcText isEqualToString:@"2023-11-14 22:13:20"]);
    NSDate *parsed = [_formatter dateFromString:@"2023-11-14 22:13:20"];
    check(parsed != nil);
    check([parsed timeIntervalSince1970] == kEpoch);
    check([_formatter dateFromString:@"not a date"] == nil);
    check([_formatter dateFromString:@"2023-02-29 00:00:00"] == nil);

    // Same instant in Asia/Kolkata rolls past midnight.
    [_formatter setTimeZone:kolkata];
    check([[[_formatter timeZone] name] isEqualToString:@"Asia/Kolkata"]);
    NSString *kolkataText = [_formatter stringFromDate:_date];
    check([kolkataText isEqualToString:@"2023-11-15 03:43:20"]);
    NSDate *kolkataParsed =
        [_formatter dateFromString:@"2023-11-15 03:43:20"];
    check(kolkataParsed != nil);
    check([kolkataParsed timeIntervalSince1970] == kEpoch);
    [_formatter setTimeZone:utc];

    _formatButton = [self buttonWithTitle:@"Format" x:110
                                   action:@selector(formatTapped:) inView:view];
    _parseButton = [self buttonWithTitle:@"Parse" x:200
                                  action:@selector(parseTapped:) inView:view];
    [_stateLabel setText:[NSString stringWithFormat:@"UTC:%@ F:%ld@%ld",
        utcText, (long)g_failures, (long)g_first_fail]];
}
- (void)formatTapped:(UIButton *)sender {
    check(sender == _formatButton);
    [_formatter setDateFormat:@"EEE, MMM d, yyyy"];
    NSString *text = [_formatter stringFromDate:_date];
    check([text isEqualToString:@"Tue, Nov 14, 2023"]);
    [_formatter setDateFormat:@"EEEE"];
    check([[_formatter stringFromDate:_date] isEqualToString:@"Tuesday"]);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:[NSString stringWithFormat:@"Fmt:%@ F:%ld@%ld",
        text, (long)g_failures, (long)g_first_fail]];
}
- (void)parseTapped:(UIButton *)sender {
    check(sender == _parseButton);
    [_formatter setDateFormat:@"yyyy-MM-dd HH:mm:ss"];
    NSDate *leap = [_formatter dateFromString:@"2024-02-29 12:00:00"];
    check(leap != nil);
    check([leap timeIntervalSince1970] == 1709208000.0);
    check([[_formatter stringFromDate:leap]
        isEqualToString:@"2024-02-29 12:00:00"]);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:[NSString stringWithFormat:@"Parse:%.0f F:%ld@%ld",
        [leap timeIntervalSince1970],
        (long)g_failures, (long)g_first_fail]];
}
@end

@interface GateDateAppDelegate : NSObject {
    UIWindow *_window;
    GateDateViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDateAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDateViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateDateAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
