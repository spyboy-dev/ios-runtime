// App-gate fixture: Measurement. The NSMeasurement, NSUnit
// dimension subclasses and NSMeasurementFormatter shape
// fitness, weather and cooking apps use: unit symbols and
// base units, linear converters, cross-unit conversion
// (length, temperature with its constant, mass, duration),
// canBeConvertedToUnit: across dimensions, adding and
// subtracting in mixed units, value equality and hash
// across units (1 km equals 1000 m), description, copy, the
// formatter at short/medium/long styles with providedUnit,
// naturalScale and temperatureWithoutUnit options, a custom
// number formatter, and a custom dimension built from an
// NSUnitConverterLinear. Host checks exact labels plus
// swatch pixels (red ready, green format, blue custom).
// Every value is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSUnit : NSObject
- (id)initWithSymbol:(NSString *)symbol;
- (NSString *)symbol;
@end

@interface NSUnitConverter : NSObject
- (double)baseUnitValueFromValue:(double)value;
- (double)valueFromBaseUnitValue:(double)baseUnitValue;
@end

@interface NSUnitConverterLinear : NSUnitConverter
- (id)initWithCoefficient:(double)coefficient
                 constant:(double)constant;
- (double)coefficient;
- (double)constant;
@end

@interface NSDimension : NSUnit
- (id)initWithSymbol:(NSString *)symbol
           converter:(NSUnitConverter *)converter;
- (NSUnitConverter *)converter;
- (NSDimension *)baseUnit;
@end

@interface NSUnitLength : NSDimension
+ (NSUnitLength *)kilometers;
+ (NSUnitLength *)meters;
+ (NSUnitLength *)centimeters;
+ (NSUnitLength *)feet;
+ (NSUnitLength *)miles;
@end

@interface NSUnitMass : NSDimension
+ (NSUnitMass *)kilograms;
+ (NSUnitMass *)grams;
+ (NSUnitMass *)pounds;
@end

@interface NSUnitDuration : NSDimension
+ (NSUnitDuration *)hours;
+ (NSUnitDuration *)minutes;
+ (NSUnitDuration *)seconds;
@end

@interface NSUnitTemperature : NSDimension
+ (NSUnitTemperature *)kelvin;
+ (NSUnitTemperature *)celsius;
+ (NSUnitTemperature *)fahrenheit;
@end

@interface NSMeasurement : NSObject
- (id)initWithValue:(double)value unit:(NSUnit *)unit;
- (double)doubleValue;
- (NSUnit *)unit;
- (BOOL)canBeConvertedToUnit:(NSUnit *)unit;
- (NSMeasurement *)measurementByConvertingToUnit:(NSUnit *)unit;
- (NSMeasurement *)addingMeasurement:(NSMeasurement *)measurement;
- (NSMeasurement *)subtractingMeasurement:(NSMeasurement *)measurement;
- (id)copy;
@end

@interface NSLocale (GateMeasurement)
+ (NSLocale *)localeWithLocaleIdentifier:(NSString *)identifier;
- (NSString *)localeIdentifier;
@end

@interface NSNumberFormatter : NSObject
- (void)setMaximumFractionDigits:(NSUInteger)value;
- (void)setMinimumFractionDigits:(NSUInteger)value;
@end

@interface NSMeasurementFormatter : NSObject
- (NSString *)stringFromMeasurement:(NSMeasurement *)measurement;
- (NSString *)stringFromUnit:(NSUnit *)unit;
- (NSInteger)unitStyle;
- (void)setUnitStyle:(NSInteger)style;
- (NSUInteger)unitOptions;
- (void)setUnitOptions:(NSUInteger)options;
- (NSNumberFormatter *)numberFormatter;
- (void)setNumberFormatter:(NSNumberFormatter *)formatter;
- (NSLocale *)locale;
- (void)setLocale:(NSLocale *)locale;
@end

enum {
    GateUnitStyleShort = 1,
    GateUnitStyleMedium = 2,
    GateUnitStyleLong = 3,
    GateProvidedUnit = 1,
    GateNaturalScale = 2,
    GateTemperatureWithoutUnit = 4,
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

static BOOL closeTo(double a, double b) {
    double d = a - b;
    return d < 0.0001 && d > -0.0001;
}

static NSMeasurement *gateMeasure(double value, NSUnit *unit) {
    return [[NSMeasurement alloc] initWithValue:value unit:unit];
}

@interface GateMeasurementViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)formatTapped:(UIButton *)sender;
- (void)customTapped:(UIButton *)sender;
@end

