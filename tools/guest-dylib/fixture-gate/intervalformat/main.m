// App-gate fixture: IntervalFormat. The
// NSDateIntervalFormatter shape calendar and scheduling
// apps use: medium/medium defaults, same-day date stated
// once, date-only month/year elision, short and long
// shapes, time-only with no invented date, both-none
// empty, a set time zone shifting wall time and rolling
// the date, a template winning over styles until cleared,
// interval and stringForObjectValue: agreement, nil
// answers, distinct independent copy, locale/calendar
// round-trip. Host checks exact labels plus swatch
// pixels (red ready, green zone, blue edges). Every
// instant is fixed; 0 is Jan 1, 2001 UTC.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSDate (GateIntervalFormat)
+ (NSDate *)dateWithTimeIntervalSinceReferenceDate:
    (NSTimeInterval)interval;
@end

@interface NSTimeZone (GateIntervalFormat)
+ (NSTimeZone *)timeZoneWithName:(NSString *)name;
- (NSString *)name;
@end

@interface NSLocale (GateIntervalFormat)
+ (NSLocale *)localeWithLocaleIdentifier:(NSString *)identifier;
- (NSString *)localeIdentifier;
@end

@interface NSCalendar (GateIntervalFormat)
+ (NSCalendar *)calendarWithIdentifier:(NSString *)identifier;
- (NSString *)calendarIdentifier;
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

static NSDate *refDate(NSTimeInterval seconds) {
    return [NSDate dateWithTimeIntervalSinceReferenceDate:seconds];
}

@interface GateIntervalFormatViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSDateIntervalFormatter *_formatter;
}
- (void)zoneTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateIntervalFormatViewController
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

- (NSString *)rangeFrom:(NSTimeInterval)from to:(NSTimeInterval)to {
    return [_formatter stringFromDate:refDate(from)
                               toDate:refDate(to)];
}

- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"IntervalFormat"];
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
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    _formatter = [[NSDateIntervalFormatter alloc] init];
    // Apple default is medium date and medium time.
    check([_formatter dateStyle] ==
        NSDateIntervalFormatterMediumStyle);
    check([_formatter timeStyle] ==
        NSDateIntervalFormatterMediumStyle);
    check([_formatter dateTemplate] == nil);
    [_formatter setTimeZone:
        [NSTimeZone timeZoneWithName:@"UTC"]];
    check([[[_formatter timeZone] name]
        isEqualToString:@"UTC"]);

    // Same day medium/medium states the date once.
    check([[self rangeFrom:32400 to:36000] isEqualToString:
        @"Jan 1, 2001, 9:00:00 AM \u2013 10:00:00 AM"]);

    // Date-only elision: same month, same year, cross year.
    [_formatter setTimeStyle:NSDateIntervalFormatterNoStyle];
    check([[self rangeFrom:0 to:172800] isEqualToString:
        @"Jan 1 \u2013 3, 2001"]);
    check([[self rangeFrom:0 to:2678400] isEqualToString:
        @"Jan 1 \u2013 Feb 1, 2001"]);
    check([[self rangeFrom:0 to:31536000] isEqualToString:
        @"Jan 1, 2001 \u2013 Jan 1, 2002"]);
    // Same instant date-only is a single date.
    check([[self rangeFrom:0 to:0] isEqualToString:
        @"Jan 1, 2001"]);

    // Short keeps both numeric dates; long spells the month.
    [_formatter setDateStyle:NSDateIntervalFormatterShortStyle];
    check([[self rangeFrom:0 to:172800] isEqualToString:
        @"1/1/01 \u2013 1/3/01"]);
    [_formatter setDateStyle:NSDateIntervalFormatterLongStyle];
    check([[self rangeFrom:0 to:172800] isEqualToString:
        @"January 1 \u2013 3, 2001"]);

    // Locale and calendar round-trip.
    [_formatter setLocale:
        [NSLocale localeWithLocaleIdentifier:@"en_US_POSIX"]];
    check([[[_formatter locale] localeIdentifier]
        isEqualToString:@"en_US_POSIX"]);
    [_formatter setCalendar:
        [NSCalendar calendarWithIdentifier:@"gregorian"]];
    check([[[_formatter calendar] calendarIdentifier]
        isEqualToString:@"gregorian"]);

    [_stateLabel setText:gateLabel(@"Format Ready")];
}

