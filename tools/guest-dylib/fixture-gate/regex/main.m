// App-gate fixture: Regex. The NSRegularExpression /
// NSTextCheckingResult shape search, validation, and
// find-and-replace features use in real apps: compile
// with options (case-insensitive, ignore-metacharacters,
// dot-matches-line-separators, anchors-match-lines),
// invalid pattern is nil with an NSError, matches with
// capture-group ranges (named, optional, UTF-16 offsets
// past a surrogate pair), enumerate with stop and the
// report-completion nil call, template replacement
// ($2/$1, $10 with one group, escaped template),
// mutable replace, replacementStringForResult with an
// offset into an edited string, and NSMatchingAnchored
// limiting matches to the range start. Match shows hit
// count and first range, Replace shows the reordered
// phone parts, Anchor shows anchored counts. Host checks
// exact labels plus swatch pixels (red ready/anchor,
// green matched, blue replaced). Full strings checked
// guest-side.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSTextCheckingResult : NSObject
- (NSRange)range;
- (NSUInteger)resultType;
- (NSUInteger)numberOfRanges;
- (NSRange)rangeAtIndex:(NSUInteger)index;
- (NSRange)rangeWithName:(NSString *)name;
- (id)regularExpression;
@end

@interface NSRegularExpression : NSObject
+ (NSRegularExpression *)regularExpressionWithPattern:(NSString *)pattern
                                              options:(NSUInteger)options
                                                error:(NSError **)error;
+ (NSString *)escapedPatternForString:(NSString *)string;
+ (NSString *)escapedTemplateForString:(NSString *)string;
- (id)initWithPattern:(NSString *)pattern
              options:(NSUInteger)options
                error:(NSError **)error;
- (NSString *)pattern;
- (NSUInteger)options;
- (NSUInteger)numberOfCaptureGroups;
- (NSArray *)matchesInString:(NSString *)string
                     options:(NSUInteger)options
                       range:(NSRange)range;
- (NSTextCheckingResult *)firstMatchInString:(NSString *)string
                                     options:(NSUInteger)options
                                       range:(NSRange)range;
- (NSUInteger)numberOfMatchesInString:(NSString *)string
                              options:(NSUInteger)options
                                range:(NSRange)range;
- (NSRange)rangeOfFirstMatchInString:(NSString *)string
                             options:(NSUInteger)options
                               range:(NSRange)range;
- (NSString *)stringByReplacingMatchesInString:(NSString *)string
                                       options:(NSUInteger)options
                                         range:(NSRange)range
                                  withTemplate:(NSString *)templateString;
- (NSUInteger)replaceMatchesInString:(NSMutableString *)string
                             options:(NSUInteger)options
                               range:(NSRange)range
                        withTemplate:(NSString *)templateString;
- (void)enumerateMatchesInString:(NSString *)string
                         options:(NSUInteger)options
                           range:(NSRange)range
                      usingBlock:(void (^)(NSTextCheckingResult *result,
                                           NSUInteger flags,
                                           BOOL *stop))block;
- (NSString *)replacementStringForResult:(NSTextCheckingResult *)result
                                inString:(NSString *)string
                                  offset:(NSInteger)offset
                                template:(NSString *)templateString;
@end

enum {
    GateRegexCaseInsensitive = 1,
    GateRegexIgnoreMetacharacters = 4,
    GateRegexDotMatchesLineSeparators = 8,
    GateRegexAnchorsMatchLines = 16,
    GateMatchingReportCompletion = 2,
    GateMatchingAnchored = 4,
};

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
#define check(condition) do { \
    if (!(condition)) { \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

static NSRegularExpression *makeRegex(NSString *pattern,
                                      NSUInteger options) {
    NSError *error = nil;
    NSRegularExpression *regex = [NSRegularExpression
        regularExpressionWithPattern:pattern
                             options:options
                               error:&error];
    check(regex != nil);
    check(error == nil);
    return regex;
}

static NSInteger g_enum_hits = 0;
static NSInteger g_enum_done = 0;
static NSInteger g_enum_first_loc = -1;

@interface GateRegexViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_matchButton;
    UIButton *_replaceButton;
    UIButton *_anchorButton;
}
- (void)matchTapped:(UIButton *)sender;
- (void)replaceTapped:(UIButton *)sender;
- (void)anchorTapped:(UIButton *)sender;
@end

