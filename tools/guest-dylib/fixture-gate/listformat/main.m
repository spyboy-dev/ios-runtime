// App-gate fixture: ListFormat. The NSListFormatter
// shape share sheets and summaries use: English joins
// with the Oxford comma, the localizedString class
// one-shot, locale reshaping the conjunction (German,
// French, Spanish with the e-before-i rule, Japanese
// ideographic commas), itemFormatter formatting each
// item through stringForObjectValue: with description
// fallback, stringForObjectValue: array-only, nil
// answers, distinct independent copy. Host checks exact
// labels plus swatch pixels (red ready, green join,
// blue edges). Every value is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSLocale (GateListFormat)
+ (NSLocale *)localeWithLocaleIdentifier:(NSString *)identifier;
- (NSString *)localeIdentifier;
@end

@interface NSNumberFormatter : NSObject
- (NSString *)stringForObjectValue:(id)obj;
- (void)setNumberStyle:(NSUInteger)style;
@end

enum {
    GateStyleDecimal = 1,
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

static NSArray *gateWords(NSString *a, NSString *b,
                          NSString *c, NSString *d) {
    if (d) {
        return [NSArray arrayWithObjects:a, b, c, d, nil];
    }
    if (c) {
        return [NSArray arrayWithObjects:a, b, c, nil];
    }
    if (b) {
        return [NSArray arrayWithObjects:a, b, nil];
    }
    if (a) {
        return [NSArray arrayWithObject:a];
    }
    return [NSArray array];
}

@interface GateListFormatViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSListFormatter *_formatter;
    NSNumberFormatter *_numbers;
}
- (void)joinTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateListFormatViewController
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
    [title setText:@"ListFormat"];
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

    [self buttonWithTitle:@"Join" x:60
        action:@selector(joinTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    _formatter = [[NSListFormatter alloc] init];
    // Defaults: no item formatter, en_US locale.
    check([_formatter itemFormatter] == nil);
    check([[[_formatter locale] localeIdentifier]
        isEqualToString:@"en_US"]);

    // English: empty, one, pair, Oxford comma.
    check([[_formatter stringFromItems:
        gateWords(nil, nil, nil, nil)]
        isEqualToString:@""]);
    check([[_formatter stringFromItems:
        gateWords(@"a", nil, nil, nil)]
        isEqualToString:@"a"]);
    check([[_formatter stringFromItems:
        gateWords(@"a", @"b", nil, nil)]
        isEqualToString:@"a and b"]);
    check([[_formatter stringFromItems:
        gateWords(@"a", @"b", @"c", nil)]
        isEqualToString:@"a, b, and c"]);
    check([[_formatter stringFromItems:
        gateWords(@"a", @"b", @"c", @"d")]
        isEqualToString:@"a, b, c, and d"]);

    // The class one-shot agrees; joining nil is empty.
    check([[NSListFormatter localizedStringByJoiningStrings:
        gateWords(@"a", @"b", @"c", nil)]
        isEqualToString:@"a, b, and c"]);
    check([[NSListFormatter localizedStringByJoiningStrings:nil]
        isEqualToString:@""]);

    [_stateLabel setText:gateLabel(@"List Ready")];
}

- (void)joinTapped:(UIButton *)sender {
    // Locale reshapes the conjunction and drops the
    // Oxford comma outside English.
    [_formatter setLocale:
        [NSLocale localeWithLocaleIdentifier:@"de_DE"]];
    check([[[_formatter locale] localeIdentifier]
        isEqualToString:@"de_DE"]);
    check([[_formatter stringFromItems:
        gateWords(@"a", @"b", @"c", nil)]
        isEqualToString:@"a, b und c"]);
    [_formatter setLocale:
        [NSLocale localeWithLocaleIdentifier:@"fr_FR"]];
    check([[_formatter stringFromItems:
        gateWords(@"a", @"b", @"c", nil)]
        isEqualToString:@"a, b et c"]);
    [_formatter setLocale:
        [NSLocale localeWithLocaleIdentifier:@"es_ES"]];
    check([[_formatter stringFromItems:
        gateWords(@"a", @"b", @"c", nil)]
        isEqualToString:@"a, b y c"]);
    // Spanish y becomes e before an i sound.
    check([[_formatter stringFromItems:
        gateWords(@"padres", @"hijos", nil, nil)]
        isEqualToString:@"padres e hijos"]);
    [_formatter setLocale:
        [NSLocale localeWithLocaleIdentifier:@"ja_JP"]];
    check([[_formatter stringFromItems:
        gateWords(@"a", @"b", @"c", nil)]
        isEqualToString:@"a、b、c"]);
    [_formatter setLocale:nil];
    check([[_formatter stringFromItems:
        gateWords(@"a", @"b", @"c", nil)]
        isEqualToString:@"a, b, and c"]);

    // itemFormatter formats each item through its
    // stringForObjectValue: (decimal grouping here).
    _numbers = [[NSNumberFormatter alloc] init];
    [_numbers setNumberStyle:GateStyleDecimal];
    [_formatter setItemFormatter:(NSFormatter *)_numbers];
    check([_formatter itemFormatter] ==
        (NSFormatter *)_numbers);
    NSArray *counts = [NSArray arrayWithObjects:
        [NSNumber numberWithInt:1000],
        [NSNumber numberWithInt:2000],
        [NSNumber numberWithInt:3000], nil];
    check([[_formatter stringFromItems:counts]
        isEqualToString:@"1,000, 2,000, and 3,000"]);
    // An item the formatter answers nil for falls back
    // to its description.
    NSArray *mixed = [NSArray arrayWithObjects:
        [NSNumber numberWithInt:1000], @"x", nil];
    check([[_formatter stringFromItems:mixed]
        isEqualToString:@"1,000 and x"]);
    [_formatter setItemFormatter:nil];
    check([_formatter itemFormatter] == nil);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Join Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // stringForObjectValue: takes an array only; nil
    // and other classes answer nil, as does
    // stringFromItems: on nil.
    check([[_formatter stringForObjectValue:
        gateWords(@"a", @"b", nil, nil)]
        isEqualToString:@"a and b"]);
    check([_formatter stringForObjectValue:nil] == nil);
    check([_formatter stringForObjectValue:@"a"] == nil);
    check([_formatter stringFromItems:nil] == nil);
    check([_formatter stringFromItems:(NSArray *)@"a"] == nil);

    // Copy is distinct, keeps the item formatter, and
    // edits do not leak back.
    [_formatter setItemFormatter:(NSFormatter *)_numbers];
    NSListFormatter *copy = [_formatter copy];
    check(copy != _formatter);
    check([copy itemFormatter] == (NSFormatter *)_numbers);
    [copy setLocale:
        [NSLocale localeWithLocaleIdentifier:@"de_DE"]];
    [copy setItemFormatter:nil];
    check([_formatter itemFormatter] ==
        (NSFormatter *)_numbers);
    check([[_formatter stringFromItems:
        gateWords(@"a", @"b", @"c", nil)]
        isEqualToString:@"a, b, and c"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateListFormatAppDelegate : NSObject {
    UIWindow *_window;
    GateListFormatViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateListFormatAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateListFormatViewController alloc] init];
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
                [GateListFormatAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
