// App-gate fixture: Mass. The NSMassFormatter shape
// fitness and health apps use: grams under a
// kilogram and kilograms at and above, value in a named
// unit converting through kilograms, short/medium symbols
// and long words singular at exactly one, person mass in
// pounds, unitStringFromKilograms:usedUnit: naming the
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
    GateUnitGram = 0,
    GateUnitKilogram = 1,
    GateUnitOunce = 2,
    GateUnitPound = 3,
    GateUnitStone = 4,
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

@interface GateMassViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSMassFormatter *_formatter;
}
- (void)unitsTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateMassViewController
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
    [title setText:@"Mass"];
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

    _formatter = [[NSMassFormatter alloc] init];
    // Defaults: medium style, not person mass.
    check([_formatter unitStyle] == GateStyleMedium);
    check([_formatter isForPersonMassUse] == NO);
    check([[_formatter stringFromKilograms:0.5]
        isEqualToString:@"500 g"]);
    check([[_formatter stringFromKilograms:1.5]
        isEqualToString:@"1.5 kg"]);

    [_stateLabel setText:gateLabel(@"Mass Ready")];
}

- (void)unitsTapped:(UIButton *)sender {
    // Grams under a kilogram, kilograms at and above,
    // grouping and sign preserved.
    check([[_formatter stringFromKilograms:0]
        isEqualToString:@"0 g"]);
    check([[_formatter stringFromKilograms:0.999]
        isEqualToString:@"999 g"]);
    check([[_formatter stringFromKilograms:1]
        isEqualToString:@"1 kg"]);
    check([[_formatter stringFromKilograms:-2.5]
        isEqualToString:@"-2.5 kg"]);
    check([[_formatter stringFromKilograms:1234]
        isEqualToString:@"1,234 kg"]);

    // A value in a named unit converts through kilograms.
    check([[_formatter stringFromValue:250
        unit:GateUnitGram] isEqualToString:@"250 g"]);
    check([[_formatter stringFromValue:1.5
        unit:GateUnitKilogram] isEqualToString:@"1.5 kg"]);
    check([[_formatter stringFromValue:32
        unit:GateUnitOunce] isEqualToString:@"907.18 g"]);
    check([[_formatter stringFromValue:2
        unit:GateUnitPound] isEqualToString:@"907.18 g"]);
    check([[_formatter stringFromValue:1
        unit:GateUnitStone] isEqualToString:@"6.35 kg"]);
    check([[_formatter stringFromValue:100
        unit:GateUnitPound] isEqualToString:@"45.36 kg"]);

    // Long style reads words, singular at exactly one;
    // short style reads the symbol like medium.
    [_formatter setUnitStyle:GateStyleLong];
    check([[_formatter stringFromKilograms:0.001]
        isEqualToString:@"1 gram"]);
    check([[_formatter stringFromKilograms:0.002]
        isEqualToString:@"2 grams"]);
    check([[_formatter stringFromKilograms:1]
        isEqualToString:@"1 kilogram"]);
    check([[_formatter stringFromKilograms:2]
        isEqualToString:@"2 kilograms"]);
    check([[_formatter unitStringFromValue:1
        unit:GateUnitOunce] isEqualToString:@"ounce"]);
    check([[_formatter unitStringFromValue:2
        unit:GateUnitPound] isEqualToString:@"pounds"]);
    check([[_formatter unitStringFromValue:1
        unit:GateUnitStone] isEqualToString:@"stone"]);
    [_formatter setUnitStyle:GateStyleShort];
    check([[_formatter stringFromKilograms:1.5]
        isEqualToString:@"1.5 kg"]);
    [_formatter setUnitStyle:GateStyleMedium];

    // Person mass always reads in pounds.
    [_formatter setForPersonMassUse:YES];
    check([_formatter isForPersonMassUse] == YES);
    check([[_formatter stringFromKilograms:70]
        isEqualToString:@"154.32 lb"]);
    check([[_formatter stringFromKilograms:0.45359237]
        isEqualToString:@"1 lb"]);
    check([[_formatter stringFromKilograms:0]
        isEqualToString:@"0 lb"]);
    [_formatter setUnitStyle:GateStyleLong];
    check([[_formatter stringFromKilograms:0.45359237]
        isEqualToString:@"1 pound"]);
    check([[_formatter stringFromKilograms:0.90718474]
        isEqualToString:@"2 pounds"]);
    [_formatter setUnitStyle:GateStyleMedium];

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Units Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // unitStringFromKilograms:usedUnit: names the picked
    // unit and writes it through the out-pointer.
    NSInteger used = -1;
    check([[_formatter unitStringFromKilograms:70
        usedUnit:&used] isEqualToString:@"lb"]);
    check(used == GateUnitPound);
    [_formatter setForPersonMassUse:NO];
    used = -1;
    check([[_formatter unitStringFromKilograms:0.5
        usedUnit:&used] isEqualToString:@"g"]);
    check(used == GateUnitGram);
    used = -1;
    check([[_formatter unitStringFromKilograms:1.5
        usedUnit:&used] isEqualToString:@"kg"]);
    check(used == GateUnitKilogram);
    check([[_formatter unitStringFromKilograms:1.5
        usedUnit:(NSInteger *)0] isEqualToString:@"kg"]);

    // stringForObjectValue: takes an NSNumber of
    // kilograms only; nil and other classes answer nil.
    check([[_formatter stringForObjectValue:
        [NSNumber numberWithDouble:1.5]]
        isEqualToString:@"1.5 kg"]);
    check([_formatter stringForObjectValue:nil] == nil);
    check([_formatter stringForObjectValue:@"1.5"] == nil);

    // Parsing is unsupported: NO, with an error
    // description filled in.
    id parsed = nil;
    NSString *error = nil;
    check([_formatter getObjectValue:&parsed
        forString:@"1.5 kg" errorDescription:&error] == NO);
    check(error != nil);

    // The default number formatter is stable and edits
    // through the getter stick.
    NSNumberFormatter *numberFormatter =
        [_formatter numberFormatter];
    check(numberFormatter != nil);
    check([_formatter numberFormatter] == numberFormatter);
    [numberFormatter setMaximumFractionDigits:0];
    check([[_formatter stringFromKilograms:1.567]
        isEqualToString:@"2 kg"]);
    [numberFormatter setMinimumFractionDigits:2];
    [numberFormatter setMaximumFractionDigits:2];
    check([[_formatter stringFromKilograms:1.5]
        isEqualToString:@"1.50 kg"]);

    // Copies are distinct, keep the number formatter,
    // and edits do not leak back.
    NSMassFormatter *copy = [_formatter copy];
    check(copy != _formatter);
    check([copy numberFormatter] == numberFormatter);
    [copy setForPersonMassUse:YES];
    check([_formatter isForPersonMassUse] == NO);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateMassAppDelegate : NSObject {
    UIWindow *_window;
    GateMassViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateMassAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateMassViewController alloc] init];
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
                [GateMassAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
