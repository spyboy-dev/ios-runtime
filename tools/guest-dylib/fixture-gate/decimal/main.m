// App-gate fixture: Decimal. The NSDecimalNumber shape
// money apps use: exact base-10 arithmetic (0.1 + 0.2 is
// 0.3), scanning string parse that stops at junk and
// honours the locale decimal separator, 38-significant-
// digit division, rounding handlers (plain, down, up,
// bankers, negative scale, NSDecimalNoScale default),
// default behavior, divide-by-zero without raising,
// exact integer accessors past f64 precision, and the
// NSDecimal struct round-trip. Host checks exact labels
// plus swatch pixels (red ready/value, green math, blue
// round). Every value is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

typedef struct {
    signed char _exponent;
    unsigned int _length:4;
    unsigned int _isNegative:1;
    unsigned int _isCompact:1;
    unsigned int _reserved:18;
    unsigned short _mantissa[8];
} GateNSDecimal;

@interface NSLocale (GateDecimal)
+ (NSLocale *)localeWithLocaleIdentifier:(NSString *)identifier;
@end

@interface NSString (GateDecimal)
- (BOOL)hasPrefix:(NSString *)prefix;
- (BOOL)hasSuffix:(NSString *)suffix;
@end

@interface NSDictionary (GateDecimal)
+ (NSDictionary *)dictionaryWithObject:(id)object forKey:(id)key;
@end

@class NSDecimalNumberHandler;

@interface NSDecimalNumber : NSNumber
+ (NSDecimalNumber *)zero;
+ (NSDecimalNumber *)one;
+ (NSDecimalNumber *)notANumber;
+ (NSDecimalNumber *)maximumDecimalNumber;
+ (NSDecimalNumber *)minimumDecimalNumber;
+ (NSDecimalNumber *)decimalNumberWithString:(NSString *)string;
+ (NSDecimalNumber *)decimalNumberWithString:(NSString *)string
                                      locale:(id)locale;
+ (NSDecimalNumber *)decimalNumberWithMantissa:(unsigned long long)mantissa
                                      exponent:(short)exponent
                                    isNegative:(BOOL)isNegative;
+ (NSDecimalNumber *)decimalNumberWithDecimal:(GateNSDecimal)decimal;
+ (id)defaultBehavior;
+ (void)setDefaultBehavior:(id)behavior;
- (id)initWithString:(NSString *)string;
- (id)initWithInt:(int)value;
+ (NSDecimalNumber *)numberWithInt:(int)value;
- (id)initWithMantissa:(unsigned long long)mantissa
              exponent:(short)exponent
            isNegative:(BOOL)isNegative;
- (NSDecimalNumber *)decimalNumberByAdding:(NSDecimalNumber *)number;
- (NSDecimalNumber *)decimalNumberByAdding:(NSDecimalNumber *)number
                              withBehavior:(id)behavior;
- (NSDecimalNumber *)decimalNumberBySubtracting:(NSDecimalNumber *)number;
- (NSDecimalNumber *)decimalNumberByMultiplyingBy:(NSDecimalNumber *)number;
- (NSDecimalNumber *)decimalNumberByDividingBy:(NSDecimalNumber *)number;
- (NSDecimalNumber *)decimalNumberByDividingBy:(NSDecimalNumber *)number
                                  withBehavior:(id)behavior;
- (NSDecimalNumber *)decimalNumberByRaisingToPower:(NSUInteger)power;
- (NSDecimalNumber *)decimalNumberByMultiplyingByPowerOf10:(short)power;
- (NSDecimalNumber *)decimalNumberByRoundingAccordingToBehavior:(id)behavior;
- (NSInteger)compare:(NSNumber *)number;
- (NSString *)stringValue;
- (NSString *)descriptionWithLocale:(id)locale;
- (GateNSDecimal)decimalValue;
- (unsigned long long)unsignedLongLongValue;
- (char)charValue;
- (short)shortValue;
@end

