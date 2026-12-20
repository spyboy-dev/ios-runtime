// App-gate fixture: Calendar. The NSCalendar/
// NSDateComponents shape nearly every real utility app
// uses: split an instant into components in UTC and in
// Asia/Kolkata, build instants back from components
// (calendar zone and components timeZone override), add
// months with month-end clamping, add days wall-clock
// across DST transitions in America/New_York (23h spring
// day, 25h fall day), set units, diff two instants into
// an age-like span both ways, and reject invalid
// component shapes with isValidDate while
// dateFromComponents still normalizes overflow. Host
// checks exact labels plus swatch pixels (red ready/diff,
// green split, blue added). Every instant is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

#ifndef NSIntegerMax
#define NSIntegerMax ((NSInteger)0x7fffffffffffffffL)
#endif

enum {
    GateUnitEra = 2,
    GateUnitYear = 4,
    GateUnitMonth = 8,
    GateUnitDay = 16,
    GateUnitHour = 32,
    GateUnitMinute = 64,
    GateUnitSecond = 128,
    GateUnitWeekday = 512,
    GateUnitWeekdayOrdinal = 1024,
    GateUnitQuarter = 2048,
    GateUnitWeekOfMonth = 4096,
    GateUnitWeekOfYear = 8192,
    GateUnitYearForWeekOfYear = 16384,
};

@interface NSDate (GateCalendar)
- (NSTimeInterval)timeIntervalSinceDate:(NSDate *)date;
@end

@interface NSTimeZone (GateCalendar)
+ (NSTimeZone *)timeZoneWithName:(NSString *)name;
- (NSString *)name;
@end

@interface NSDateComponents : NSObject
- (NSCalendar *)calendar;
- (void)setCalendar:(NSCalendar *)calendar;
- (NSTimeZone *)timeZone;
- (void)setTimeZone:(NSTimeZone *)timeZone;
- (NSInteger)era;
- (void)setEra:(NSInteger)value;
- (NSInteger)year;
- (void)setYear:(NSInteger)value;
- (NSInteger)month;
- (void)setMonth:(NSInteger)value;
- (NSInteger)day;
- (void)setDay:(NSInteger)value;
- (NSInteger)hour;
- (void)setHour:(NSInteger)value;
- (NSInteger)minute;
- (void)setMinute:(NSInteger)value;
- (NSInteger)second;
- (void)setSecond:(NSInteger)value;
- (NSInteger)weekday;
- (void)setWeekday:(NSInteger)value;
- (NSInteger)weekdayOrdinal;
- (void)setWeekdayOrdinal:(NSInteger)value;
- (NSInteger)quarter;
- (NSInteger)weekOfYear;
- (void)setWeekOfYear:(NSInteger)value;
- (NSInteger)yearForWeekOfYear;
- (void)setYearForWeekOfYear:(NSInteger)value;
- (NSInteger)valueForComponent:(NSUInteger)unit;
- (void)setValue:(NSInteger)value forComponent:(NSUInteger)unit;
- (NSDate *)date;
- (BOOL)isValidDate;
- (BOOL)isValidDateInCalendar:(NSCalendar *)calendar;
@end

@interface NSCalendar (GateCalendar)
+ (NSCalendar *)calendarWithIdentifier:(NSString *)identifier;
- (NSString *)calendarIdentifier;
- (NSTimeZone *)timeZone;
- (void)setTimeZone:(NSTimeZone *)timeZone;
- (NSUInteger)firstWeekday;
- (void)setFirstWeekday:(NSUInteger)value;
- (NSDateComponents *)components:(NSUInteger)units
                        fromDate:(NSDate *)date;
- (NSDateComponents *)components:(NSUInteger)units
                        fromDate:(NSDate *)from
                          toDate:(NSDate *)to
                         options:(NSUInteger)options;
- (NSDate *)dateFromComponents:(NSDateComponents *)components;
- (NSDate *)dateByAddingComponents:(NSDateComponents *)components
                            toDate:(NSDate *)date
                           options:(NSUInteger)options;
