// App-gate fixture: ComponentsFormat. The
// NSDateComponentsFormatter shape timer and media apps
// use: positional default clock reading, abbreviated/
// short/full/spell-out/brief units, allowedUnits
// truncation, maximumUnitCount with fractional folding,
// approximation and time-remaining phrases, components
// and date-pair forms agreeing, the localizedString
// class one-shot, referenceDate round-trip,
// stringForObjectValue: components-only, nil answers,
// distinct independent copy. Host checks exact labels
// plus swatch pixels (red ready, green styles, blue
// edges). Every instant is fixed; 0 is Jan 1, 2001 UTC.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSDate (GateComponentsFormat)
+ (NSDate *)dateWithTimeIntervalSinceReferenceDate:
    (NSTimeInterval)interval;
- (NSTimeInterval)timeIntervalSinceReferenceDate;
@end

@interface NSDateComponents : NSObject
- (void)setHour:(NSInteger)value;
- (void)setMinute:(NSInteger)value;
- (void)setSecond:(NSInteger)value;
@end

@interface NSCalendar (GateComponentsFormat)
+ (NSCalendar *)calendarWithIdentifier:(NSString *)identifier;
- (NSString *)calendarIdentifier;
@end

// NSCalendarUnit bits used below.
enum {
    GateUnitHour = 32,
    GateUnitMinute = 64,
    GateUnitSecond = 128,
};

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

@interface GateComponentsFormatViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSDateComponentsFormatter *_formatter;
    NSDateComponents *_components;
}
- (void)stylesTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateComponentsFormatViewController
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
    [title setText:@"ComponentsFormat"];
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

    _formatter = [[NSDateComponentsFormatter alloc] init];
    // Apple defaults: positional units, no phrases, no
    // reference date, unlimited unit count.
    check([_formatter unitsStyle] ==
        NSDateComponentsFormatterUnitsStylePositional);
    check([_formatter maximumUnitCount] == 0);
    check(![_formatter includesApproximationPhrase]);
    check(![_formatter includesTimeRemainingPhrase]);
    check([_formatter referenceDate] == nil);

    // Positional is a clock reading; sign is kept.
    check([[_formatter stringFromTimeInterval:3723]
        isEqualToString:@"1:02:03"]);
    check([[_formatter stringFromTimeInterval:-3723]
        isEqualToString:@"-1:02:03"]);
    check([[_formatter stringFromTimeInterval:125]
        isEqualToString:@"2:05"]);

    // Units styles reshape the same duration.
    [_formatter setUnitsStyle:
        NSDateComponentsFormatterUnitsStyleAbbreviated];
    check([[_formatter stringFromTimeInterval:3723]
        isEqualToString:@"1h 2m 3s"]);
    [_formatter setUnitsStyle:
        NSDateComponentsFormatterUnitsStyleShort];
    check([[_formatter stringFromTimeInterval:3723]
        isEqualToString:@"1 hr, 2 min, 3 sec"]);
    [_formatter setUnitsStyle:
        NSDateComponentsFormatterUnitsStyleFull];
    check([[_formatter stringFromTimeInterval:3723]
        isEqualToString:@"1 hour, 2 minutes, and 3 seconds"]);
    check([[_formatter stringFromTimeInterval:3600]
        isEqualToString:@"1 hour"]);
    check([[_formatter stringFromTimeInterval:7200]
        isEqualToString:@"2 hours"]);
    [_formatter setUnitsStyle:
        NSDateComponentsFormatterUnitsStyleSpellOut];
    check([[_formatter stringFromTimeInterval:3723]
        isEqualToString:
            @"one hour, two minutes, and three seconds"]);
    [_formatter setUnitsStyle:
        NSDateComponentsFormatterUnitsStyleBrief];
    check([[_formatter stringFromTimeInterval:3723]
        isEqualToString:@"1h 2m 3s"]);
    [_formatter setUnitsStyle:
        NSDateComponentsFormatterUnitsStyleFull];

    [_stateLabel setText:gateLabel(@"Components Ready")];
}

