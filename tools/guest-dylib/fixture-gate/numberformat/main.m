// App-gate fixture: NumberFormat. The NSNumberFormatter
// shape nearly every real app uses for prices, counts and
// percentages: decimal grouping in en_US (3s) and en_IN
// (3 then 2s), currency following the locale (USD, INR)
// with two fraction digits, percent with zero then one
// fraction digit, explicit fraction bounds including 0,
// signed rounding modes (halfEven, ceiling, floor,
// halfUp), grouping off, and parse round-trips back to
// the exact value with invalid text returning nil. Host
// checks exact labels plus swatch pixels (red ready/parse,
// green money, blue percent). Every value is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSLocale (GateNumberFormat)
+ (NSLocale *)localeWithLocaleIdentifier:(NSString *)identifier;
- (NSString *)localeIdentifier;
@end

@interface NSNumberFormatter : NSObject
+ (NSString *)localizedStringFromNumber:(NSNumber *)number
                            numberStyle:(NSUInteger)style;
- (NSString *)stringFromNumber:(NSNumber *)number;
- (NSNumber *)numberFromString:(NSString *)string;
- (NSUInteger)numberStyle;
- (void)setNumberStyle:(NSUInteger)style;
- (NSLocale *)locale;
- (void)setLocale:(NSLocale *)locale;
- (NSUInteger)minimumFractionDigits;
- (void)setMinimumFractionDigits:(NSUInteger)value;
- (NSUInteger)maximumFractionDigits;
- (void)setMaximumFractionDigits:(NSUInteger)value;
- (BOOL)usesGroupingSeparator;
- (void)setUsesGroupingSeparator:(BOOL)value;
- (NSUInteger)groupingSize;
- (NSUInteger)secondaryGroupingSize;
- (NSString *)currencyCode;
- (NSString *)currencySymbol;
- (void)setCurrencyCode:(NSString *)code;
- (NSUInteger)roundingMode;
- (void)setRoundingMode:(NSUInteger)mode;
@end

enum {
    GateStyleDecimal = 1,
    GateStyleCurrency = 2,
    GateStylePercent = 3,
};

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
#define check(condition) do { \
    if (!(condition)) { \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

static NSNumberFormatter *gateFormatter(NSUInteger style,
                                        NSString *locale) {
    NSNumberFormatter *formatter =
        [[NSNumberFormatter alloc] init];
    [formatter setLocale:
        [NSLocale localeWithLocaleIdentifier:locale]];
    [formatter setNumberStyle:style];
    return formatter;
}

static NSString *gateRender(NSNumberFormatter *formatter,
                            double value) {
    return [formatter stringFromNumber:
        [NSNumber numberWithDouble:value]];
}

@interface GateNumberFormatViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_moneyButton;
    UIButton *_percentButton;
    UIButton *_parseButton;
}
- (void)moneyTapped:(UIButton *)sender;
- (void)percentTapped:(UIButton *)sender;
- (void)parseTapped:(UIButton *)sender;
@end