- (NSDate *)dateByAddingUnit:(NSUInteger)unit
                       value:(NSInteger)value
                      toDate:(NSDate *)date
                     options:(NSUInteger)options;
- (NSDate *)dateBySettingUnit:(NSUInteger)unit
                        value:(NSInteger)value
                       ofDate:(NSDate *)date
                      options:(NSUInteger)options;
- (NSDate *)dateBySettingHour:(NSInteger)hour
                       minute:(NSInteger)minute
                       second:(NSInteger)second
                       ofDate:(NSDate *)date
                      options:(NSUInteger)options;
- (NSDate *)startOfDayForDate:(NSDate *)date;
- (NSInteger)component:(NSUInteger)unit fromDate:(NSDate *)date;
- (NSUInteger)ordinalityOfUnit:(NSUInteger)smaller
                        inUnit:(NSUInteger)larger
                       forDate:(NSDate *)date;
- (NSRange)rangeOfUnit:(NSUInteger)smaller
                inUnit:(NSUInteger)larger
               forDate:(NSDate *)date;
- (BOOL)isDateInWeekend:(NSDate *)date;
- (BOOL)isDate:(NSDate *)date
    equalToDate:(NSDate *)other
    toUnitGranularity:(NSUInteger)unit;
- (NSInteger)compareDate:(NSDate *)date
                  toDate:(NSDate *)other
       toUnitGranularity:(NSUInteger)unit;
- (NSDate *)nextDateAfterDate:(NSDate *)date
                 matchingHour:(NSInteger)hour
                       minute:(NSInteger)minute
                       second:(NSInteger)second
                      options:(NSUInteger)options;
- (NSArray *)monthSymbols;
- (NSArray *)weekdaySymbols;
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

static NSCalendar *gateCalendar(NSString *zone) {
    NSCalendar *calendar =
        [NSCalendar calendarWithIdentifier:@"gregorian"];
    [calendar setTimeZone:[NSTimeZone timeZoneWithName:zone]];
    [calendar setFirstWeekday:1];
    return calendar;
}

static NSDateComponents *gateComponents(NSInteger year,
                                        NSInteger month,
                                        NSInteger day,
                                        NSInteger hour,
                                        NSInteger minute,
                                        NSInteger second) {
    NSDateComponents *components =
        [[NSDateComponents alloc] init];
    [components setYear:year];
    [components setMonth:month];
    [components setDay:day];
    [components setHour:hour];
    [components setMinute:minute];
    [components setSecond:second];
    return components;
}

@interface GateCalendarViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_splitButton;
    UIButton *_addButton;
    UIButton *_diffButton;
}
- (void)splitTapped:(UIButton *)sender;
- (void)addTapped:(UIButton *)sender;
- (void)diffTapped:(UIButton *)sender;
@end

