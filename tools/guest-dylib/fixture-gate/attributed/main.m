// App-gate fixture: Attributed. The NSAttributedString,
// NSMutableAttributedString, NSParagraphStyle and
// NSMutableParagraphStyle shape real text apps use: class
// factories, attribute runs with attribute-free gaps,
// effective and longest-effective ranges, enumeration over
// gaps (empty dict / nil value, longest coalescing, reverse,
// stop), value equality and hash, copy/mutableCopy, mutable
// edits and the mutableString backing, and paragraph styles
// copied field for field. Host checks exact labels plus
// swatch pixels (red ready, green style, blue edit). Every
// value is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);
extern NSString *const NSFontAttributeName;
extern NSString *const NSParagraphStyleAttributeName;

@interface NSAttributedString : NSObject
+ (NSAttributedString *)attributedStringWithString:(NSString *)string;
+ (NSAttributedString *)attributedStringWithString:(NSString *)string
                                        attributes:(NSDictionary *)attributes;
- (id)initWithString:(NSString *)string;
- (id)initWithString:(NSString *)string
          attributes:(NSDictionary *)attributes;
- (id)initWithAttributedString:(NSAttributedString *)string;
- (NSString *)string;
- (NSUInteger)length;
- (NSDictionary *)attributesAtIndex:(NSUInteger)index
                     effectiveRange:(NSRange *)range;
- (NSDictionary *)attributesAtIndex:(NSUInteger)index
              longestEffectiveRange:(NSRange *)range
                            inRange:(NSRange)rangeLimit;
- (id)attribute:(NSString *)name
        atIndex:(NSUInteger)index
 effectiveRange:(NSRange *)range;
- (NSAttributedString *)attributedSubstringFromRange:(NSRange)range;
- (void)enumerateAttribute:(NSString *)name
                   inRange:(NSRange)range
                   options:(NSUInteger)options
                usingBlock:(void (^)(id value, NSRange range,
                                     BOOL *stop))block;
- (void)enumerateAttributesInRange:(NSRange)range
                           options:(NSUInteger)options
                        usingBlock:(void (^)(NSDictionary *attributes,
                                             NSRange range,
                                             BOOL *stop))block;
- (BOOL)isEqualToAttributedString:(NSAttributedString *)other;
- (NSString *)description;
- (id)copy;
- (id)mutableCopy;
@end

@interface NSMutableAttributedString : NSAttributedString
- (NSMutableString *)mutableString;
- (void)setAttributedString:(NSAttributedString *)string;
- (void)replaceCharactersInRange:(NSRange)range
                      withString:(NSString *)string;
- (void)replaceCharactersInRange:(NSRange)range
            withAttributedString:(NSAttributedString *)string;
- (void)insertAttributedString:(NSAttributedString *)string
                       atIndex:(NSUInteger)index;
- (void)appendAttributedString:(NSAttributedString *)string;
- (void)deleteCharactersInRange:(NSRange)range;
- (void)setAttributes:(NSDictionary *)attributes range:(NSRange)range;
- (void)addAttribute:(NSString *)name
               value:(id)value
               range:(NSRange)range;
- (void)addAttributes:(NSDictionary *)attributes range:(NSRange)range;
- (void)removeAttribute:(NSString *)name range:(NSRange)range;
- (void)beginEditing;
- (void)endEditing;
@end

@interface NSParagraphStyle : NSObject
+ (NSParagraphStyle *)defaultParagraphStyle;
- (NSInteger)alignment;
- (double)firstLineHeadIndent;
- (double)headIndent;
- (double)tailIndent;
- (NSInteger)lineBreakMode;
- (double)maximumLineHeight;
- (double)minimumLineHeight;
- (double)lineSpacing;
- (double)paragraphSpacing;
- (double)paragraphSpacingBefore;
- (NSInteger)baseWritingDirection;
- (double)lineHeightMultiple;
- (float)hyphenationFactor;
- (NSArray *)tabStops;
- (double)defaultTabInterval;
- (BOOL)allowsDefaultTighteningForTruncation;
- (NSUInteger)lineBreakStrategy;
- (id)copy;
- (id)mutableCopy;
@end

