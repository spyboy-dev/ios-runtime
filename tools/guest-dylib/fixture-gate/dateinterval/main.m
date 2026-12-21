// App-gate fixture: DateInterval. The NSDateInterval
// shape calendar and scheduling apps use: closed bounds
// with inclusive endpoints, overlap and touching
// intersections, zero-duration instants, start-then-
// duration compare, Swift-name aliases, value equality
// and hash, distinct copy, nil answers. Host checks exact
// labels plus swatch pixels (red ready, green overlap,
// blue edges). Every instant is fixed except the default
// init start, checked against the current date.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSDate (GateDateInterval)
+ (NSDate *)dateWithTimeIntervalSinceReferenceDate:
    (NSTimeInterval)interval;
- (NSTimeInterval)timeIntervalSinceReferenceDate;
- (NSTimeInterval)timeIntervalSinceDate:(NSDate *)date;
- (BOOL)isEqualToDate:(NSDate *)date;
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

@interface GateDateIntervalViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSDateInterval *_interval;
}
- (void)overlapTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateDateIntervalViewController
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
    [title setText:@"DateInterval"];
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

    [self buttonWithTitle:@"Overlap" x:60
        action:@selector(overlapTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    // [0, 3600] since the reference date.
    _interval = [[NSDateInterval alloc]
        initWithStartDate:refDate(0) duration:3600];
    check([[_interval startDate]
        timeIntervalSinceReferenceDate] == 0);
    check([[_interval endDate]
        timeIntervalSinceReferenceDate] == 3600);
    check([_interval duration] == 3600);

    // The end-date initializer and both Swift-name
    // initializers build the same interval.
    NSDateInterval *byEnd = [[NSDateInterval alloc]
        initWithStartDate:refDate(0) endDate:refDate(3600)];
    NSDateInterval *byAlias = [[NSDateInterval alloc]
        initWithStart:refDate(0) duration:3600];
    NSDateInterval *byAliasEnd = [[NSDateInterval alloc]
        initWithStart:refDate(0) end:refDate(3600)];
    check([_interval isEqualToDateInterval:byEnd]);
    check([_interval isEqualTo:byAlias]);
    check([_interval isEqual:byAliasEnd]);
    check([_interval hash] == [byEnd hash]);
    check(![_interval isEqualToDateInterval:
        [[NSDateInterval alloc]
            initWithStartDate:refDate(0) duration:60]]);

    // Closed bounds: endpoints contained, outside not.
    check(![_interval containsDate:refDate(-1)]);
    check([_interval containsDate:refDate(0)]);
    check([_interval contains:refDate(1800)]);
    check([_interval containsDate:refDate(3600)]);
    check(![_interval containsDate:refDate(3601)]);

    // Default init: zero duration starting near now.
    NSDateInterval *fresh = [[NSDateInterval alloc] init];
    check([fresh duration] == 0);
    check([[fresh startDate] isEqualToDate:[fresh endDate]]);
    NSTimeInterval drift = [[fresh startDate]
        timeIntervalSinceDate:[NSDate date]];
    check(drift > -60 && drift < 60);

    [_stateLabel setText:gateLabel(@"Interval Ready")];
}

- (void)overlapTapped:(UIButton *)sender {
    NSDateInterval *overlap = [[NSDateInterval alloc]
        initWithStartDate:refDate(1800) duration:3600];
    NSDateInterval *touching = [[NSDateInterval alloc]
        initWithStartDate:refDate(3600) duration:3600];
    NSDateInterval *disjoint = [[NSDateInterval alloc]
        initWithStartDate:refDate(7201) duration:60];
    check([_interval intersectsDateInterval:overlap]);
    check([_interval intersects:touching]);
    check(![_interval intersectsDateInterval:disjoint]);

    // Overlap cuts to [1800, 3600]; touching cuts to a
    // zero-duration instant, not nil; disjoint is nil.
    NSDateInterval *cut =
        [_interval intersectionWith:overlap];
    check(cut != nil);
    check([[cut startDate]
        timeIntervalSinceReferenceDate] == 1800);
    check([[cut endDate]
        timeIntervalSinceReferenceDate] == 3600);
    check([cut duration] == 1800);
    NSDateInterval *point =
        [_interval intersectionWithDateInterval:touching];
    check(point != nil);
    check([point duration] == 0);
    check([[point startDate]
        timeIntervalSinceReferenceDate] == 3600);
    check([_interval intersectionWith:disjoint] == nil);

    // Compare: start date first, then duration.
    NSDateInterval *shorter = [[NSDateInterval alloc]
        initWithStartDate:refDate(0) duration:60];
    NSDateInterval *later = [[NSDateInterval alloc]
        initWithStartDate:refDate(60) duration:60];
    check([shorter compare:_interval] == -1);
    check([_interval compare:shorter] == 1);
    check([_interval compare:_interval] == 0);
    check([later compare:_interval] == 1);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Overlap Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Zero duration contains only its instant.
    NSDateInterval *zero = [[NSDateInterval alloc]
        initWithStartDate:refDate(100) endDate:refDate(100)];
    check([zero duration] == 0);
    check(![zero containsDate:refDate(99)]);
    check([zero containsDate:refDate(100)]);
    check(![zero containsDate:refDate(101)]);

    // Fractional durations keep their fraction.
    NSDateInterval *fraction = [[NSDateInterval alloc]
        initWithStartDate:refDate(0) duration:0.5];
    check([[fraction endDate]
        timeIntervalSinceReferenceDate] == 0.5);
    check([fraction containsDate:refDate(0.5)]);
    check(![fraction containsDate:refDate(1)]);

    // Nil answers: not equal, no intersect, no cut.
    check(![_interval isEqualToDateInterval:nil]);
    check(![_interval isEqual:nil]);
    check(![_interval intersects:nil]);
    check([_interval intersectionWith:nil] == nil);

    // Copy is a distinct equal interval; description
    // names the class and duration.
    NSDateInterval *copy = [_interval copy];
    check(copy != _interval);
    check([copy isEqualToDateInterval:_interval]);
    check([copy hash] == [_interval hash]);
    check([[_interval description]
        containsString:@"NSDateInterval"]);
    check([[_interval description]
        containsString:@"duration = 3600"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateDateIntervalAppDelegate : NSObject {
    UIWindow *_window;
    GateDateIntervalViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDateIntervalAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDateIntervalViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateDateIntervalAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