@implementation GateMeasurementViewController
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
    [title setText:@"Measurement"];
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

    [self buttonWithTitle:@"Format" x:60
        action:@selector(formatTapped:) inView:view];
    [self buttonWithTitle:@"Custom" x:220
        action:@selector(customTapped:) inView:view];

    // Symbols, base units and value equality of units: two
    // kilometers units are the same unit, hash included.
    NSUnitLength *km = [NSUnitLength kilometers];
    NSUnitLength *m = [NSUnitLength meters];
    check([[km symbol] isEqualToString:@"km"]);
    check([[m symbol] isEqualToString:@"m"]);
    check([[[km baseUnit] symbol] isEqualToString:@"m"]);
    check([[km baseUnit] isEqual:m]);
    check([[km baseUnit] hash] == [m hash]);
    check([km isEqual:[NSUnitLength kilometers]]);
    check([km hash] == [[NSUnitLength kilometers] hash]);
    check(![km isEqual:m]);
    check([[km description] containsString:@"km"]);
    check([[[[NSUnitTemperature celsius] baseUnit] symbol]
        isEqualToString:@"K"]);
    check([[[[NSUnitMass pounds] baseUnit] symbol]
        isEqualToString:@"kg"]);
    check([[[[NSUnitDuration hours] baseUnit] symbol]
        isEqualToString:@"s"]);

    // The linear converter behind a unit.
    NSUnitConverter *converter = [km converter];
    check(closeTo([converter baseUnitValueFromValue:2], 2000));
    check(closeTo([converter valueFromBaseUnitValue:2000], 2));

    // Conversions, temperature carrying its constant.
    NSMeasurement *distance = gateMeasure(1500, m);
    check(closeTo([distance doubleValue], 1500));
    check([[distance unit] isEqual:m]);
    NSMeasurement *inKm =
        [distance measurementByConvertingToUnit:km];
    check(closeTo([inKm doubleValue], 1.5));
    check([[inKm unit] isEqual:km]);
    check(closeTo([[gateMeasure(1, [NSUnitLength miles])
        measurementByConvertingToUnit:m] doubleValue], 1609.344));
    check(closeTo([[gateMeasure(100, [NSUnitTemperature celsius])
        measurementByConvertingToUnit:[NSUnitTemperature fahrenheit]]
        doubleValue], 212));
    check(closeTo([[gateMeasure(0, [NSUnitTemperature celsius])
        measurementByConvertingToUnit:[NSUnitTemperature kelvin]]
        doubleValue], 273.15));
    check(closeTo([[gateMeasure(32, [NSUnitTemperature fahrenheit])
        measurementByConvertingToUnit:[NSUnitTemperature celsius]]
        doubleValue], 0));
    check(closeTo([[gateMeasure(1, [NSUnitMass pounds])
        measurementByConvertingToUnit:[NSUnitMass grams]]
        doubleValue], 453.59237));
    check(closeTo([[gateMeasure(2, [NSUnitDuration hours])
        measurementByConvertingToUnit:[NSUnitDuration minutes]]
        doubleValue], 120));

    // Only the same dimension converts.
    check([distance canBeConvertedToUnit:km]);
    check(![distance canBeConvertedToUnit:[NSUnitMass kilograms]]);
    check(![distance canBeConvertedToUnit:
        [NSUnitTemperature celsius]]);

    // Mixed-unit arithmetic keeps the receiver unit.
    NSMeasurement *sum = [gateMeasure(1, km)
        addingMeasurement:gateMeasure(500, m)];
    check(closeTo([sum doubleValue], 1.5));
    check([[sum unit] isEqual:km]);
    NSMeasurement *diff = [gateMeasure(2, km)
        subtractingMeasurement:gateMeasure(500, m)];
    check(closeTo([diff doubleValue], 1.5));

    // Value equality crosses units; hash agrees.
    NSMeasurement *oneKm = gateMeasure(1, km);
    NSMeasurement *thousandM = gateMeasure(1000, m);
    check([oneKm isEqual:thousandM]);
    check([oneKm hash] == [thousandM hash]);
    check(![oneKm isEqual:gateMeasure(999, m)]);
    check(![oneKm isEqual:gateMeasure(1, [NSUnitMass kilograms])]);
    check([[oneKm description] containsString:@"km"]);
    id copied = [oneKm copy];
    check([copied isEqual:oneKm]);
    check([copied hash] == [oneKm hash]);

    [_stateLabel setText:gateLabel(@"Measurement Ready")];
}