@interface NSMutableParagraphStyle : NSParagraphStyle
- (void)setAlignment:(NSInteger)alignment;
- (void)setFirstLineHeadIndent:(double)indent;
- (void)setHeadIndent:(double)indent;
- (void)setTailIndent:(double)indent;
- (void)setLineBreakMode:(NSInteger)mode;
- (void)setMaximumLineHeight:(double)height;
- (void)setMinimumLineHeight:(double)height;
- (void)setLineSpacing:(double)spacing;
- (void)setParagraphSpacing:(double)spacing;
- (void)setParagraphSpacingBefore:(double)spacing;
- (void)setBaseWritingDirection:(NSInteger)direction;
- (void)setLineHeightMultiple:(double)multiple;
- (void)setHyphenationFactor:(float)factor;
- (void)setDefaultTabInterval:(double)interval;
- (void)setAllowsDefaultTighteningForTruncation:(BOOL)allowed;
- (void)setLineBreakStrategy:(NSUInteger)strategy;
- (void)setParagraphStyle:(NSParagraphStyle *)style;
@end

@interface NSTextTab : NSObject
- (id)initWithTextAlignment:(NSInteger)alignment
                   location:(double)location
                    options:(NSDictionary *)options;
- (NSInteger)textAlignment;
- (double)location;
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

static NSInteger g_calls = 0;
static NSInteger g_gap_calls = 0;
static NSInteger g_nil_calls = 0;
static NSUInteger g_covered = 0;
static NSUInteger g_first_location = 99;
static NSUInteger g_longest_length = 0;

static BOOL closeTo(double a, double b) {
    double d = a - b;
    return d < 0.001 && d > -0.001;
}

// "aa--bb" with a font attribute over both letter pairs and
// an attribute-free gap over the dashes.
static NSMutableAttributedString *gateGapped(void) {
    NSMutableAttributedString *text = [[NSMutableAttributedString alloc]
        initWithString:@"aa--bb"];
    NSDictionary *attrs = [NSDictionary
        dictionaryWithObject:@"bold" forKey:NSFontAttributeName];
    [text addAttributes:attrs range:NSMakeRange(0, 2)];
    [text addAttributes:attrs range:NSMakeRange(4, 2)];
    return text;
}

@interface GateAttributedViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_styleButton;
    UIButton *_editButton;
}
- (void)styleTapped:(UIButton *)sender;
- (void)editTapped:(UIButton *)sender;
@end

@implementation GateAttributedViewController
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
    [title setText:@"Attributed"];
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

    _styleButton = [self buttonWithTitle:@"Style" x:60
        action:@selector(styleTapped:) inView:view];
    _editButton = [self buttonWithTitle:@"Edit" x:220
        action:@selector(editTapped:) inView:view];

    // Class factories, with and without attributes. An empty
    // attribute dictionary equals no attributes, hash too.
    NSAttributedString *plain = [NSAttributedString
        attributedStringWithString:@"hello world"];
    check([plain length] == 11);
    check([[plain string] isEqualToString:@"hello world"]);
    NSAttributedString *withEmpty = [NSAttributedString
        attributedStringWithString:@"hello world"
                        attributes:[NSDictionary dictionary]];
    check([plain isEqualToAttributedString:withEmpty]);
    check([plain isEqual:withEmpty]);
    check([plain hash] == [withEmpty hash]);
    check([[plain description] containsString:@"hello world"]);

    NSDictionary *attrs = [NSDictionary
        dictionaryWithObject:@"bold" forKey:NSFontAttributeName];
    NSAttributedString *styled = [[NSAttributedString alloc]
        initWithString:@"hello" attributes:attrs];
    check([[[styled attribute:NSFontAttributeName
                       atIndex:0
                effectiveRange:nil] description]
        isEqualToString:@"bold"]);
    check(![styled isEqualToAttributedString:plain]);

    // Runs and the gap between them: effective ranges cover
    // the whole gap, attribute lookup in the gap is nil.
    NSMutableAttributedString *gapped = gateGapped();
    NSRange range = NSMakeRange(99, 99);
    check([[gapped attribute:NSFontAttributeName
                      atIndex:0
               effectiveRange:&range] isEqualToString:@"bold"]);
    check(range.location == 0 && range.length == 2);
    check([gapped attribute:NSFontAttributeName
                     atIndex:2
              effectiveRange:&range] == nil);
    check(range.location == 2 && range.length == 2);
    NSDictionary *gapAttrs = [gapped attributesAtIndex:3
                                        effectiveRange:&range];
    check([gapAttrs count] == 0);
    check(range.location == 2 && range.length == 2);
    [gapped attributesAtIndex:5
        longestEffectiveRange:&range
                      inRange:NSMakeRange(0, 6)];
    check(range.location == 4 && range.length == 2);

    // Substring keeps the run it overlaps, clipped.
    NSAttributedString *sub = [gapped
        attributedSubstringFromRange:NSMakeRange(1, 4)];
    check([[sub string] isEqualToString:@"a--b"]);
    check([[sub attribute:NSFontAttributeName
                   atIndex:0
            effectiveRange:nil] isEqualToString:@"bold"]);
    check([sub attribute:NSFontAttributeName
                  atIndex:1
           effectiveRange:nil] == nil);

    // Copy of a mutable string is immutable, mutableCopy of
    // an immutable one is mutable; both compare equal.
    id copied = [gapped copy];
    check([copied isEqualToAttributedString:gapped]);
    check([copied hash] == [gapped hash]);
    check(![copied isKindOfClass:[NSMutableAttributedString class]]);
    id mutableCopy = [plain mutableCopy];
    check([mutableCopy isKindOfClass:
        [NSMutableAttributedString class]]);
    check([mutableCopy isEqualToAttributedString:plain]);

    [_stateLabel setText:gateLabel(@"Attributed Ready")];
}