@implementation GateCalendarViewController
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

    UILabel *title = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Calendar"];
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

    NSCalendar *utc = gateCalendar(@"UTC");
    check([[utc calendarIdentifier] isEqualToString:@"gregorian"]);
    check([[[utc timeZone] name] isEqualToString:@"UTC"]);
    check([utc firstWeekday] == 1);
    NSDate *date = [NSDate dateWithTimeIntervalSince1970:kEpoch];

    // Unset fields read NSIntegerMax, setValue/valueFor
    // round-trip, and date is nil until a calendar is set.
    NSDateComponents *loose = [[NSDateComponents alloc] init];
    check([loose year] == NSIntegerMax);
    check([loose valueForComponent:GateUnitYear] == NSIntegerMax);
    [loose setValue:2023 forComponent:GateUnitYear];
    check([loose year] == 2023);
    [loose setMonth:11];
    [loose setDay:14];
    [loose setHour:22];
    [loose setMinute:13];
    [loose setSecond:20];
    check([loose date] == nil);
    [loose setCalendar:utc];
    check([[loose date] timeIntervalSince1970] == kEpoch);
    // A components timeZone overrides the calendar zone:
    // 2023-11-15 03:43:20 in Kolkata is the same instant.
    NSDateComponents *kolkataWall =
        gateComponents(2023, 11, 15, 3, 43, 20);
    [kolkataWall setCalendar:utc];
    [kolkataWall setTimeZone:
        [NSTimeZone timeZoneWithName:@"Asia/Kolkata"]];
    check([[kolkataWall date] timeIntervalSince1970] == kEpoch);

    // Weekend, granularity equality and compare, next 9am.
    NSDate *saturday =
        [NSDate dateWithTimeIntervalSince1970:1700308800.0];
    check([utc isDateInWeekend:saturday]);
    check(![utc isDateInWeekend:date]);
    NSDate *sameDay =
        [NSDate dateWithTimeIntervalSince1970:1699952400.0];
    check([utc isDate:date equalToDate:sameDay
        toUnitGranularity:GateUnitDay]);
    check(![utc isDate:date equalToDate:sameDay
        toUnitGranularity:GateUnitHour]);
    check([utc compareDate:date toDate:sameDay
        toUnitGranularity:GateUnitDay] == 0);
    check([utc compareDate:sameDay toDate:saturday
        toUnitGranularity:GateUnitDay] == -1);
    NSDate *nextNine = [utc nextDateAfterDate:date
        matchingHour:9 minute:0 second:0 options:0];
    check([nextNine timeIntervalSince1970] == 1700038800.0);

    _splitButton = [self buttonWithTitle:@"Split" x:65
        action:@selector(splitTapped:) inView:view];
    _addButton = [self buttonWithTitle:@"Add" x:155
        action:@selector(addTapped:) inView:view];
    _diffButton = [self buttonWithTitle:@"Diff" x:245
        action:@selector(diffTapped:) inView:view];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Cal Ready F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)splitTapped:(UIButton *)sender {
    check(sender == _splitButton);
    NSCalendar *utc = gateCalendar(@"UTC");
    NSDate *date = [NSDate dateWithTimeIntervalSince1970:kEpoch];
    NSUInteger units = GateUnitEra | GateUnitYear | GateUnitMonth
        | GateUnitDay | GateUnitHour | GateUnitMinute
        | GateUnitSecond | GateUnitWeekday | GateUnitQuarter
        | GateUnitWeekOfYear | GateUnitYearForWeekOfYear;
    NSDateComponents *c = [utc components:units fromDate:date];
    check([c era] == 1);
    check([c year] == 2023);
    check([c month] == 11);
    check([c day] == 14);
    check([c hour] == 22);
    check([c minute] == 13);
    check([c second] == 20);
    check([c weekday] == 3);
    check([c quarter] == 4);
    check([c weekOfYear] == 46);
    check([c yearForWeekOfYear] == 2023);
    check([utc component:GateUnitWeekday fromDate:date] == 3);
    check([utc ordinalityOfUnit:GateUnitDay
        inUnit:GateUnitYear forDate:date] == 318);
    NSRange days = [utc rangeOfUnit:GateUnitDay
        inUnit:GateUnitMonth forDate:date];
    check(days.location == 1 && days.length == 30);
    check([[utc monthSymbols] count] == 12);
    check([[[utc monthSymbols] objectAtIndex:10]
        isEqualToString:@"November"]);
    check([[[utc weekdaySymbols] objectAtIndex:2]
        isEqualToString:@"Tuesday"]);

    // The same instant is already Nov 15 in Kolkata, and
    // its start of day is Nov 15 00:00 IST.
    NSCalendar *kolkata = gateCalendar(@"Asia/Kolkata");
    NSDateComponents *k = [kolkata components:units fromDate:date];
    check([k year] == 2023 && [k month] == 11 && [k day] == 15);
    check([k hour] == 3 && [k minute] == 43 && [k second] == 20);
    check([k weekday] == 4);
    check([[kolkata startOfDayForDate:date]
        timeIntervalSince1970] == 1699986600.0);
    check([[utc startOfDayForDate:date]
        timeIntervalSince1970] == 1699920000.0);

    // Components build the instant back in either zone.
    check([[utc dateFromComponents:
        gateComponents(2023, 11, 14, 22, 13, 20)]
        timeIntervalSince1970] == kEpoch);
    check([[kolkata dateFromComponents:
        gateComponents(2023, 11, 15, 3, 43, 20)]
        timeIntervalSince1970] == kEpoch);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Cal %ld-%02ld-%02ld Tue Q%ld F:%ld@%ld",
        (long)[c year], (long)[c month], (long)[c day],
        (long)[c quarter],
        (long)g_failures, (long)g_first_fail]];
}
- (void)addTapped:(UIButton *)sender {
    check(sender == _addButton);
    NSCalendar *utc = gateCalendar(@"UTC");

    // Month-end clamping: Jan 31 + 1 month lands on the
    // last day of February, leap-aware.
    NSDate *jan31 = [NSDate
        dateWithTimeIntervalSince1970:1675157400.0];
    NSDate *feb28 = [utc dateByAddingUnit:GateUnitMonth
        value:1 toDate:jan31 options:0];
    check([feb28 timeIntervalSince1970] == 1677576600.0);
    NSDate *jan31Leap = [NSDate
        dateWithTimeIntervalSince1970:1706693400.0];
    NSDate *feb29 = [utc dateByAddingUnit:GateUnitMonth
        value:1 toDate:jan31Leap options:0];
    check([feb29 timeIntervalSince1970] == 1709199000.0);
    // Feb 29 + 1 year clamps to Feb 28.
    NSDate *leapNoon = [NSDate
        dateWithTimeIntervalSince1970:1709208000.0];
    NSDate *nextYear = [utc dateByAddingUnit:GateUnitYear
        value:1 toDate:leapNoon options:0];
    check([nextYear timeIntervalSince1970] == 1740744000.0);

    // Day adds are wall-clock across DST: spring forward
    // is a 23h day, fall back a 25h day, noon stays noon.
    NSCalendar *newYork = gateCalendar(@"America/New_York");
    NSDate *spring = [NSDate
        dateWithTimeIntervalSince1970:1710003600.0];
    NSDate *springNext = [newYork dateByAddingUnit:GateUnitDay
        value:1 toDate:spring options:0];
    check([springNext timeIntervalSince1970] == 1710086400.0);
    check([springNext timeIntervalSinceDate:spring] == 82800.0);
    NSDateComponents *springC = [newYork
        components:GateUnitDay | GateUnitHour
        fromDate:springNext];
    check([springC day] == 10 && [springC hour] == 12);
    NSDate *fall = [NSDate
        dateWithTimeIntervalSince1970:1730563200.0];
    NSDate *fallNext = [newYork dateByAddingUnit:GateUnitDay
        value:1 toDate:fall options:0];
    check([fallNext timeIntervalSince1970] == 1730653200.0);
    check([fallNext timeIntervalSinceDate:fall] == 90000.0);

    // Compound add: one wall day plus two elapsed hours.
    NSDateComponents *add = [[NSDateComponents alloc] init];
    [add setDay:1];
    [add setHour:2];
    NSDate *compound = [newYork dateByAddingComponents:add
        toDate:spring options:0];
    check([compound timeIntervalSince1970] == 1710093600.0);
    // A week add is seven wall days.
    NSDate *date = [NSDate dateWithTimeIntervalSince1970:kEpoch];
    NSDate *weekLater = [utc dateByAddingUnit:GateUnitWeekOfYear
        value:1 toDate:date options:0];
    check([weekLater timeIntervalSince1970] == kEpoch + 604800.0);

    // Setting units keeps the rest of the instant.
    NSDate *first = [utc dateBySettingUnit:GateUnitDay
        value:1 ofDate:date options:0];
    check([first timeIntervalSince1970] == kEpoch - 13 * 86400.0);
    NSDate *monday = [utc dateBySettingUnit:GateUnitWeekday
        value:2 ofDate:date options:0];
    check([monday timeIntervalSince1970] == kEpoch - 86400.0);
    NSDate *nine = [utc dateBySettingHour:9 minute:0 second:0
        ofDate:date options:0];
    check([nine timeIntervalSince1970] == 1699952400.0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Add Feb29 DST23h F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)diffTapped:(UIButton *)sender {
    check(sender == _diffButton);
    NSCalendar *utc = gateCalendar(@"UTC");
    NSDate *from = [NSDate
        dateWithTimeIntervalSince1970:1579075200.0];
    NSDate *to = [NSDate dateWithTimeIntervalSince1970:kEpoch];
    NSUInteger units = GateUnitYear | GateUnitMonth | GateUnitDay
        | GateUnitHour | GateUnitMinute | GateUnitSecond;
    NSDateComponents *diff = [utc components:units
        fromDate:from toDate:to options:0];
    check([diff year] == 3);
    check([diff month] == 9);
    check([diff day] == 30);
    check([diff hour] == 14);
    check([diff minute] == 13);
    check([diff second] == 20);
    NSDateComponents *back = [utc components:units
        fromDate:to toDate:from options:0];
    check([back year] == -3);
    check([back month] == -9);
    check([back day] == -30);
    check([back hour] == -14);

    // isValidDate rejects shapes dateFromComponents would
    // normalize: common-year Feb 29, month 13, Apr 31,
    // hour 24, minute 60. Leap Feb 29 is valid.
    NSInteger bad = 0;
    NSDateComponents *shapes[5];
    shapes[0] = gateComponents(2023, 2, 29, 0, 0, 0);
    shapes[1] = gateComponents(2023, 13, 1, 0, 0, 0);
    shapes[2] = gateComponents(2023, 4, 31, 0, 0, 0);
    shapes[3] = gateComponents(2023, 11, 14, 24, 0, 0);
    shapes[4] = gateComponents(2023, 11, 14, 12, 60, 0);
    for (int i = 0; i < 5; i++) {
        check(![shapes[i] isValidDateInCalendar:utc]);
        bad++;
    }
    NSDateComponents *leap = gateComponents(2024, 2, 29, 12, 0, 0);
    check([leap isValidDateInCalendar:utc]);
    [leap setCalendar:utc];
    check([leap isValidDate]);
    // Overflow still normalizes on build: Feb 30 is Mar 2.
    NSDate *rolled = [utc dateFromComponents:
        gateComponents(2023, 2, 30, 0, 0, 0)];
    check([rolled timeIntervalSince1970] == 1677715200.0);

    // Weekday-ordinal and week-of-year shapes build the
    // same Tuesday: 2nd Tuesday of Nov 2023, week 46.
    NSDateComponents *ordinal = [[NSDateComponents alloc] init];
    [ordinal setYear:2023];
    [ordinal setMonth:11];
    [ordinal setWeekday:3];
    [ordinal setWeekdayOrdinal:2];
    check([[utc dateFromComponents:ordinal]
        timeIntervalSince1970] == 1699920000.0);
    NSDateComponents *week = [[NSDateComponents alloc] init];
    [week setYearForWeekOfYear:2023];
    [week setWeekOfYear:46];
    [week setWeekday:3];
    check([[utc dateFromComponents:week]
        timeIntervalSince1970] == 1699920000.0);

    [_swatch setBackgroundColor:[UIColor redColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Diff %ldy%ldm%ldd Bad:%ld F:%ld@%ld",
        (long)[diff year], (long)[diff month], (long)[diff day],
        (long)bad,
        (long)g_failures, (long)g_first_fail]];
}
@end

@interface GateCalendarAppDelegate : NSObject {
    UIWindow *_window;
    GateCalendarViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCalendarAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCalendarViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateCalendarAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
