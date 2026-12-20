// App-gate fixture: Scanner. The NSScanner and
// NSCharacterSet shape nearly every real app uses for
// parsing: integer/double/hex scans with overflow
// clamping and excess-digit consumption, hex floats with
// the 0x prefix and p exponent, scanString and
// scanUpToString case handling returning the actual
// substring, character-set scans, UTF-16 scanLocation,
// default whitespace-and-newline skipping versus an
// explicit nil skip set, locale decimal separator, and
// character sets: predefined membership, inverted and
// mutable union/intersection, URL allowed sets, and the
// bitmap representation round-trip including a plane-1
// member. Host checks exact labels plus swatch pixels
// (red ready/skip, green scan, blue text). Every value
// is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSCharacterSet : NSObject
+ (NSCharacterSet *)whitespaceCharacterSet;
+ (NSCharacterSet *)whitespaceAndNewlineCharacterSet;
+ (NSCharacterSet *)decimalDigitCharacterSet;
+ (NSCharacterSet *)letterCharacterSet;
+ (NSCharacterSet *)lowercaseLetterCharacterSet;
+ (NSCharacterSet *)uppercaseLetterCharacterSet;
+ (NSCharacterSet *)alphanumericCharacterSet;
+ (NSCharacterSet *)punctuationCharacterSet;
+ (NSCharacterSet *)controlCharacterSet;
+ (NSCharacterSet *)URLQueryAllowedCharacterSet;
+ (NSCharacterSet *)characterSetWithCharactersInString:(NSString *)string;
+ (NSCharacterSet *)characterSetWithRange:(NSRange)range;
+ (NSCharacterSet *)characterSetWithBitmapRepresentation:(NSData *)data;
+ (NSCharacterSet *)characterSetWithContentsOfFile:(NSString *)path;
- (BOOL)characterIsMember:(unsigned short)character;
- (BOOL)longCharacterIsMember:(unsigned int)character;
- (NSData *)bitmapRepresentation;
- (NSCharacterSet *)invertedSet;
- (BOOL)isSupersetOfSet:(NSCharacterSet *)set;
- (BOOL)hasMemberInPlane:(unsigned char)plane;
@end

@interface NSMutableCharacterSet : NSCharacterSet
- (void)addCharactersInString:(NSString *)string;
- (void)addCharactersInRange:(NSRange)range;
- (void)removeCharactersInString:(NSString *)string;
- (void)removeCharactersInRange:(NSRange)range;
- (void)formUnionWithCharacterSet:(NSCharacterSet *)set;
- (void)formIntersectionWithCharacterSet:(NSCharacterSet *)set;
- (void)invert;
@end

@interface NSScanner : NSObject
+ (NSScanner *)scannerWithString:(NSString *)string;
+ (NSScanner *)localizedScannerWithString:(NSString *)string;
- (id)initWithString:(NSString *)string;
- (NSString *)string;
- (NSUInteger)scanLocation;
- (void)setScanLocation:(NSUInteger)location;
- (BOOL)isAtEnd;
- (BOOL)caseSensitive;
- (void)setCaseSensitive:(BOOL)flag;
- (NSCharacterSet *)charactersToBeSkipped;
- (void)setCharactersToBeSkipped:(NSCharacterSet *)set;
- (id)locale;
- (void)setLocale:(id)locale;
- (BOOL)scanInt:(int *)value;
- (BOOL)scanInteger:(NSInteger *)value;
- (BOOL)scanLongLong:(long long *)value;
- (BOOL)scanUnsignedLongLong:(unsigned long long *)value;
- (BOOL)scanFloat:(float *)value;
- (BOOL)scanDouble:(double *)value;
- (BOOL)scanHexInt:(unsigned int *)value;
- (BOOL)scanHexLongLong:(unsigned long long *)value;
- (BOOL)scanHexFloat:(float *)value;
- (BOOL)scanHexDouble:(double *)value;
- (BOOL)scanString:(NSString *)string intoString:(NSString **)value;
- (BOOL)scanCharactersFromSet:(NSCharacterSet *)set
    intoString:(NSString **)value;