- (void)styleTapped:(UIButton *)sender {
    // Documented defaults.
    NSParagraphStyle *defaults = [NSParagraphStyle
        defaultParagraphStyle];
    check([defaults alignment] == 0);
    check([defaults lineBreakMode] == 0);
    check(closeTo([defaults lineSpacing], 0));
    check([defaults baseWritingDirection] == -1);

    NSMutableParagraphStyle *style =
        [[NSMutableParagraphStyle alloc] init];
    [style setAlignment:2];
    [style setLineSpacing:4.5];
    [style setParagraphSpacing:9];
    [style setParagraphSpacingBefore:3];
    [style setFirstLineHeadIndent:18];
    [style setHeadIndent:6];
    [style setTailIndent:-12];
    [style setLineBreakMode:4];
    [style setMinimumLineHeight:10];
    [style setMaximumLineHeight:30];
    [style setLineHeightMultiple:1.5];
    [style setHyphenationFactor:0.5f];
    [style setDefaultTabInterval:36];
    [style setAllowsDefaultTighteningForTruncation:YES];
    [style setLineBreakStrategy:1];

    // setParagraphStyle: copies every field, not one.
    NSMutableParagraphStyle *target =
        [[NSMutableParagraphStyle alloc] init];
    [target setParagraphStyle:style];
    check([target alignment] == 2);
    check(closeTo([target lineSpacing], 4.5));
    check(closeTo([target paragraphSpacing], 9));
    check(closeTo([target paragraphSpacingBefore], 3));
    check(closeTo([target firstLineHeadIndent], 18));
    check(closeTo([target headIndent], 6));
    check(closeTo([target tailIndent], -12));
    check([target lineBreakMode] == 4);
    check(closeTo([target minimumLineHeight], 10));
    check(closeTo([target maximumLineHeight], 30));
    check(closeTo([target lineHeightMultiple], 1.5));
    check(closeTo([target hyphenationFactor], 0.5));
    check(closeTo([target defaultTabInterval], 36));
    check([target allowsDefaultTighteningForTruncation]);
    check([target lineBreakStrategy] == 1);
    check([target isEqual:style]);
    check([target hash] == [style hash]);
    check(![target isEqual:defaults]);

    // Copy is immutable and equal; mutableCopy is mutable.
    id copied = [style copy];
    check([copied isEqual:style]);
    check(![copied isKindOfClass:[NSMutableParagraphStyle class]]);
    id mutableCopy = [defaults mutableCopy];
    check([mutableCopy isKindOfClass:
        [NSMutableParagraphStyle class]]);
    check([mutableCopy isEqual:defaults]);

    // A paragraph style rides as an attribute value.
    NSDictionary *attrs = [NSDictionary
        dictionaryWithObject:style
                      forKey:NSParagraphStyleAttributeName];
    NSAttributedString *text = [[NSAttributedString alloc]
        initWithString:@"para" attributes:attrs];
    NSParagraphStyle *read = [text
        attribute:NSParagraphStyleAttributeName
          atIndex:0
   effectiveRange:nil];
    check([read isEqual:style]);
    check(closeTo([read lineSpacing], 4.5));

    // Text tab value object.
    NSTextTab *tab = [[NSTextTab alloc]
        initWithTextAlignment:2 location:72 options:nil];
    check([tab textAlignment] == 2);
    check(closeTo([tab location], 72));

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Style Done")];
}

