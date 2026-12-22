// App-gate fixture: RelativeDate. The
// NSRelativeDateTimeFormatter shape feed and chat apps
// use: numeric/full defaults, past "ago" and future "in"
// phrasing, zero as "in 0 seconds", rounding promotion at
// the unit cap (never "60 seconds"), short/abbreviated/
// spell-out units, named now/yesterday/tomorrow/last/next
// week with numeric fallback, date-components and
// time-interval forms agreeing with the date pair,
// stringForObjectValue: date-only relative to now, nil
// answers, distinct independent copy, locale/calendar
// round-trip. Host checks exact labels plus swatch
// pixels (red ready, green styles, blue edges). Every
// instant is fixed; 0 is Jan 1, 2001 UTC.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSDate (GateRelativeDate)
+ (NSDate *)dateWithTimeIntervalSinceReferenceDate:
    (NSTimeInterval)interval;
@end

@interface NSDateComponents : NSObject
- (void)setDay:(NSInteger)value;
- (void)setHour:(NSInteger)value;
- (void)setMinute:(NSInteger)value;
@end

@interface NSLocale (GateRelativeDate)
+ (NSLocale *)localeWithLocaleIdentifier:(NSString *)identifier;
- (NSString *)localeIdentifier;
@end

@interface NSCalendar (GateRelativeDate)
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

@interface GateRelativeDateViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSRelativeDateTimeFormatter *_formatter;
}
- (void)stylesTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateRelativeDateViewController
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

// Delta seconds from the fixed reference instant.
- (NSString *)relative:(NSTimeInterval)delta {
    return [_formatter localizedStringForDate:refDate(delta)
                             relativeToDate:refDate(0)];
}

- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"RelativeDate"];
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

    [self buttonWithTitle:@"Styles" x:60
        action:@selector(stylesTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    _formatter = [[NSRelativeDateTimeFormatter alloc] init];
    // Apple defaults are numeric style and full units.
    check([_formatter dateTimeStyle] ==
        NSRelativeDateTimeFormatterStyleNumeric);
    check([_formatter unitsStyle] ==
        NSRelativeDateTimeFormatterUnitsStyleFull);

    // Past reads "ago", future reads "in", zero is future.
    check([[self relative:-3600] isEqualToString:@"1 hour ago"]);
    check([[self relative:7200] isEqualToString:@"in 2 hours"]);
    check([[self relative:0] isEqualToString:@"in 0 seconds"]);
    check([[self relative:-30] isEqualToString:@"30 seconds ago"]);
    check([[self relative:45] isEqualToString:@"in 45 seconds"]);
    check([[self relative:-86400] isEqualToString:@"1 day ago"]);
    check([[self relative:604800] isEqualToString:@"in 1 week"]);
    check([[self relative:-2592000] isEqualToString:@"4 weeks ago"]);
    check([[self relative:-31557600] isEqualToString:@"1 year ago"]);

    // Rounding promotes at the cap, never "60 seconds",
    // "60 minutes" or "24 hours".
    check([[self relative:-59.6] isEqualToString:@"1 minute ago"]);
    check([[self relative:3599.6] isEqualToString:@"in 1 hour"]);
    check([[self relative:-86399] isEqualToString:@"1 day ago"]);

    // Units styles reshape the same delta.
    [_formatter setUnitsStyle:
        NSRelativeDateTimeFormatterUnitsStyleShort];
    check([[self relative:-172800] isEqualToString:@"2d ago"]);
    [_formatter setUnitsStyle:
        NSRelativeDateTimeFormatterUnitsStyleAbbreviated];
    check([[self relative:7200] isEqualToString:@"in 2 hr"]);
    [_formatter setUnitsStyle:
        NSRelativeDateTimeFormatterUnitsStyleSpellOut];
    check([[self relative:-7200] isEqualToString:@"two hours ago"]);
    [_formatter setUnitsStyle:
        NSRelativeDateTimeFormatterUnitsStyleFull];
    check([[self relative:-7200] isEqualToString:@"2 hours ago"]);

    [_stateLabel setText:gateLabel(@"Relative Ready")];
}

- (void)stylesTapped:(UIButton *)sender {
    // Named style names the near landmarks and falls back
    // to numeric phrasing elsewhere.
    [_formatter setDateTimeStyle:
        NSRelativeDateTimeFormatterStyleNamed];
    check([[self relative:0] isEqualToString:@"now"]);
    check([[self relative:-86400] isEqualToString:@"yesterday"]);
    check([[self relative:86400] isEqualToString:@"tomorrow"]);
    check([[self relative:-604800] isEqualToString:@"last week"]);
    check([[self relative:604800] isEqualToString:@"next week"]);
    check([[self relative:-172800] isEqualToString:@"2 days ago"]);
    check([[self relative:-3600] isEqualToString:@"1 hour ago"]);

    // Date components carry the same sign convention.
    NSDateComponents *day = [[NSDateComponents alloc] init];
    [day setDay:-1];
    check([[_formatter localizedStringFromDateComponents:day]
        isEqualToString:@"yesterday"]);
    [_formatter setDateTimeStyle:
        NSRelativeDateTimeFormatterStyleNumeric];
    NSDateComponents *hours = [[NSDateComponents alloc] init];
    [hours setHour:2];
    check([[_formatter localizedStringFromDateComponents:hours]
        isEqualToString:@"in 2 hours"]);
    NSDateComponents *minutes = [[NSDateComponents alloc] init];
    [minutes setMinute:-30];
    check([[_formatter localizedStringFromDateComponents:minutes]
        isEqualToString:@"30 minutes ago"]);
    check([_formatter localizedStringFromDateComponents:nil]
        == nil);

    // Locale and calendar round-trip.
    [_formatter setLocale:
        [NSLocale localeWithLocaleIdentifier:@"en_US_POSIX"]];
    check([[[_formatter locale] localeIdentifier]
        isEqualToString:@"en_US_POSIX"]);
    [_formatter setCalendar:
        [NSCalendar calendarWithIdentifier:@"gregorian"]];
    check([[[_formatter calendar] calendarIdentifier]
        isEqualToString:@"gregorian"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Styles Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // The time-interval form agrees with the date pair:
    // positive is future, negative past, zero future.
    check([[_formatter localizedStringFromTimeInterval:-3600]
        isEqualToString:@"1 hour ago"]);
    check([[_formatter localizedStringFromTimeInterval:3600]
        isEqualToString:@"in 1 hour"]);
    check([[_formatter localizedStringFromTimeInterval:0]
        isEqualToString:@"in 0 seconds"]);
    check([[_formatter localizedStringFromTimeInterval:-172800]
        isEqualToString:[self relative:-172800]]);

    // stringForObjectValue: formats an NSDate relative to
    // now (2001 is decades back); nil and other classes
    // answer nil. Nil dates answer nil too.
    check([[_formatter stringForObjectValue:refDate(0)]
        hasSuffix:@"years ago"]);
    check([_formatter stringForObjectValue:nil] == nil);
    check([_formatter stringForObjectValue:@"1 hour ago"] == nil);
    check([_formatter localizedStringForDate:nil
                            relativeToDate:refDate(0)] == nil);
    check([_formatter localizedStringForDate:refDate(0)
                            relativeToDate:nil] == nil);

    // Copy is distinct and independent.
    NSRelativeDateTimeFormatter *copy = [_formatter copy];
    check(copy != _formatter);
    check([[copy localizedStringFromTimeInterval:-3600]
        isEqualToString:@"1 hour ago"]);
    [copy setUnitsStyle:NSRelativeDateTimeFormatterUnitsStyleShort];
    check([_formatter unitsStyle] ==
        NSRelativeDateTimeFormatterUnitsStyleFull);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateRelativeDateAppDelegate : NSObject {
    UIWindow *_window;
    GateRelativeDateViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateRelativeDateAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateRelativeDateViewController alloc] init];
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
                [GateRelativeDateAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