@interface NSDecimalNumberHandler : NSObject
+ (NSDecimalNumberHandler *)defaultDecimalNumberHandler;
+ (NSDecimalNumberHandler *)
    decimalNumberHandlerWithRoundingMode:(NSUInteger)mode
                                   scale:(short)scale
                       raiseOnExactness:(BOOL)exactness
                        raiseOnOverflow:(BOOL)overflow
                       raiseOnUnderflow:(BOOL)underflow
                     raiseOnDivideByZero:(BOOL)divideByZero;
- (NSUInteger)roundingMode;
- (short)scale;
- (NSDecimalNumber *)exceptionDuringOperation:(NSString *)operation
                                        error:(NSUInteger)error
                                  leftOperand:(NSDecimalNumber *)left
                                 rightOperand:(NSDecimalNumber *)right;
@end

enum {
    NSOrderedAscending = -1,
    NSOrderedSame = 0,
    NSOrderedDescending = 1,
};

enum {
    GateRoundPlain = 0,
    GateRoundDown = 1,
    GateRoundUp = 2,
    GateRoundBankers = 3,
};

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_fail_lines[8];
#define check(condition) do { \
    if (!(condition)) { \
        if (g_failures < 8) g_fail_lines[g_failures] = __LINE__; \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

// "Prefix F:0@0" on success; on failure the label also
// lists every failing check line so one gate run names
// all defects, not just the first.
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

static NSDecimalNumber *gateDecimal(NSString *string) {
    return [NSDecimalNumber decimalNumberWithString:string];
}

static BOOL gateText(NSDecimalNumber *number, NSString *expected) {
    return [[number stringValue] isEqualToString:expected];
}

static NSDecimalNumberHandler *gateHandler(NSUInteger mode, short scale) {
    return [NSDecimalNumberHandler
        decimalNumberHandlerWithRoundingMode:mode
                                       scale:scale
                           raiseOnExactness:NO
                            raiseOnOverflow:YES
                           raiseOnUnderflow:YES
                         raiseOnDivideByZero:YES];
}

@interface GateDecimalViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_mathButton;
    UIButton *_roundButton;
    UIButton *_valueButton;
}
- (void)mathTapped:(UIButton *)sender;
- (void)roundTapped:(UIButton *)sender;
- (void)valueTapped:(UIButton *)sender;
@end