- (void)editTapped:(UIButton *)sender {
    NSMutableAttributedString *text = gateGapped();

    // Enumeration reports the gap instead of stopping at it:
    // bold, empty, bold.
    g_calls = 0;
    g_gap_calls = 0;
    g_covered = 0;
    [text enumerateAttributesInRange:NSMakeRange(0, 6)
                             options:0
                          usingBlock:^(NSDictionary *attributes,
                                       NSRange range,
                                       BOOL *stop) {
        g_calls++;
        g_covered += range.length;
        if ([attributes count] == 0) {
            g_gap_calls++;
            check(range.location == 2 && range.length == 2);
        }
    }];
    check(g_calls == 3);
    check(g_gap_calls == 1);
    check(g_covered == 6);

    // One attribute: nil over the gap.
    g_calls = 0;
    g_nil_calls = 0;
    [text enumerateAttribute:NSFontAttributeName
                     inRange:NSMakeRange(0, 6)
                     options:0
                  usingBlock:^(id value, NSRange range,
                               BOOL *stop) {
        g_calls++;
        if (value == nil) g_nil_calls++;
    }];
    check(g_calls == 3);
    check(g_nil_calls == 1);

    // Reverse visits the last run first; stop ends it.
    g_first_location = 99;
    g_calls = 0;
    [text enumerateAttribute:NSFontAttributeName
                     inRange:NSMakeRange(0, 6)
                     options:2
                  usingBlock:^(id value, NSRange range,
                               BOOL *stop) {
        if (g_calls == 0) g_first_location = range.location;
        g_calls++;
        *stop = YES;
    }];
    check(g_calls == 1);
    check(g_first_location == 4);

    // Filling the gap with the same attributes coalesces
    // under the longest option into one call.
    NSDictionary *attrs = [NSDictionary
        dictionaryWithObject:@"bold" forKey:NSFontAttributeName];
    [text addAttributes:attrs range:NSMakeRange(2, 2)];
    g_calls = 0;
    g_longest_length = 0;
    [text enumerateAttribute:NSFontAttributeName
                     inRange:NSMakeRange(0, 6)
                     options:1
                  usingBlock:^(id value, NSRange range,
                               BOOL *stop) {
        g_calls++;
        g_longest_length = range.length;
        check([value isEqualToString:@"bold"]);
    }];
    check(g_calls == 1);
    check(g_longest_length == 6);
    NSRange range;
    [text attributesAtIndex:3
        longestEffectiveRange:&range
                      inRange:NSMakeRange(0, 6)];
    check(range.location == 0 && range.length == 6);

    // Remove and set attributes.
    [text removeAttribute:NSFontAttributeName
                    range:NSMakeRange(0, 6)];
    check([text attribute:NSFontAttributeName
                   atIndex:0
            effectiveRange:nil] == nil);
    [text setAttributes:attrs range:NSMakeRange(1, 2)];
    check([text attribute:NSFontAttributeName
                   atIndex:0
            effectiveRange:nil] == nil);
    check([[text attribute:NSFontAttributeName
                    atIndex:1
             effectiveRange:nil] isEqualToString:@"bold"]);
    [text addAttribute:NSFontAttributeName
                 value:@"italic"
                 range:NSMakeRange(1, 1)];
    check([[text attribute:NSFontAttributeName
                    atIndex:1
             effectiveRange:nil] isEqualToString:@"italic"]);

    // Text edits: append, insert, replace, delete, set.
    NSMutableAttributedString *edit = [[NSMutableAttributedString alloc]
        initWithString:@"hello"];
    [edit appendAttributedString:[NSAttributedString
        attributedStringWithString:@" world"]];
    check([[edit string] isEqualToString:@"hello world"]);
    [edit insertAttributedString:[NSAttributedString
        attributedStringWithString:@"big "]
                         atIndex:6];
    check([[edit string] isEqualToString:@"hello big world"]);
    [edit replaceCharactersInRange:NSMakeRange(6, 3)
                        withString:@"new"];
    check([[edit string] isEqualToString:@"hello new world"]);
    [edit deleteCharactersInRange:NSMakeRange(5, 4)];
    check([[edit string] isEqualToString:@"hello world"]);
    [edit replaceCharactersInRange:NSMakeRange(6, 5)
              withAttributedString:[NSAttributedString
                  attributedStringWithString:@"there"
                                  attributes:attrs]];
    check([[edit string] isEqualToString:@"hello there"]);
    check([[edit attribute:NSFontAttributeName
                    atIndex:6
             effectiveRange:nil] isEqualToString:@"bold"]);
    [edit setAttributedString:[NSAttributedString
        attributedStringWithString:@"reset"]];
    check([[edit string] isEqualToString:@"reset"]);
    check([edit attribute:NSFontAttributeName
                   atIndex:0
            effectiveRange:nil] == nil);

    // The mutableString backing rewrites the text.
    [edit beginEditing];
    [[edit mutableString] appendString:@"!"];
    [edit endEditing];
    check([[edit string] isEqualToString:@"reset!"]);
    check([edit length] == 6);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edit Done")];
}
@end

@interface GateAttributedAppDelegate : NSObject {
    UIWindow *_window;
    GateAttributedViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAttributedAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateAttributedViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateAttributedAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