- (void)stylesTapped:(UIButton *)sender {
    // Allowed units truncate below the smallest allowed.
    [_formatter setAllowedUnits:GateUnitHour | GateUnitMinute];
    check([[_formatter stringFromTimeInterval:3723]
        isEqualToString:@"1 hour and 2 minutes"]);
    [_formatter setAllowedUnits:0];

    // Maximum unit count caps; fractional folds the rest.
    [_formatter setMaximumUnitCount:1];
    check([[_formatter stringFromTimeInterval:5400]
        isEqualToString:@"1 hour"]);
    [_formatter setAllowsFractionalUnits:YES];
    check([[_formatter stringFromTimeInterval:5400]
        isEqualToString:@"1.5 hours"]);
    [_formatter setAllowsFractionalUnits:NO];
    [_formatter setMaximumUnitCount:0];

    // Approximation and time-remaining phrases combine.
    [_formatter setIncludesApproximationPhrase:YES];
    check([[_formatter stringFromTimeInterval:3600]
        isEqualToString:@"About 1 hour"]);
    [_formatter setIncludesTimeRemainingPhrase:YES];
    check([[_formatter stringFromTimeInterval:3600]
        isEqualToString:@"About 1 hour remaining"]);
    [_formatter setIncludesApproximationPhrase:NO];
    [_formatter setIncludesTimeRemainingPhrase:NO];

    // Components and date-pair forms agree with the
    // interval form; the class one-shot is real.
    _components = [[NSDateComponents alloc] init];
    [_components setHour:1];
    [_components setMinute:2];
    [_components setSecond:3];
    check([[_formatter stringFromDateComponents:_components]
        isEqualToString:@"1 hour, 2 minutes, and 3 seconds"]);
    check([[NSDateComponentsFormatter
        localizedStringFromDateComponents:_components
        unitsStyle:NSDateComponentsFormatterUnitsStyleAbbreviated]
        isEqualToString:@"1h 2m 3s"]);
    check([[_formatter stringFromDate:refDate(0)
                               toDate:refDate(3723)]
        isEqualToString:@"1 hour, 2 minutes, and 3 seconds"]);

    // Reference date round-trips and clears to nil.
    [_formatter setReferenceDate:refDate(0)];
    check([[_formatter referenceDate]
        timeIntervalSinceReferenceDate] == 0);
    [_formatter setReferenceDate:nil];
    check([_formatter referenceDate] == nil);

    // Calendar round-trips.
    [_formatter setCalendar:
        [NSCalendar calendarWithIdentifier:@"gregorian"]];
    check([[[_formatter calendar] calendarIdentifier]
        isEqualToString:@"gregorian"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Styles Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // stringForObjectValue: takes NSDateComponents only;
    // nil and other classes answer nil. Nil dates and
    // nil components answer nil too.
    check([[_formatter stringForObjectValue:_components]
        isEqualToString:@"1 hour, 2 minutes, and 3 seconds"]);
    check([_formatter stringForObjectValue:nil] == nil);
    check([_formatter stringForObjectValue:@"1 hour"] == nil);
    check([_formatter stringForObjectValue:refDate(0)] == nil);
    check([_formatter stringFromDateComponents:nil] == nil);
    check([_formatter stringFromDate:nil
                              toDate:refDate(3723)] == nil);
    check([_formatter stringFromDate:refDate(0)
                              toDate:nil] == nil);
    check([NSDateComponentsFormatter
        localizedStringFromDateComponents:nil
        unitsStyle:NSDateComponentsFormatterUnitsStyleFull]
        == nil);

    // Copy is distinct and independent.
    NSDateComponentsFormatter *copy = [_formatter copy];
    check(copy != _formatter);
    check([[copy stringFromTimeInterval:3600]
        isEqualToString:@"1 hour"]);
    [copy setUnitsStyle:
        NSDateComponentsFormatterUnitsStyleAbbreviated];
    check([_formatter unitsStyle] ==
        NSDateComponentsFormatterUnitsStyleFull);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateComponentsFormatAppDelegate : NSObject {
    UIWindow *_window;
    GateComponentsFormatViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateComponentsFormatAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateComponentsFormatViewController alloc] init];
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
                [GateComponentsFormatAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