@implementation GateRegexViewController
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

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Regex"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _swatch = [[UIView alloc] initWithFrame:CGRectMake(20, 180, 350, 120)];
    [_swatch setBackgroundColor:[UIColor redColor]];
    [view addSubview:_swatch];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 330, 350, 40)];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];

    // Pattern/options/group count round-trip; equal
    // regexes compare and hash by pattern + options and
    // describe as the pattern; copy stays equal.
    NSRegularExpression *phone = makeRegex(@"(\\d{3})-(\\d{4})", 0);
    check([[phone pattern] isEqualToString:@"(\\d{3})-(\\d{4})"]);
    check([phone options] == 0);
    check([phone numberOfCaptureGroups] == 2);
    NSRegularExpression *same = makeRegex(@"(\\d{3})-(\\d{4})", 0);
    NSRegularExpression *otherOpts =
        makeRegex(@"(\\d{3})-(\\d{4})", GateRegexCaseInsensitive);
    check([phone isEqual:same]);
    check([phone hash] == [same hash]);
    check(![phone isEqual:otherOpts]);
    check([[phone description] isEqualToString:@"(\\d{3})-(\\d{4})"]);
    check([[phone copy] isEqual:phone]);
    NSRegularExpression *viaInit = [[NSRegularExpression alloc]
        initWithPattern:@"a+" options:0 error:(NSError **)0];
    check(viaInit != nil);
    check([[viaInit pattern] isEqualToString:@"a+"]);

    // Invalid pattern: nil plus an NSError out-param.
    NSError *error = nil;
    NSRegularExpression *bad = [NSRegularExpression
        regularExpressionWithPattern:@"(["
                             options:0
                               error:&error];
    check(bad == nil);
    check(error != nil);
    check([[error domain] isEqualToString:@"NSCocoaErrorDomain"]);
    check([error code] == 2048);

    // Escaped pattern/template round-trip literally.
    NSString *escaped =
        [NSRegularExpression escapedPatternForString:@"a.b*c"];
    check([escaped isEqualToString:@"a\\.b\\*c"]);
    NSRegularExpression *literal = makeRegex(escaped, 0);
    check([literal numberOfMatchesInString:@"xa.b*cy axbxc"
                                   options:0
                                     range:NSMakeRange(0, 13)] == 1);
    check([[NSRegularExpression escapedTemplateForString:@"$1\\"]
        isEqualToString:@"\\$1\\\\"]);

    // Compile options change matching, not just storage.
    NSRegularExpression *ci =
        makeRegex(@"hello", GateRegexCaseInsensitive);
    check([ci options] == GateRegexCaseInsensitive);
    check([ci numberOfMatchesInString:@"HELLO hello HeLLo"
                              options:0
                                range:NSMakeRange(0, 17)] == 3);
    NSRegularExpression *meta =
        makeRegex(@"a.c", GateRegexIgnoreMetacharacters);
    check([meta numberOfMatchesInString:@"a.c abc"
                                options:0
                                  range:NSMakeRange(0, 7)] == 1);
    NSRegularExpression *dotAll =
        makeRegex(@"a.b", GateRegexDotMatchesLineSeparators);
    check([dotAll numberOfMatchesInString:@"a\nb"
                                  options:0
                                    range:NSMakeRange(0, 3)] == 1);
    NSRegularExpression *dotPlain = makeRegex(@"a.b", 0);
    check([dotPlain numberOfMatchesInString:@"a\nb"
                                    options:0
                                      range:NSMakeRange(0, 3)] == 0);
    NSRegularExpression *lineAnchors =
        makeRegex(@"^b", GateRegexAnchorsMatchLines);
    check([lineAnchors numberOfMatchesInString:@"a\nb\nb"
                                       options:0
                                         range:NSMakeRange(0, 5)] == 2);

    // Named group, optional group that did not
    // participate, and UTF-16 offsets past an emoji.
    NSRegularExpression *named =
        makeRegex(@"(?<word>[a-z]+)([0-9]+)?", 0);
    check([named numberOfCaptureGroups] == 2);
    NSTextCheckingResult *namedHit = [named
        firstMatchInString:@"abc"
                   options:0
                     range:NSMakeRange(0, 3)];
    check(namedHit != nil);
    check([namedHit numberOfRanges] == 3);
    check([namedHit rangeWithName:@"word"].location == 0);
    check([namedHit rangeWithName:@"word"].length == 3);
    check([namedHit rangeAtIndex:2].location == NSNotFound);
    check([namedHit rangeWithName:@"nope"].location == NSNotFound);
    NSRegularExpression *digits = makeRegex(@"\\d+", 0);
    NSString *emoji = @"\U0001F600x42";
    check([emoji length] == 5);
    NSTextCheckingResult *emojiHit = [digits
        firstMatchInString:emoji
                   options:0
                     range:NSMakeRange(0, [emoji length])];
    check([emojiHit range].location == 3);
    check([emojiHit range].length == 2);
    check([[emoji substringWithRange:[emojiHit range]]
        isEqualToString:@"42"]);

    _matchButton = [self buttonWithTitle:@"Match" x:65
                                  action:@selector(matchTapped:) inView:view];
    _replaceButton = [self buttonWithTitle:@"Replace" x:155
                                    action:@selector(replaceTapped:) inView:view];
    _anchorButton = [self buttonWithTitle:@"Anchor" x:245
                                   action:@selector(anchorTapped:) inView:view];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Regex Ready F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)matchTapped:(UIButton *)sender {
    check(sender == _matchButton);
    NSString *text = @"call 415-0132 or 212-9999!";
    NSRegularExpression *phone = makeRegex(@"(\\d{3})-(\\d{4})", 0);
    NSRange full = NSMakeRange(0, [text length]);
    NSArray *hits = [phone matchesInString:text options:0 range:full];
    check([hits count] == 2);
    check([phone numberOfMatchesInString:text options:0 range:full] == 2);
    NSTextCheckingResult *first = [hits objectAtIndex:0];
    check([first range].location == 5);
    check([first range].length == 8);
    check([first numberOfRanges] == 3);
    check([first rangeAtIndex:1].location == 5);
    check([first rangeAtIndex:1].length == 3);
    check([first rangeAtIndex:2].location == 9);
    check([first rangeAtIndex:2].length == 4);
    check([[text substringWithRange:[first rangeAtIndex:2]]
        isEqualToString:@"0132"]);
    check([first resultType] == 1024);
    check([[first regularExpression] isEqual:phone]);
    NSTextCheckingResult *second = [hits objectAtIndex:1];
    check([second range].location == 17);
    NSRange firstRange = [phone rangeOfFirstMatchInString:text
                                                  options:0
                                                    range:full];
    check(firstRange.location == 5 && firstRange.length == 8);
    // A restricted range only sees matches inside it.
    check([phone numberOfMatchesInString:text
                                 options:0
                                   range:NSMakeRange(14, 12)] == 1);
    check([phone firstMatchInString:@"no digits"
                            options:0
                              range:NSMakeRange(0, 9)] == nil);
    check([phone rangeOfFirstMatchInString:@"no digits"
                                   options:0
                                     range:NSMakeRange(0, 9)].location
          == NSNotFound);

    // Enumerate: stop after the first hit, then a full
    // pass with the report-completion nil call.
    g_enum_hits = 0;
    g_enum_done = 0;
    g_enum_first_loc = -1;
    [phone enumerateMatchesInString:text
                            options:0
                              range:full
                         usingBlock:^(NSTextCheckingResult *result,
                                      NSUInteger flags, BOOL *stop) {
        g_enum_hits++;
        if (g_enum_first_loc < 0) {
            g_enum_first_loc = (NSInteger)[result range].location;
        }
        *stop = YES;
    }];
    check(g_enum_hits == 1);
    check(g_enum_first_loc == 5);
    g_enum_hits = 0;
    [phone enumerateMatchesInString:text
                            options:GateMatchingReportCompletion
                              range:full
                         usingBlock:^(NSTextCheckingResult *result,
                                      NSUInteger flags, BOOL *stop) {
        if (result == nil) {
            g_enum_done++;
            check(flags == GateMatchingReportCompletion);
        } else {
            g_enum_hits++;
        }
    }];
    check(g_enum_hits == 2);
    check(g_enum_done == 1);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Match Hits:%lu First:%lu,%lu F:%ld@%ld",
        (unsigned long)[hits count],
        (unsigned long)[first range].location,
        (unsigned long)[first range].length,
        (long)g_failures, (long)g_first_fail]];
}
- (void)replaceTapped:(UIButton *)sender {
    check(sender == _replaceButton);
    NSString *text = @"call 415-0132 or 212-9999!";
    NSRegularExpression *phone = makeRegex(@"(\\d{3})-(\\d{4})", 0);
    NSRange full = NSMakeRange(0, [text length]);
    NSString *swapped = [phone
        stringByReplacingMatchesInString:text
                                 options:0
                                   range:full
                            withTemplate:@"$2/$1"];
    check([swapped isEqualToString:@"call 0132/415 or 9999/212!"]);
    // $0 is the whole match; an escaped template stays
    // literal; $10 with one group is group 1 plus "0".
    NSString *wrapped = [phone
        stringByReplacingMatchesInString:@"415-0132"
                                 options:0
                                   range:NSMakeRange(0, 8)
                            withTemplate:@"[$0]"];
    check([wrapped isEqualToString:@"[415-0132]"]);
    NSRegularExpression *one = makeRegex(@"(\\d+)", 0);
    NSString *ten = [one
        stringByReplacingMatchesInString:@"a12"
                                 options:0
                                   range:NSMakeRange(0, 3)
                            withTemplate:@"$10"];
    check([ten isEqualToString:@"a120"]);
    NSString *literal = [one
        stringByReplacingMatchesInString:@"a12"
                                 options:0
                                   range:NSMakeRange(0, 3)
                            withTemplate:
        [NSRegularExpression escapedTemplateForString:@"$1"]];
    check([literal isEqualToString:@"a$1"]);

    // Mutable replace reports its count in place.
    NSMutableString *mutable =
        [NSMutableString stringWithString:text];
    NSUInteger replaced = [phone replaceMatchesInString:mutable
                                                options:0
                                                  range:full
                                           withTemplate:@"X"];
    check(replaced == 2);
    check([mutable isEqualToString:@"call X or X!"]);

    // replacementStringForResult with an offset into an
    // edited string that gained a two-char prefix.
    NSTextCheckingResult *hit = [one firstMatchInString:@"a12"
                                                options:0
                                                  range:NSMakeRange(0, 3)];
    NSString *replacement = [one
        replacementStringForResult:hit
                          inString:@"xxa12"
                            offset:2
                          template:@"<$1>"];
    check([replacement isEqualToString:@"<12>"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Replace %@ F:%ld@%ld",
        [swapped substringWithRange:NSMakeRange(5, 8)],
        (long)g_failures, (long)g_first_fail]];
}
- (void)anchorTapped:(UIButton *)sender {
    check(sender == _anchorButton);
    NSRegularExpression *digit = makeRegex(@"\\d", 0);
    NSString *text = @"12a34";
    NSRange full = NSMakeRange(0, 5);
    check([digit numberOfMatchesInString:text
                                 options:0
                                   range:full] == 4);
    // Anchored: the run at the range start only; a gap
    // ends it, and a range starting mid-gap finds none.
    NSUInteger anchored =
        [digit numberOfMatchesInString:text
                               options:GateMatchingAnchored
                                 range:full];
    check(anchored == 2);
    check([digit numberOfMatchesInString:text
                                 options:GateMatchingAnchored
                                   range:NSMakeRange(2, 3)] == 0);
    check([digit numberOfMatchesInString:text
                                 options:GateMatchingAnchored
                                   range:NSMakeRange(3, 2)] == 2);
    check([digit firstMatchInString:text
                            options:GateMatchingAnchored
                              range:NSMakeRange(2, 3)] == nil);
    NSString *replaced = [digit
        stringByReplacingMatchesInString:text
                                 options:GateMatchingAnchored
                                   range:full
                            withTemplate:@"[$0]"];
    check([replaced isEqualToString:@"[1][2]a34"]);

    [_swatch setBackgroundColor:[UIColor redColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Anchor Hits:%lu F:%ld@%ld",
        (unsigned long)anchored,
        (long)g_failures, (long)g_first_fail]];
}
@end

@interface GateRegexAppDelegate : NSObject {
    UIWindow *_window;
    GateRegexViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateRegexAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateRegexViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateRegexAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
