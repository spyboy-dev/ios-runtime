// App-gate fixture: Energy. The NSEnergyFormatter shape
// fitness and nutrition apps use: joules under a
// kilojoule and kilojoules at and above, value in a named
// unit converting through joules, short/medium symbols
// and long words singular at exactly one, food energy in
// Calories, unitStringFromJoules:usedUnit: naming the
// picked unit through the out-pointer,
// stringForObjectValue: NSNumber-only, parsing answering
// NO with an error description, a stable default number
// formatter whose edits stick, distinct independent
// copies. Host checks exact labels plus swatch pixels
// (red ready, green units, blue edges). Every value is
// fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSNumberFormatter : NSObject
- (void)setMaximumFractionDigits:(NSUInteger)value;
- (void)setMinimumFractionDigits:(NSUInteger)value;
@end

enum {
    GateUnitJoule = 0,
    GateUnitKilojoule = 1,
    GateUnitCalorie = 2,
    GateUnitKilocalorie = 3,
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

@interface GateEnergyViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSEnergyFormatter *_formatter;
}
- (void)unitsTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateEnergyViewController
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
    [title setText:@"Energy"];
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

    _formatter = [[NSEnergyFormatter alloc] init];
    // Defaults: medium style, not food energy.
    check([_formatter unitStyle] == GateStyleMedium);
    check([_formatter isForFoodEnergyUse] == NO);
    check([[_formatter stringFromJoules:500]
        isEqualToString:@"500 J"]);
    check([[_formatter stringFromJoules:1500]
        isEqualToString:@"1.5 kJ"]);

    [_stateLabel setText:gateLabel(@"Energy Ready")];
}

- (void)unitsTapped:(UIButton *)sender {
    // Joules under a kilojoule, kilojoules at and above,
    // grouping and sign preserved.
    check([[_formatter stringFromJoules:0]
        isEqualToString:@"0 J"]);
    check([[_formatter stringFromJoules:999]
        isEqualToString:@"999 J"]);
    check([[_formatter stringFromJoules:1000]
        isEqualToString:@"1 kJ"]);
    check([[_formatter stringFromJoules:8368]
        isEqualToString:@"8.37 kJ"]);
    check([[_formatter stringFromJoules:-2500]
        isEqualToString:@"-2.5 kJ"]);
    check([[_formatter stringFromJoules:4184000]
        isEqualToString:@"4,184 kJ"]);

    // A value in a named unit converts through joules.
    check([[_formatter stringFromValue:250
        unit:GateUnitJoule] isEqualToString:@"250 J"]);
    check([[_formatter stringFromValue:1.5
        unit:GateUnitKilojoule] isEqualToString:@"1.5 kJ"]);
    check([[_formatter stringFromValue:500
        unit:GateUnitCalorie] isEqualToString:@"2.09 kJ"]);
    check([[_formatter stringFromValue:2
        unit:GateUnitKilocalorie] isEqualToString:@"8.37 kJ"]);

    // Long style reads words, singular at exactly one;
    // short style reads the symbol like medium.
    [_formatter setUnitStyle:GateStyleLong];
    check([[_formatter stringFromJoules:1]
        isEqualToString:@"1 joule"]);
    check([[_formatter stringFromJoules:2]
        isEqualToString:@"2 joules"]);
    check([[_formatter stringFromJoules:1000]
        isEqualToString:@"1 kilojoule"]);
    check([[_formatter stringFromJoules:2000]
        isEqualToString:@"2 kilojoules"]);
    check([[_formatter unitStringFromValue:1
        unit:GateUnitCalorie] isEqualToString:@"calorie"]);
    check([[_formatter unitStringFromValue:2
        unit:GateUnitKilocalorie]
        isEqualToString:@"kilocalories"]);
    [_formatter setUnitStyle:GateStyleShort];
    check([[_formatter stringFromJoules:1500]
        isEqualToString:@"1.5 kJ"]);
    [_formatter setUnitStyle:GateStyleMedium];

    // Food energy always reads in Calories.
    [_formatter setForFoodEnergyUse:YES];
    check([_formatter isForFoodEnergyUse] == YES);
    check([[_formatter stringFromJoules:4184]
        isEqualToString:@"1 Cal"]);
    check([[_formatter stringFromJoules:8368]
        isEqualToString:@"2 Cal"]);
    check([[_formatter stringFromJoules:418.4]
        isEqualToString:@"0.1 Cal"]);
    [_formatter setUnitStyle:GateStyleLong];
    check([[_formatter stringFromJoules:4184]
        isEqualToString:@"1 Calorie"]);
    check([[_formatter stringFromJoules:8368]
        isEqualToString:@"2 Calories"]);
    [_formatter setUnitStyle:GateStyleMedium];

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Units Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // unitStringFromJoules:usedUnit: names the picked
    // unit and writes it through the out-pointer.
    NSInteger used = -1;
    check([[_formatter unitStringFromJoules:4184
        usedUnit:&used] isEqualToString:@"Cal"]);
    check(used == GateUnitKilocalorie);
    [_formatter setForFoodEnergyUse:NO];
    used = -1;
    check([[_formatter unitStringFromJoules:500
        usedUnit:&used] isEqualToString:@"J"]);
    check(used == GateUnitJoule);
    used = -1;
    check([[_formatter unitStringFromJoules:1500
        usedUnit:&used] isEqualToString:@"kJ"]);
    check(used == GateUnitKilojoule);
    check([[_formatter unitStringFromJoules:1500
        usedUnit:(NSInteger *)0] isEqualToString:@"kJ"]);

    // stringForObjectValue: takes an NSNumber of joules
    // only; nil and other classes answer nil.
    check([[_formatter stringForObjectValue:
        [NSNumber numberWithDouble:1500]]
        isEqualToString:@"1.5 kJ"]);
    check([_formatter stringForObjectValue:nil] == nil);
    check([_formatter stringForObjectValue:@"1500"] == nil);

    // Parsing is unsupported: NO, with an error
    // description filled in.
    id parsed = nil;
    NSString *error = nil;
    check([_formatter getObjectValue:&parsed
        forString:@"1.5 kJ" errorDescription:&error] == NO);
    check(error != nil);

    // The default number formatter is stable and edits
    // through the getter stick.
    NSNumberFormatter *numberFormatter =
        [_formatter numberFormatter];
    check(numberFormatter != nil);
    check([_formatter numberFormatter] == numberFormatter);
    [numberFormatter setMaximumFractionDigits:0];
    check([[_formatter stringFromJoules:8368]
        isEqualToString:@"8 kJ"]);
    [numberFormatter setMinimumFractionDigits:2];
    [numberFormatter setMaximumFractionDigits:2];
    check([[_formatter stringFromJoules:1500]
        isEqualToString:@"1.50 kJ"]);

    // Copies are distinct, keep the number formatter,
    // and edits do not leak back.
    NSEnergyFormatter *copy = [_formatter copy];
    check(copy != _formatter);
    check([copy numberFormatter] == numberFormatter);
    [copy setForFoodEnergyUse:YES];
    check([_formatter isForFoodEnergyUse] == NO);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateEnergyAppDelegate : NSObject {
    UIWindow *_window;
    GateEnergyViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateEnergyAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateEnergyViewController alloc] init];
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
                [GateEnergyAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