@implementation GateDecimalViewController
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
    [title setText:@"Decimal"];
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

    // Parsing and identity: trailing zeros normalize,
    // equality and hash agree, mantissa construction.
    check(gateText(gateDecimal(@"1.20"), @"1.2"));
    check([gateDecimal(@"1.20") isEqual:gateDecimal(@"1.2")]);
    check([gateDecimal(@"1.20") hash] == [gateDecimal(@"1.2") hash]);
    check([gateDecimal(@"1.2") compare:gateDecimal(@"1.20")] ==
        NSOrderedSame);
    check([gateDecimal(@"2") compare:gateDecimal(@"10")] ==
        NSOrderedAscending);
    check([gateDecimal(@"-2") compare:gateDecimal(@"-10")] ==
        NSOrderedDescending);
    check(gateText([NSDecimalNumber
        decimalNumberWithMantissa:12345 exponent:-2 isNegative:YES],
        @"-123.45"));
    check(gateText([[NSDecimalNumber alloc]
        initWithMantissa:5 exponent:3 isNegative:NO], @"5000"));
    check(gateText([[NSDecimalNumber alloc] initWithString:@"2.50"],
        @"2.5"));
    // NSNumber factories and inits on the subclass still
    // build decimals.
    check(gateText([NSDecimalNumber numberWithInt:42], @"42"));
    check(gateText([[NSDecimalNumber alloc] initWithInt:7], @"7"));
    check(gateText([NSDecimalNumber zero], @"0"));
    check(gateText([NSDecimalNumber one], @"1"));
    check(gateText([NSDecimalNumber notANumber], @"NaN"));
    check([[NSDecimalNumber notANumber]
        compare:[NSDecimalNumber one]] == NSOrderedDescending);
    check([[NSDecimalNumber notANumber]
        compare:[NSDecimalNumber notANumber]] == NSOrderedSame);
    check([[NSDecimalNumber maximumDecimalNumber]
        compare:[NSDecimalNumber minimumDecimalNumber]] ==
        NSOrderedDescending);
    check([[NSDecimalNumber maximumDecimalNumber]
        compare:[NSDecimalNumber one]] == NSOrderedDescending);
    check([[NSDecimalNumber minimumDecimalNumber]
        compare:[NSDecimalNumber zero]] == NSOrderedAscending);

    // Scanning parse: stops at junk, no digits is NaN,
    // bare fraction and exponent forms work.
    check(gateText(gateDecimal(@"12abc"), @"12"));
    check(gateText(gateDecimal(@"1.2.3"), @"1.2"));
    check(gateText(gateDecimal(@"abc"), @"NaN"));
    check(gateText(gateDecimal(@""), @"NaN"));
    check(gateText(gateDecimal(@".5"), @"0.5"));
    check(gateText(gateDecimal(@"5."), @"5"));
    check(gateText(gateDecimal(@"+5"), @"5"));
    check(gateText(gateDecimal(@"  -7"), @"-7"));
    check(gateText(gateDecimal(@"1e3"), @"1000"));
    check(gateText(gateDecimal(@"1.5e-3"), @"0.0015"));

    // Locale separator, as NSLocale and as the old locale
    // dictionary; description follows the locale too.
    NSLocale *german =
        [NSLocale localeWithLocaleIdentifier:@"de_DE"];
    check(gateText([NSDecimalNumber decimalNumberWithString:@"1,5"
                                                      locale:german],
        @"1.5"));
    NSDictionary *localeDict = [NSDictionary
        dictionaryWithObject:@"," forKey:@"NSLocaleDecimalSeparator"];
    check(gateText([NSDecimalNumber decimalNumberWithString:@"2,5"
                                                      locale:localeDict],
        @"2.5"));
    check([[gateDecimal(@"1.5") descriptionWithLocale:german]
        isEqualToString:@"1,5"]);

    // Past 38 significant digits the value rounds instead
    // of failing.
    NSString *rounded = [gateDecimal(
        @"123456789012345678901234567890123456789") stringValue];
    check([rounded length] == 39);
    check([rounded hasPrefix:@"1234567890"]);
    check([rounded hasSuffix:@"6790"]);

    _mathButton = [self buttonWithTitle:@"Math" x:65
        action:@selector(mathTapped:) inView:view];
    _roundButton = [self buttonWithTitle:@"Round" x:155
        action:@selector(roundTapped:) inView:view];
    _valueButton = [self buttonWithTitle:@"Value" x:245
        action:@selector(valueTapped:) inView:view];
    [_stateLabel setText:gateLabel(@"Decimal Ready")];
}
- (void)mathTapped:(UIButton *)sender {
    check(sender == _mathButton);
    // Exact base-10 arithmetic.
    check(gateText([gateDecimal(@"0.1")
        decimalNumberByAdding:gateDecimal(@"0.2")], @"0.3"));
    check(gateText([gateDecimal(@"1.20")
        decimalNumberByAdding:gateDecimal(@"2.30")], @"3.5"));
    check(gateText([gateDecimal(@"5")
        decimalNumberBySubtracting:gateDecimal(@"8")], @"-3"));
    check(gateText([gateDecimal(@"1.1")
        decimalNumberByMultiplyingBy:gateDecimal(@"1.1")], @"1.21"));
    check(gateText([gateDecimal(@"123456789012345678901234567890")
        decimalNumberByAdding:[NSDecimalNumber one]],
        @"123456789012345678901234567891"));
    // A sum spanning 60 digits rounds to the big operand.
    check(gateText([gateDecimal(@"1e30")
        decimalNumberByAdding:gateDecimal(@"1e-30")],
        @"1000000000000000000000000000000"));
    // Division keeps 38 significant digits.
    NSString *third = [[NSDecimalNumber one]
        decimalNumberByDividingBy:gateDecimal(@"3")].stringValue;
    check([third length] == 40);
    check([third hasPrefix:@"0.333"]);
    check([third hasSuffix:@"333"]);
    NSString *twoThirds = [gateDecimal(@"2")
        decimalNumberByDividingBy:gateDecimal(@"3")].stringValue;
    check([twoThirds length] == 40);
    check([twoThirds hasPrefix:@"0.666"]);
    check([twoThirds hasSuffix:@"7"]);
    check(gateText([gateDecimal(@"10")
        decimalNumberByDividingBy:gateDecimal(@"4")], @"2.5"));
    // Powers and power-of-ten scaling.
    check(gateText([gateDecimal(@"2")
        decimalNumberByRaisingToPower:10], @"1024"));
    check(gateText([gateDecimal(@"1.1")
        decimalNumberByRaisingToPower:2], @"1.21"));
    check(gateText([gateDecimal(@"7")
        decimalNumberByRaisingToPower:0], @"1"));
    check(gateText([gateDecimal(@"123")
        decimalNumberByMultiplyingByPowerOf10:-2], @"1.23"));
    check(gateText([gateDecimal(@"1.23")
        decimalNumberByMultiplyingByPowerOf10:3], @"1230"));
    // NaN propagates.
    check(gateText([[NSDecimalNumber notANumber]
        decimalNumberByAdding:[NSDecimalNumber one]], @"NaN"));

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Math Third")];
}
- (void)roundTapped:(UIButton *)sender {
    check(sender == _roundButton);
    // Rounding modes at scale 0 and 2, signed.
    check(gateText([gateDecimal(@"1.005")
        decimalNumberByRoundingAccordingToBehavior:
            gateHandler(GateRoundPlain, 2)], @"1.01"));
    check(gateText([gateDecimal(@"1.004")
        decimalNumberByRoundingAccordingToBehavior:
            gateHandler(GateRoundPlain, 2)], @"1"));
    check(gateText([gateDecimal(@"2.5")
        decimalNumberByRoundingAccordingToBehavior:
            gateHandler(GateRoundBankers, 0)], @"2"));
    check(gateText([gateDecimal(@"3.5")
        decimalNumberByRoundingAccordingToBehavior:
            gateHandler(GateRoundBankers, 0)], @"4"));
    check(gateText([gateDecimal(@"-2.5")
        decimalNumberByRoundingAccordingToBehavior:
            gateHandler(GateRoundBankers, 0)], @"-2"));
    check(gateText([gateDecimal(@"1.9")
        decimalNumberByRoundingAccordingToBehavior:
            gateHandler(GateRoundDown, 0)], @"1"));
    check(gateText([gateDecimal(@"-1.9")
        decimalNumberByRoundingAccordingToBehavior:
            gateHandler(GateRoundDown, 0)], @"-1"));
    check(gateText([gateDecimal(@"1.1")
        decimalNumberByRoundingAccordingToBehavior:
            gateHandler(GateRoundUp, 0)], @"2"));
    check(gateText([gateDecimal(@"-1.1")
        decimalNumberByRoundingAccordingToBehavior:
            gateHandler(GateRoundUp, 0)], @"-2"));
    // Negative scale rounds to hundreds.
    check(gateText([gateDecimal(@"12350")
        decimalNumberByRoundingAccordingToBehavior:
            gateHandler(GateRoundPlain, -2)], @"12400"));
    check(gateText([gateDecimal(@"12349")
        decimalNumberByRoundingAccordingToBehavior:
            gateHandler(GateRoundPlain, -2)], @"12300"));
    // Behavior rides along arithmetic.
    check(gateText([gateDecimal(@"1.005")
        decimalNumberByAdding:[NSDecimalNumber zero]
                 withBehavior:gateHandler(GateRoundPlain, 2)],
        @"1.01"));
    check(gateText([[NSDecimalNumber one]
        decimalNumberByDividingBy:gateDecimal(@"3")
                     withBehavior:gateHandler(GateRoundPlain, 2)],
        @"0.33"));
    // Handler identity: getters, stock default handler
    // with NSDecimalNoScale, default behavior round-trip.
    NSDecimalNumberHandler *handler = gateHandler(GateRoundBankers, 4);
    check([handler roundingMode] == GateRoundBankers);
    check([handler scale] == 4);
    NSDecimalNumberHandler *stock =
        [NSDecimalNumberHandler defaultDecimalNumberHandler];
    check([stock roundingMode] == GateRoundPlain);
    check([stock scale] == 32767);
    check([(NSDecimalNumberHandler *)[NSDecimalNumber defaultBehavior] scale] == 32767);
    [NSDecimalNumber setDefaultBehavior:gateHandler(GateRoundPlain, 2)];
    check(gateText([[NSDecimalNumber one]
        decimalNumberByDividingBy:gateDecimal(@"3")], @"0.33"));
    [NSDecimalNumber setDefaultBehavior:stock];
    check([(NSDecimalNumberHandler *)[NSDecimalNumber defaultBehavior] scale] == 32767);
    // Divide by zero without raising is NaN; the handler
    // exception hook returns the left operand on no error.
    NSDecimalNumberHandler *lenient = [NSDecimalNumberHandler
        decimalNumberHandlerWithRoundingMode:GateRoundPlain
                                       scale:32767
                           raiseOnExactness:NO
                            raiseOnOverflow:NO
                           raiseOnUnderflow:NO
                         raiseOnDivideByZero:NO];
    check(gateText([[NSDecimalNumber one]
        decimalNumberByDividingBy:[NSDecimalNumber zero]
                     withBehavior:lenient], @"NaN"));
    check(gateText([lenient
        exceptionDuringOperation:@"decimalNumberByDividingBy:"
                           error:0
                     leftOperand:[NSDecimalNumber one]
                    rightOperand:[NSDecimalNumber zero]], @"1"));

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Round Bankers")];
}
- (void)valueTapped:(UIButton *)sender {
    check(sender == _valueButton);
    // Exact integer accessors: truncation, low digits
    // past f64 precision, wrapping narrow types.
    check([gateDecimal(@"-1.9") intValue] == -1);
    check([gateDecimal(@"9007199254740993") longLongValue] ==
        9007199254740993LL);
    check([gateDecimal(@"-1") unsignedLongLongValue] ==
        18446744073709551615ULL);
    check([gateDecimal(@"300") charValue] == 44);
    check([gateDecimal(@"70000") shortValue] == 4464);
    check(![gateDecimal(@"0.0") boolValue]);
    check([gateDecimal(@"0.1") boolValue]);
    check([[NSDecimalNumber notANumber] boolValue]);
    check([gateDecimal(@"2.5") doubleValue] == 2.5);
    check([gateDecimal(@"2.5") floatValue] == 2.5f);
    const char *type = [gateDecimal(@"2.5") objCType];
    check(type[0] == 'd' && type[1] == 0);
    // NSNumber interop.
    check([gateDecimal(@"2.0") isEqualToNumber:
        [NSNumber numberWithInt:2]]);
    check([gateDecimal(@"2.0") compare:
        [NSNumber numberWithInt:3]] == NSOrderedAscending);
    // NSDecimal struct: fields and round-trip.
    GateNSDecimal decimal = [gateDecimal(@"1.25") decimalValue];
    check(decimal._exponent == -2);
    check(decimal._length == 1);
    check(decimal._isNegative == 0);
    check(decimal._mantissa[0] == 125);
    check(gateText([NSDecimalNumber decimalNumberWithDecimal:decimal],
        @"1.25"));
    GateNSDecimal negative = [gateDecimal(@"-1.25") decimalValue];
    check(negative._isNegative == 1);
    check(gateText([NSDecimalNumber decimalNumberWithDecimal:negative],
        @"-1.25"));
    GateNSDecimal nan = [[NSDecimalNumber notANumber] decimalValue];
    check(nan._length == 0);

    [_swatch setBackgroundColor:[UIColor redColor]];
    [_stateLabel setText:gateLabel(@"Value Exact")];
}
@end

@interface GateDecimalAppDelegate : NSObject {
    UIWindow *_window;
    GateDecimalViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDecimalAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDecimalViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateDecimalAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
