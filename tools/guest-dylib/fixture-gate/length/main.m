// App-gate fixture: Length. The NSLengthFormatter
// shape fitness and health apps use: millimeters under
// a centimeter, centimeters under a meter, meters under
// a kilometer, kilometers at and above, value in a
// named unit converting through meters, short/medium
// symbols and long words singular at exactly one,
// person height in feet and whole inches,
// unitStringFromMeters:usedUnit: naming the picked unit
// through the out-pointer, stringForObjectValue:
// NSNumber-only, parsing answering NO with an error
// description, a stable default number formatter whose
// edits stick, distinct independent copies. Host checks
// exact labels plus swatch pixels (red ready, green
// units, blue edges). Every value is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSNumberFormatter : NSObject
- (void)setMaximumFractionDigits:(NSUInteger)value;
- (void)setMinimumFractionDigits:(NSUInteger)value;
@end

enum {
    GateUnitMillimeter = 0,
    GateUnitCentimeter = 1,
    GateUnitMeter = 2,
    GateUnitKilometer = 3,
    GateUnitInch = 4,
    GateUnitFoot = 5,
    GateUnitYard = 6,
    GateUnitMile = 7,
    GateStyleShort = 1,
    GateStyleMedium = 2,
    GateStyleLong = 3,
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

@interface GateLengthViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSLengthFormatter *_formatter;
}
- (void)unitsTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateLengthViewController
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
    [title setText:@"Length"];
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

    [self buttonWithTitle:@"Units" x:60
        action:@selector(unitsTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    _formatter = [[NSLengthFormatter alloc] init];
    // Defaults: medium style, not person height.
    check([_formatter unitStyle] == GateStyleMedium);
    check([_formatter isForPersonHeightUse] == NO);
    check([[_formatter stringFromMeters:0.5]
        isEqualToString:@"50 cm"]);
    check([[_formatter stringFromMeters:1.5]
        isEqualToString:@"1.5 m"]);

    [_stateLabel setText:gateLabel(@"Length Ready")];
}

- (void)unitsTapped:(UIButton *)sender {
    // Millimeters under a centimeter, centimeters under
    // a meter, meters under a kilometer, kilometers at
    // and above; zero reads meters, grouping and sign
    // preserved.
    check([[_formatter stringFromMeters:0]
        isEqualToString:@"0 m"]);
    check([[_formatter stringFromMeters:0.005]
        isEqualToString:@"5 mm"]);
    check([[_formatter stringFromMeters:0.01]
        isEqualToString:@"1 cm"]);
    check([[_formatter stringFromMeters:0.999]
        isEqualToString:@"99.9 cm"]);
    check([[_formatter stringFromMeters:1]
        isEqualToString:@"1 m"]);
    check([[_formatter stringFromMeters:-2.5]
        isEqualToString:@"-2.5 m"]);
    check([[_formatter stringFromMeters:999]
        isEqualToString:@"999 m"]);
    check([[_formatter stringFromMeters:1000]
        isEqualToString:@"1 km"]);
    check([[_formatter stringFromMeters:1234000]
        isEqualToString:@"1,234 km"]);

    // A value in a named unit converts through meters.
    check([[_formatter stringFromValue:250
        unit:GateUnitMillimeter] isEqualToString:@"25 cm"]);
    check([[_formatter stringFromValue:100
        unit:GateUnitCentimeter] isEqualToString:@"1 m"]);
    check([[_formatter stringFromValue:1.5
        unit:GateUnitMeter] isEqualToString:@"1.5 m"]);
    check([[_formatter stringFromValue:2
        unit:GateUnitKilometer] isEqualToString:@"2 km"]);
    check([[_formatter stringFromValue:12
        unit:GateUnitInch] isEqualToString:@"30.48 cm"]);
    check([[_formatter stringFromValue:1
        unit:GateUnitFoot] isEqualToString:@"30.48 cm"]);
    check([[_formatter stringFromValue:1
        unit:GateUnitYard] isEqualToString:@"91.44 cm"]);
    check([[_formatter stringFromValue:1
        unit:GateUnitMile] isEqualToString:@"1.61 km"]);

    // Long style reads words, singular at exactly one;
    // short style reads the symbol like medium.
    [_formatter setUnitStyle:GateStyleLong];
    check([[_formatter stringFromMeters:0.001]
        isEqualToString:@"1 millimeter"]);
    check([[_formatter stringFromMeters:0.002]
        isEqualToString:@"2 millimeters"]);
    check([[_formatter stringFromMeters:0.01]
        isEqualToString:@"1 centimeter"]);
    check([[_formatter stringFromMeters:1]
        isEqualToString:@"1 meter"]);
    check([[_formatter stringFromMeters:2]
        isEqualToString:@"2 meters"]);
    check([[_formatter stringFromMeters:1000]
        isEqualToString:@"1 kilometer"]);
    check([[_formatter unitStringFromValue:1
        unit:GateUnitInch] isEqualToString:@"inch"]);
    check([[_formatter unitStringFromValue:2
        unit:GateUnitInch] isEqualToString:@"inches"]);
    check([[_formatter unitStringFromValue:1
        unit:GateUnitFoot] isEqualToString:@"foot"]);
    check([[_formatter unitStringFromValue:2
        unit:GateUnitFoot] isEqualToString:@"feet"]);
    check([[_formatter unitStringFromValue:1
        unit:GateUnitYard] isEqualToString:@"yard"]);
    check([[_formatter unitStringFromValue:2
        unit:GateUnitMile] isEqualToString:@"miles"]);
    [_formatter setUnitStyle:GateStyleShort];
    check([[_formatter stringFromMeters:1.5]
        isEqualToString:@"1.5 m"]);
    [_formatter setUnitStyle:GateStyleMedium];

    // Person height reads feet and whole inches,
    // rounding carrying into the next foot.
    [_formatter setForPersonHeightUse:YES];
    check([_formatter isForPersonHeightUse] == YES);
    check([[_formatter stringFromMeters:1.75]
        isEqualToString:@"5\u2032 9\u2033"]);
    check([[_formatter stringFromMeters:1.8288]
        isEqualToString:@"6\u2032 0\u2033"]);
    check([[_formatter stringFromMeters:1.828]
        isEqualToString:@"6\u2032 0\u2033"]);
    check([[_formatter stringFromMeters:0]
        isEqualToString:@"0\u2032 0\u2033"]);
    check([[_formatter stringFromMeters:-1.75]
        isEqualToString:@"-5\u2032 9\u2033"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Units Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // unitStringFromMeters:usedUnit: names the picked
    // unit and writes it through the out-pointer.
    NSInteger used = -1;
    check([[_formatter unitStringFromMeters:1.75
        usedUnit:&used] isEqualToString:@"ft"]);
    check(used == GateUnitFoot);
    [_formatter setForPersonHeightUse:NO];
    used = -1;
    check([[_formatter unitStringFromMeters:0.005
        usedUnit:&used] isEqualToString:@"mm"]);
    check(used == GateUnitMillimeter);
    used = -1;
    check([[_formatter unitStringFromMeters:0.5
        usedUnit:&used] isEqualToString:@"cm"]);
    check(used == GateUnitCentimeter);
    used = -1;
    check([[_formatter unitStringFromMeters:1.5
        usedUnit:&used] isEqualToString:@"m"]);
    check(used == GateUnitMeter);
    used = -1;
    check([[_formatter unitStringFromMeters:1500
        usedUnit:&used] isEqualToString:@"km"]);
    check(used == GateUnitKilometer);
    check([[_formatter unitStringFromMeters:1.5
        usedUnit:(NSInteger *)0] isEqualToString:@"m"]);

    // stringForObjectValue: takes an NSNumber of meters
    // only; nil and other classes answer nil.
    check([[_formatter stringForObjectValue:
        [NSNumber numberWithDouble:1.5]]
        isEqualToString:@"1.5 m"]);
    check([_formatter stringForObjectValue:nil] == nil);
    check([_formatter stringForObjectValue:@"1.5"] == nil);

    // Parsing is unsupported: NO, with an error
    // description filled in.
    id parsed = nil;
    NSString *error = nil;
    check([_formatter getObjectValue:&parsed
        forString:@"1.5 m" errorDescription:&error] == NO);
    check(error != nil);

    // The default number formatter is stable and edits
    // through the getter stick.
    NSNumberFormatter *numberFormatter =
        [_formatter numberFormatter];
    check(numberFormatter != nil);
    check([_formatter numberFormatter] == numberFormatter);
    [numberFormatter setMaximumFractionDigits:0];
    check([[_formatter stringFromMeters:1.567]
        isEqualToString:@"2 m"]);
    [numberFormatter setMinimumFractionDigits:2];
    [numberFormatter setMaximumFractionDigits:2];
    check([[_formatter stringFromMeters:1.5]
        isEqualToString:@"1.50 m"]);

    // Copies are distinct, keep the number formatter,
    // and edits do not leak back.
    NSLengthFormatter *copy = [_formatter copy];
    check(copy != _formatter);
    check([copy numberFormatter] == numberFormatter);
    [copy setForPersonHeightUse:YES];
    check([_formatter isForPersonHeightUse] == NO);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateLengthAppDelegate : NSObject {
    UIWindow *_window;
    GateLengthViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateLengthAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateLengthViewController alloc] init];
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
                [GateLengthAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