@implementation GateNumberFormatViewController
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
    [title setText:@"NumberFormat"];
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

    // Decimal grouping: en_US groups in 3s, en_IN in a
    // first 3 then 2s, and reports secondary size 2.
    NSNumberFormatter *us =
        gateFormatter(GateStyleDecimal, @"en_US");
    check([us numberStyle] == GateStyleDecimal);
    check([[[us locale] localeIdentifier]
        isEqualToString:@"en_US"]);
    check([gateRender(us, 1234567.891)
        isEqualToString:@"1,234,567.891"]);
    check([gateRender(us, -1234.5)
        isEqualToString:@"-1,234.5"]);
    check([gateRender(us, 0.0) isEqualToString:@"0"]);
    NSNumberFormatter *india =
        gateFormatter(GateStyleDecimal, @"en_IN");
    check([gateRender(india, 1234567.891)
        isEqualToString:@"12,34,567.891"]);
    check([india groupingSize] == 3);
    check([india secondaryGroupingSize] == 2);
    // Grouping can be switched off after the style set.
    [india setUsesGroupingSeparator:NO];
    check(![india usesGroupingSeparator]);
    check([gateRender(india, 1234567.0)
        isEqualToString:@"1234567"]);
    // One-shot localized strings use style defaults.
    check([[NSNumberFormatter
        localizedStringFromNumber:
            [NSNumber numberWithDouble:1234.567]
        numberStyle:GateStyleCurrency]
        isEqualToString:@"$1,234.57"]);
    check([[NSNumberFormatter
        localizedStringFromNumber:
            [NSNumber numberWithDouble:0.1234]
        numberStyle:GateStylePercent]
        isEqualToString:@"12%"]);

    _moneyButton = [self buttonWithTitle:@"Money" x:65
        action:@selector(moneyTapped:) inView:view];
    _percentButton = [self buttonWithTitle:@"Percent" x:155
        action:@selector(percentTapped:) inView:view];
    _parseButton = [self buttonWithTitle:@"Parse" x:245
        action:@selector(parseTapped:) inView:view];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Num Ready F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)moneyTapped:(UIButton *)sender {
    check(sender == _moneyButton);
    // Currency follows the locale: INR with Indian
    // grouping in en_IN, USD in en_US, two fraction
    // digits by default.
    NSNumberFormatter *inr =
        gateFormatter(GateStyleCurrency, @"en_IN");
    check([[inr currencyCode] isEqualToString:@"INR"]);
    check([inr minimumFractionDigits] == 2);
    check([inr maximumFractionDigits] == 2);
    check([gateRender(inr, 123456.789)
        isEqualToString:@"\u20B91,23,456.79"]);
    check([gateRender(inr, -1234.5)
        isEqualToString:@"-\u20B91,234.50"]);
    NSNumberFormatter *usd =
        gateFormatter(GateStyleCurrency, @"en_US");
    check([[usd currencyCode] isEqualToString:@"USD"]);
    check([[usd currencySymbol] isEqualToString:@"$"]);
    check([gateRender(usd, 1234.567)
        isEqualToString:@"$1,234.57"]);
    // Explicit zero fraction digits are honoured.
    [usd setMaximumFractionDigits:0];
    [usd setMinimumFractionDigits:0];
    check([gateRender(usd, 1234.5)
        isEqualToString:@"$1,234"]);
    // An explicit currency code wins over the locale.
    [usd setCurrencyCode:@"EUR"];
    check([[usd currencyCode] isEqualToString:@"EUR"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Money INR 1,23,456.79 F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)percentTapped:(UIButton *)sender {
    check(sender == _percentButton);
    // Percent scales by 100, zero fraction digits by
    // default, explicit digits after the style set.
    NSNumberFormatter *pct =
        gateFormatter(GateStylePercent, @"en_US");
    check([pct maximumFractionDigits] == 0);
    check([gateRender(pct, 0.1234) isEqualToString:@"12%"]);
    check([gateRender(pct, 1.0) isEqualToString:@"100%"]);
    check([gateRender(pct, -0.05) isEqualToString:@"-5%"]);
    [pct setMinimumFractionDigits:1];
    [pct setMaximumFractionDigits:1];
    check([gateRender(pct, 0.1234)
        isEqualToString:@"12.3%"]);

    // Fraction bounds pad, then signed rounding modes:
    // halfEven 2.5 -> 2 and 3.5 -> 4, ceiling of a
    // negative moves toward zero, floor away, halfUp
    // rounds ties away from zero.
    NSNumberFormatter *dec =
        gateFormatter(GateStyleDecimal, @"en_US");
    [dec setMinimumFractionDigits:2];
    [dec setMaximumFractionDigits:2];
    check([gateRender(dec, 1.5) isEqualToString:@"1.50"]);
    [dec setMaximumFractionDigits:0];
    [dec setMinimumFractionDigits:0];
    check([gateRender(dec, 2.5) isEqualToString:@"2"]);
    check([gateRender(dec, 3.5) isEqualToString:@"4"]);
    [dec setRoundingMode:0];
    check([dec roundingMode] == 0);
    check([gateRender(dec, -1.2) isEqualToString:@"-1"]);
    [dec setRoundingMode:1];
    check([gateRender(dec, -1.2) isEqualToString:@"-2"]);
    [dec setRoundingMode:6];
    check([gateRender(dec, 2.5) isEqualToString:@"3"]);
    check([gateRender(dec, -2.5) isEqualToString:@"-3"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Pct 12.3%% R:2/4 F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)parseTapped:(UIButton *)sender {
    check(sender == _parseButton);
    // Parse round-trips grouped decimal, Indian-grouped
    // currency and percent back to the exact value.
    NSNumberFormatter *us =
        gateFormatter(GateStyleDecimal, @"en_US");
    check([[us numberFromString:@"1,234,567.891"]
        doubleValue] == 1234567.891);
    check([[us numberFromString:@"-1,234.5"]
        doubleValue] == -1234.5);
    NSNumberFormatter *inr =
        gateFormatter(GateStyleCurrency, @"en_IN");
    check([[inr numberFromString:@"\u20B91,23,456.79"]
        doubleValue] == 123456.79);
    NSNumberFormatter *usd =
        gateFormatter(GateStyleCurrency, @"en_US");
    check([[usd numberFromString:@"-$1,234.50"]
        doubleValue] == -1234.5);
    NSNumberFormatter *pct =
        gateFormatter(GateStylePercent, @"en_US");
    double pctValue = [[pct numberFromString:@"12.3%"]
        doubleValue];
    check(pctValue > 0.122999 && pctValue < 0.123001);
    // Invalid text parses to nil, not zero.
    NSInteger bad = 0;
    if ([us numberFromString:@"not a number"] == nil) bad++;
    check(bad == 1);
    check([us numberFromString:@""] == nil);

    [_swatch setBackgroundColor:[UIColor redColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Parse OK Bad:%ld F:%ld@%ld",
        (long)bad,
        (long)g_failures, (long)g_first_fail]];
}
@end

@interface GateNumberFormatAppDelegate : NSObject {
    UIWindow *_window;
    GateNumberFormatViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateNumberFormatAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateNumberFormatViewController alloc] init];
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
                [GateNumberFormatAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