- (void)formatTapped:(UIButton *)sender {
    NSUnitLength *km = [NSUnitLength kilometers];
    NSUnitLength *m = [NSUnitLength meters];
    NSMeasurementFormatter *formatter =
        [[NSMeasurementFormatter alloc] init];

    // Defaults: medium style, no options, en locale kept.
    check([formatter unitStyle] == GateUnitStyleMedium);
    check([formatter unitOptions] == 0);
    [formatter setLocale:
        [NSLocale localeWithLocaleIdentifier:@"en_US"]];
    check([[[formatter locale] localeIdentifier]
        isEqualToString:@"en_US"]);

    // Provided unit: the value stays in kilometers at every
    // style; medium is the symbol, long spells it out and
    // singularizes one.
    [formatter setUnitOptions:GateProvidedUnit];
    check([[formatter stringFromMeasurement:gateMeasure(1.5, km)]
        containsString:@"km"]);
    check([[formatter stringFromMeasurement:gateMeasure(1.5, km)]
        containsString:@"1.5"]);
    [formatter setUnitStyle:GateUnitStyleLong];
    check([[formatter stringFromMeasurement:gateMeasure(1.5, km)]
        containsString:@"kilometers"]);
    check([[formatter stringFromMeasurement:gateMeasure(1, km)]
        containsString:@"kilometer"]);
    check(![[formatter stringFromMeasurement:gateMeasure(1, km)]
        containsString:@"kilometers"]);
    check([[formatter stringFromUnit:km]
        containsString:@"kilometers"]);
    [formatter setUnitStyle:GateUnitStyleShort];
    check([[formatter stringFromMeasurement:gateMeasure(1.5, km)]
        containsString:@"km"]);
    check([[formatter stringFromUnit:m] containsString:@"m"]);

    // Natural scale picks a readable unit: 1500 m is 1.5 km.
    [formatter setUnitStyle:GateUnitStyleMedium];
    [formatter setUnitOptions:GateNaturalScale];
    NSString *natural =
        [formatter stringFromMeasurement:gateMeasure(1500, m)];
    check([natural containsString:@"1.5"]);
    check([natural containsString:@"km"]);

    // Temperature without unit drops only temperature units.
    [formatter setUnitOptions:
        GateProvidedUnit | GateTemperatureWithoutUnit];
    NSString *temp = [formatter stringFromMeasurement:
        gateMeasure(21, [NSUnitTemperature celsius])];
    check([temp containsString:@"21"]);
    check(![temp containsString:@"°"]);
    NSString *stillKm =
        [formatter stringFromMeasurement:gateMeasure(3, km)];
    check([stillKm containsString:@"km"]);

    // A custom number formatter bounds the fraction digits.
    NSNumberFormatter *numbers = [[NSNumberFormatter alloc] init];
    [numbers setMaximumFractionDigits:0];
    [numbers setMinimumFractionDigits:0];
    [formatter setNumberFormatter:numbers];
    check([formatter numberFormatter] == numbers);
    [formatter setUnitOptions:GateProvidedUnit];
    NSString *rounded =
        [formatter stringFromMeasurement:gateMeasure(1.6, km)];
    check([rounded containsString:@"2"]);
    check(![rounded containsString:@"1.6"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Format Done")];
}

- (void)customTapped:(UIButton *)sender {
    // A custom dimension from a linear converter: one
    // "double-meter" is two meters.
    NSUnitConverterLinear *converter = [[NSUnitConverterLinear alloc]
        initWithCoefficient:2 constant:0];
    check(closeTo([converter coefficient], 2));
    check(closeTo([converter constant], 0));
    check(closeTo([converter baseUnitValueFromValue:3], 6));
    check(closeTo([converter valueFromBaseUnitValue:6], 3));

    NSUnitLength *doubleMeter = [[NSUnitLength alloc]
        initWithSymbol:@"dm2" converter:converter];
    check([[doubleMeter symbol] isEqualToString:@"dm2"]);
    check(closeTo([[doubleMeter converter]
        baseUnitValueFromValue:3], 6));
    NSMeasurement *custom = gateMeasure(3, doubleMeter);
    check([custom canBeConvertedToUnit:[NSUnitLength meters]]);
    check(closeTo([[custom measurementByConvertingToUnit:
        [NSUnitLength meters]] doubleValue], 6));
    check([custom isEqual:gateMeasure(6, [NSUnitLength meters])]);

    // A plain symbol-only unit measures and compares by
    // symbol, and converts only to itself.
    NSUnit *widgets = [[NSUnit alloc] initWithSymbol:@"widget"];
    check([[widgets symbol] isEqualToString:@"widget"]);
    NSMeasurement *count = gateMeasure(4, widgets);
    check([count canBeConvertedToUnit:
        [[NSUnit alloc] initWithSymbol:@"widget"]]);
    check(![count canBeConvertedToUnit:[NSUnitLength meters]]);
    check([count isEqual:gateMeasure(4,
        [[NSUnit alloc] initWithSymbol:@"widget"])]);
    check(![count isEqual:gateMeasure(4,
        [[NSUnit alloc] initWithSymbol:@"gadget"])]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Custom Done")];
}
@end

@interface GateMeasurementAppDelegate : NSObject {
    UIWindow *_window;
    GateMeasurementViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateMeasurementAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateMeasurementViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateMeasurementAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