- (void)zoneTapped:(UIButton *)sender {
    // Time-only never invents a date; both none is empty.
    [_formatter setDateStyle:NSDateIntervalFormatterNoStyle];
    [_formatter setTimeStyle:NSDateIntervalFormatterShortStyle];
    check([[self rangeFrom:32400 to:36000] isEqualToString:
        @"9:00 AM \u2013 10:00 AM"]);
    [_formatter setTimeStyle:NSDateIntervalFormatterNoStyle];
    check([[self rangeFrom:0 to:172800] isEqualToString:@""]);

    // The set zone shifts wall time and rolls the date:
    // 19:00-20:00 UTC on Jan 1 is Jan 2 in Kolkata.
    [_formatter setTimeZone:
        [NSTimeZone timeZoneWithName:@"Asia/Kolkata"]];
    [_formatter setTimeStyle:NSDateIntervalFormatterShortStyle];
    check([[self rangeFrom:0 to:3600] isEqualToString:
        @"5:30 AM \u2013 6:30 AM"]);
    [_formatter setDateStyle:NSDateIntervalFormatterMediumStyle];
    [_formatter setTimeStyle:NSDateIntervalFormatterNoStyle];
    check([[self rangeFrom:68400 to:72000] isEqualToString:
        @"Jan 2, 2001"]);
    [_formatter setTimeZone:
        [NSTimeZone timeZoneWithName:@"UTC"]];
    check([[self rangeFrom:68400 to:72000] isEqualToString:
        @"Jan 1, 2001"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Zone Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // A template wins over styles; nil restores them.
    [_formatter setDateTemplate:@"yyyy-MM-dd"];
    check([[_formatter dateTemplate]
        isEqualToString:@"yyyy-MM-dd"]);
    check([[self rangeFrom:0 to:172800] isEqualToString:
        @"2001-01-01 \u2013 2001-01-03"]);
    check([[self rangeFrom:0 to:0] isEqualToString:
        @"2001-01-01"]);
    [_formatter setDateTemplate:nil];
    check([_formatter dateTemplate] == nil);
    check([[self rangeFrom:0 to:172800] isEqualToString:
        @"Jan 1 \u2013 3, 2001"]);

    // Interval and stringForObjectValue: agree with the
    // two-date form; nil and other classes answer nil.
    NSDateInterval *interval = [[NSDateInterval alloc]
        initWithStartDate:refDate(0) duration:172800];
    check([[_formatter stringFromDateInterval:interval]
        isEqualToString:@"Jan 1 \u2013 3, 2001"]);
    check([[_formatter stringForObjectValue:interval]
        isEqualToString:@"Jan 1 \u2013 3, 2001"]);
    check([_formatter stringFromDateInterval:nil] == nil);
    check([_formatter stringForObjectValue:nil] == nil);
    check([_formatter stringForObjectValue:@"Jan 1"] == nil);
    check([_formatter stringFromDate:nil
                               toDate:refDate(0)] == nil);
    check([_formatter stringFromDate:refDate(0)
                               toDate:nil] == nil);

    // Copy is distinct and independent.
    NSDateIntervalFormatter *copy = [_formatter copy];
    check(copy != _formatter);
    check([[copy stringFromDateInterval:interval]
        isEqualToString:@"Jan 1 \u2013 3, 2001"]);
    [copy setDateStyle:NSDateIntervalFormatterShortStyle];
    check([_formatter dateStyle] ==
        NSDateIntervalFormatterMediumStyle);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateIntervalFormatAppDelegate : NSObject {
    UIWindow *_window;
    GateIntervalFormatViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateIntervalFormatAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateIntervalFormatViewController alloc] init];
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
                [GateIntervalFormatAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