- (BOOL)scanUpToString:(NSString *)string intoString:(NSString **)value;
- (BOOL)scanUpToCharactersFromSet:(NSCharacterSet *)set
    intoString:(NSString **)value;
@end

@interface NSLocale (GateScanner)
+ (NSLocale *)localeWithLocaleIdentifier:(NSString *)identifier;
- (NSString *)decimalSeparator;
@end

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
#define check(condition) do { \
    if (!(condition)) { \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

@interface GateScannerViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_scanButton;
    UIButton *_textButton;
    UIButton *_skipButton;
}
- (void)scanTapped:(UIButton *)sender;
- (void)textTapped:(UIButton *)sender;
- (void)skipTapped:(UIButton *)sender;
@end

@implementation GateScannerViewController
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
    [title setText:@"Scanner"];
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

    // Predefined sets: membership at the edges real apps
    // test (digits, letters, combining marks, controls).
    NSCharacterSet *digits = [NSCharacterSet decimalDigitCharacterSet];
    check([digits characterIsMember:'0']);
    check([digits characterIsMember:'9']);
    check(![digits characterIsMember:'a']);
    NSCharacterSet *letters = [NSCharacterSet letterCharacterSet];
    check([letters characterIsMember:'a']);
    check([letters characterIsMember:0xE9]);
    check(![letters characterIsMember:'5']);
    check(![letters characterIsMember:0x301]);
    NSCharacterSet *alphanumeric =
        [NSCharacterSet alphanumericCharacterSet];
    check([alphanumeric characterIsMember:0x301]);
    check([alphanumeric characterIsMember:'5']);
    check(![alphanumeric characterIsMember:' ']);
    check([[NSCharacterSet lowercaseLetterCharacterSet]
        characterIsMember:'a']);
    check(![[NSCharacterSet lowercaseLetterCharacterSet]
        characterIsMember:'A']);
    check([[NSCharacterSet uppercaseLetterCharacterSet]
        characterIsMember:'A']);
    check([[NSCharacterSet whitespaceCharacterSet]
        characterIsMember:' ']);
    check(![[NSCharacterSet whitespaceCharacterSet]
        characterIsMember:'\n']);
    check([[NSCharacterSet whitespaceAndNewlineCharacterSet]
        characterIsMember:'\n']);
    check([[NSCharacterSet punctuationCharacterSet]
        characterIsMember:'.']);
    check([[NSCharacterSet controlCharacterSet]
        characterIsMember:0x1F]);
    check(![[NSCharacterSet controlCharacterSet]
        characterIsMember:' ']);
    NSCharacterSet *query =
        [NSCharacterSet URLQueryAllowedCharacterSet];
    check([query characterIsMember:'?']);
    check([query characterIsMember:'&']);
    check(![query characterIsMember:' ']);
    check(![query characterIsMember:'#']);

    // Inverted, superset, equality and copy shapes.
    NSCharacterSet *nonLetters = [letters invertedSet];
    check([nonLetters characterIsMember:'5']);
    check(![nonLetters characterIsMember:'a']);
    check([letters isSupersetOfSet:
        [NSCharacterSet lowercaseLetterCharacterSet]]);
    check(![digits isSupersetOfSet:letters]);
    NSCharacterSet *abc = [NSCharacterSet
        characterSetWithCharactersInString:@"abc"];
    check([abc isEqual:[NSCharacterSet
        characterSetWithCharactersInString:@"cba"]]);
    check([abc hash] == [[NSCharacterSet
        characterSetWithCharactersInString:@"abc"] hash]);
    NSCharacterSet *rangeSet = [NSCharacterSet
        characterSetWithRange:NSMakeRange('a', 3)];
    check([rangeSet isEqual:abc]);
    check(![abc hasMemberInPlane:1]);
    check([abc hasMemberInPlane:0]);

    // Mutable operations mutate only the mutable copy.
    NSMutableCharacterSet *mutable = [[abc mutableCopy] retain];
    [mutable addCharactersInString:@"d"];
    check([mutable characterIsMember:'d']);
    check(![abc characterIsMember:'d']);
    [mutable removeCharactersInRange:NSMakeRange('a', 2)];
    check(![mutable characterIsMember:'a']);
    check([mutable characterIsMember:'c']);
    [mutable formIntersectionWithCharacterSet:
        [NSCharacterSet characterSetWithCharactersInString:@"cdx"]];
    check([mutable characterIsMember:'c']);
    check([mutable characterIsMember:'d']);
    [mutable formUnionWithCharacterSet:digits];
    check([mutable characterIsMember:'7']);
    NSMutableCharacterSet *flipped = [[abc mutableCopy] retain];
    [flipped invert];
    check([flipped characterIsMember:'z']);
    check(![flipped characterIsMember:'a']);

    _scanButton = [self buttonWithTitle:@"Scan" x:65
        action:@selector(scanTapped:) inView:view];
    _textButton = [self buttonWithTitle:@"Text" x:155
        action:@selector(textTapped:) inView:view];
    _skipButton = [self buttonWithTitle:@"Skip" x:245
        action:@selector(skipTapped:) inView:view];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Scanner Ready F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)scanTapped:(UIButton *)sender {
    check(sender == _scanButton);
    // Signed scans: signs, stops at junk, rescan by
    // rewinding scanLocation.
    NSScanner *scanner =
        [NSScanner scannerWithString:@"  -42 +17 3.5x"];
    check([[scanner string] isEqualToString:@"  -42 +17 3.5x"]);
    check(![scanner caseSensitive]);
    check(![scanner isAtEnd]);
    int intValue = 0;
    check([scanner scanInt:&intValue]);
    check(intValue == -42);
    check([scanner scanLocation] == 5);
    NSInteger integerValue = 0;
    check([scanner scanInteger:&integerValue]);
    check(integerValue == 17);
    double doubleValue = 0;
    check([scanner scanDouble:&doubleValue]);
    check(doubleValue == 3.5);
    check(![scanner scanInt:&intValue]);
    check(![scanner isAtEnd]);
    [scanner setScanLocation:2];
    check([scanner scanInt:&intValue]);
    check(intValue == -42);

    // Overflow clamps per selector and consumes the whole
    // digit run.
    scanner = [NSScanner scannerWithString:
        @"99999999999999999999 -99999999999999999999"];
    check([scanner scanInt:&intValue]);
    check(intValue == 2147483647);
    check([scanner scanLocation] == 20);
    long long longValue = 0;
    check([scanner scanLongLong:&longValue]);
    check(longValue == (-9223372036854775807LL - 1));
    scanner = [NSScanner scannerWithString:
        @"18446744073709551615 18446744073709551616"];
    unsigned long long unsignedValue = 0;
    check([scanner scanUnsignedLongLong:&unsignedValue]);
    check(unsignedValue == 18446744073709551615ULL);
    check([scanner scanUnsignedLongLong:&unsignedValue]);
    check(unsignedValue == 18446744073709551615ULL);
    check([scanner isAtEnd]);

    // Hex integers, optional 0x, INT_MAX clamp; hex floats
    // require 0x and honour the p exponent.
    scanner = [NSScanner scannerWithString:@"0xFF ff 0xFFFFFFFF"];
    unsigned int hexValue = 0;
    check([scanner scanHexInt:&hexValue]);
    check(hexValue == 255);
    check([scanner scanHexInt:&hexValue]);
    check(hexValue == 255);
    check([scanner scanHexInt:&hexValue]);
    check(hexValue == 2147483647U);
    scanner = [NSScanner scannerWithString:@"0x1.8p1 -0x1p-2 1.8"];
    check([scanner scanHexDouble:&doubleValue]);
    check(doubleValue == 3.0);
    check([scanner scanHexDouble:&doubleValue]);
    check(doubleValue == -0.25);
    check(![scanner scanHexDouble:&doubleValue]);

    // Double shapes: leading dot, exponent, overflow to
    // infinity, underflow to zero, bare sign and dot fail.
    scanner = [NSScanner scannerWithString:
        @".5 5. 1e3 1e999 1e-999 - ."];
    check([scanner scanDouble:&doubleValue]);
    check(doubleValue == 0.5);
    check([scanner scanDouble:&doubleValue]);
    check(doubleValue == 5.0);
    float floatValue = 0;
    check([scanner scanFloat:&floatValue]);
    check(floatValue == 1000.0f);
    check([scanner scanDouble:&doubleValue]);
    check(doubleValue > 1e308);
    check([scanner scanDouble:&doubleValue]);
    check(doubleValue == 0.0);
    check(![scanner scanDouble:&doubleValue]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Scan Max F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)textTapped:(UIButton *)sender {
    check(sender == _textButton);
    // scanString is case-insensitive by default and
    // returns the actual substring; caseSensitive flips it.
    NSScanner *scanner =
        [NSScanner scannerWithString:@"HELLO hello"];
    NSString *taken = nil;
    check([scanner scanString:@"hello" intoString:&taken]);
    check([taken isEqualToString:@"HELLO"]);
    [scanner setCaseSensitive:YES];
    check([scanner caseSensitive]);
    check([scanner scanString:@"hello" intoString:&taken]);
    check([taken isEqualToString:@"hello"]);
    scanner = [NSScanner scannerWithString:@"Hello"];
    [scanner setCaseSensitive:YES];
    check(![scanner scanString:@"hello" intoString:&taken]);
    check([scanner scanLocation] == 0);
    check([scanner scanString:@"Hello" intoString:nil]);
    check([scanner isAtEnd]);

    // scanUpToString stops before the needle, returns the
    // rest when absent, and fails at the needle itself.
    scanner = [NSScanner scannerWithString:@"key=value;next"];
    check([scanner scanUpToString:@"=" intoString:&taken]);
    check([taken isEqualToString:@"key"]);
    check([scanner scanString:@"=" intoString:nil]);
    check([scanner scanUpToString:@";" intoString:&taken]);
    check([taken isEqualToString:@"value"]);
    check([scanner scanUpToString:@"zzz" intoString:&taken]);
    check([taken isEqualToString:@";next"]);
    check([scanner isAtEnd]);
    scanner = [NSScanner scannerWithString:@"=x"];
    check(![scanner scanUpToString:@"=" intoString:&taken]);

    // Character-set scans split letters from digits.
    scanner = [NSScanner scannerWithString:@"abc123def"];
    check([scanner scanCharactersFromSet:
        [NSCharacterSet letterCharacterSet] intoString:&taken]);
    check([taken isEqualToString:@"abc"]);
    check([scanner scanUpToCharactersFromSet:
        [NSCharacterSet letterCharacterSet] intoString:&taken]);
    check([taken isEqualToString:@"123"]);
    check([scanner scanCharactersFromSet:
        [NSCharacterSet letterCharacterSet] intoString:&taken]);
    check([taken isEqualToString:@"def"]);
    check(![scanner scanCharactersFromSet:
        [NSCharacterSet letterCharacterSet] intoString:&taken]);

    // scanLocation counts UTF-16 units across accented
    // and surrogate-pair characters.
    scanner = [NSScanner scannerWithString:
        @"caf\u00e9 \U0001F6007"];
    check([scanner scanUpToCharactersFromSet:
        [NSCharacterSet decimalDigitCharacterSet]
        intoString:&taken]);
    check([scanner scanLocation] == 7);
    int intValue = 0;
    check([scanner scanInt:&intValue]);
    check(intValue == 7);
    check([scanner scanLocation] == 8);
    check([scanner isAtEnd]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Text HELLO F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)skipTapped:(UIButton *)sender {
    check(sender == _skipButton);
    // Default skipping covers the whole whitespace-and-
    // newline set; charactersToBeSkipped reports it.
    NSScanner *scanner =
        [NSScanner scannerWithString:@"\v\f\u00a042"];
    check([[scanner charactersToBeSkipped]
        characterIsMember:'\n']);
    int intValue = 0;
    check([scanner scanInt:&intValue]);
    check(intValue == 42);

    // An explicit nil skip set skips nothing and reads
    // back nil; a custom set skips only its members.
    scanner = [NSScanner scannerWithString:@" 42"];
    [scanner setCharactersToBeSkipped:nil];
    check([scanner charactersToBeSkipped] == nil);
    check(![scanner scanInt:&intValue]);
    check([scanner scanLocation] == 0);
    [scanner setCharactersToBeSkipped:
        [NSCharacterSet characterSetWithCharactersInString:@" "]];
    check([scanner scanInt:&intValue]);
    check(intValue == 42);
    scanner = [NSScanner scannerWithString:@"..42"];
    [scanner setCharactersToBeSkipped:
        [NSCharacterSet characterSetWithCharactersInString:@"."]];
    check([scanner scanInt:&intValue]);
    check(intValue == 42);

    // Locale decimal separator drives scanDouble; the
    // localized scanner carries a locale.
    scanner = [NSScanner scannerWithString:@"1,5 2.5"];
    check([scanner locale] == nil);
    NSLocale *german =
        [NSLocale localeWithLocaleIdentifier:@"de_DE"];
    check([[german decimalSeparator] isEqualToString:@","]);
    [scanner setLocale:german];
    check([scanner locale] == german);
    double doubleValue = 0;
    check([scanner scanDouble:&doubleValue]);
    check(doubleValue == 1.5);
    check([scanner scanDouble:&doubleValue]);
    check(doubleValue == 2.0);
    NSScanner *localized =
        [NSScanner localizedScannerWithString:@"7"];
    check([localized locale] != nil);
    check([localized scanInt:&intValue]);
    check(intValue == 7);

    // Bitmap representation round-trips BMP and plane-1
    // members; a missing bitmap file is nil.
    NSCharacterSet *emoji = [NSCharacterSet
        characterSetWithRange:NSMakeRange(0x1F600, 1)];
    check([emoji longCharacterIsMember:0x1F600]);
    check([emoji hasMemberInPlane:1]);
    NSData *bitmap = [emoji bitmapRepresentation];
    check([bitmap length] == 8192 + 1 + 8192);
    const unsigned char *bytes =
        (const unsigned char *)[bitmap bytes];
    check(bytes[8192] == 1);
    NSCharacterSet *restored = [NSCharacterSet
        characterSetWithBitmapRepresentation:bitmap];
    check([restored longCharacterIsMember:0x1F600]);
    check(![restored longCharacterIsMember:0x1F601]);
    check([restored isEqual:emoji]);
    NSCharacterSet *abc = [NSCharacterSet
        characterSetWithCharactersInString:@"abc"];
    check([[abc bitmapRepresentation] length] == 8192);
    check([NSCharacterSet characterSetWithContentsOfFile:
        @"/tmp/gate-scanner-missing.bitmap"] == nil);

    // initWithString builds the same scanner shape.
    scanner = [[NSScanner alloc] initWithString:@" 9"];
    check([scanner scanInt:&intValue]);
    check(intValue == 9);

    [_swatch setBackgroundColor:[UIColor redColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Skip Nil F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
@end

@interface GateScannerAppDelegate : NSObject {
    UIWindow *_window;
    GateScannerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateScannerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateScannerViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateScannerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
