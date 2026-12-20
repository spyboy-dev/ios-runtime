// App-gate fixture: Regex. The NSRegularExpression shape
// nearly every real app uses for validation, search and
// replace: named capture groups with rangeWithName, group
// ranges and non-participating groups, matches/firstMatch/
// numberOfMatches/rangeOfFirstMatch, enumerateMatches with
// stop and completion, matching options (anchored,
// transparent and non-anchoring region bounds), pattern
// options (case-insensitive, dot-matches-line-separators,
// anchors-match-lines, comments, ignore-metacharacters),
// template replacement with $n, \$ and $10 disambiguation,
// replaceMatches on a mutable string, escaped pattern and
// template round-trips, and invalid patterns failing nil
// with an NSCocoaErrorDomain 2048 NSError. Host checks
// exact labels plus swatch pixels (red ready/bad, green
// match, blue replace). Every value is fixed.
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
    options:(NSUInteger)options error:(id *)error;
+ (NSString *)escapedPatternForString:(NSString *)string;
+ (NSString *)escapedTemplateForString:(NSString *)string;
- (id)initWithPattern:(NSString *)pattern
    options:(NSUInteger)options error:(id *)error;
- (NSString *)pattern;
- (NSUInteger)options;
- (NSUInteger)numberOfCaptureGroups;
- (NSArray *)matchesInString:(NSString *)string
    options:(NSUInteger)options range:(NSRange)range;
- (NSTextCheckingResult *)firstMatchInString:(NSString *)string
    options:(NSUInteger)options range:(NSRange)range;
- (NSUInteger)numberOfMatchesInString:(NSString *)string
    options:(NSUInteger)options range:(NSRange)range;
- (NSRange)rangeOfFirstMatchInString:(NSString *)string
    options:(NSUInteger)options range:(NSRange)range;
- (NSString *)stringByReplacingMatchesInString:(NSString *)string
    options:(NSUInteger)options range:(NSRange)range
    withTemplate:(NSString *)templateString;
- (NSUInteger)replaceMatchesInString:(NSMutableString *)string
    options:(NSUInteger)options range:(NSRange)range
    withTemplate:(NSString *)templateString;
- (void)enumerateMatchesInString:(NSString *)string
    options:(NSUInteger)options range:(NSRange)range
    usingBlock:(void (^)(NSTextCheckingResult *result,
                         NSUInteger flags, BOOL *stop))block;
- (NSString *)replacementStringForResult:(NSTextCheckingResult *)result
    inString:(NSString *)string offset:(NSInteger)offset
    template:(NSString *)templateString;
@end

enum {
    GateRxCaseInsensitive = 1,
    GateRxComments = 2,
    GateRxIgnoreMetacharacters = 4,
    GateRxDotMatchesLineSeparators = 8,
    GateRxAnchorsMatchLines = 16,
    GateMatchReportCompletion = 2,
    GateMatchAnchored = 4,
    GateMatchTransparentBounds = 8,
    GateMatchWithoutAnchoringBounds = 16,
};

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
#define check(condition) do { \
    if (!(condition)) { \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

static NSRegularExpression *gateRegex(NSString *pattern,
                                      NSUInteger options) {
    id error = nil;
    NSRegularExpression *regex = [NSRegularExpression
        regularExpressionWithPattern:pattern options:options
        error:&error];
    check(regex != nil);
    check(error == nil);
    return regex;
}

static NSUInteger gateCount(NSRegularExpression *regex,
                            NSString *text, NSUInteger options,
                            NSRange range) {
    return [regex numberOfMatchesInString:text options:options
        range:range];
}

static NSRange gateFull(NSString *text) {
    return NSMakeRange(0, [text length]);
}

@interface GateRegexViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_matchButton;
    UIButton *_replaceButton;
    UIButton *_badButton;
    NSInteger _hits;
    NSInteger _completed;
    NSInteger _stopped;
}
- (void)matchTapped:(UIButton *)sender;
- (void)replaceTapped:(UIButton *)sender;
- (void)badTapped:(UIButton *)sender;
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

    UILabel *title = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Regex"];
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

    // Named groups: pattern/options round-trip, capture
    // count, whole and group ranges, rangeWithName, result
    // type and the owning regex.
    NSString *pattern =
        @"(?<user>[\\w.+-]+)@(?<host>[\\w-]+(?:\\.[\\w-]+)+)";
    NSRegularExpression *email = gateRegex(pattern, 0);
    check([[email pattern] isEqualToString:pattern]);
    check([email options] == 0);
    check([email numberOfCaptureGroups] == 2);
    NSString *text = @"mail bob.smith+tag@example.co.uk now";
    NSTextCheckingResult *match = [email firstMatchInString:text
        options:0 range:gateFull(text)];
    check(match != nil);
    check([match resultType] == 1024);
    check([match numberOfRanges] == 3);
    check([match regularExpression] == email);
    NSRange whole = [match range];
    check(whole.location == 5 && whole.length == 27);
    NSRange user = [match rangeAtIndex:1];
    check(user.location == 5 && user.length == 13);
    NSRange host = [match rangeAtIndex:2];
    check(host.location == 19 && host.length == 13);
    NSRange named = [match rangeWithName:@"user"];
    check(named.location == 5 && named.length == 13);
    named = [match rangeWithName:@"host"];
    check(named.location == 19 && named.length == 13);
    named = [match rangeWithName:@"missing"];
    check(named.location == (NSUInteger)0x7fffffffffffffffULL &&
          named.length == 0);
    check([[text substringWithRange:[match rangeAtIndex:1]]
        isEqualToString:@"bob.smith+tag"]);
    check(gateCount(email, @"a@b.co c@d.io", 0,
        gateFull(@"a@b.co c@d.io")) == 2);
    check([email firstMatchInString:@"no mail here" options:0
        range:gateFull(@"no mail here")] == nil);
    NSRange first = [email rangeOfFirstMatchInString:text
        options:0 range:gateFull(text)];
    check(first.location == 5 && first.length == 27);
    first = [email rangeOfFirstMatchInString:@"none" options:0
        range:gateFull(@"none")];
    check(first.location == (NSUInteger)0x7fffffffffffffffULL &&
          first.length == 0);

    // Non-participating groups read NSNotFound; alternation
    // and lazy quantifiers pick the first/shortest match.
    NSRegularExpression *alt = gateRegex(@"(a)|(b)", 0);
    NSTextCheckingResult *altMatch = [alt firstMatchInString:@"b"
        options:0 range:gateFull(@"b")];
    check([altMatch rangeAtIndex:1].location ==
        (NSUInteger)0x7fffffffffffffffULL);
    check([altMatch rangeAtIndex:2].location == 0 &&
          [altMatch rangeAtIndex:2].length == 1);
    NSRegularExpression *lazy = gateRegex(@"<(.*?)>", 0);
    NSRange lazyRange = [lazy rangeOfFirstMatchInString:@"<a><b>"
        options:0 range:gateFull(@"<a><b>")];
    check(lazyRange.location == 0 && lazyRange.length == 3);
    NSRegularExpression *greedy = gateRegex(@"<(.*)>", 0);
    NSRange greedyRange = [greedy rangeOfFirstMatchInString:@"<a><b>"
        options:0 range:gateFull(@"<a><b>")];
    check(greedyRange.location == 0 && greedyRange.length == 6);

    // UTF-16 ranges: the accented character is one unit.
    NSRegularExpression *digits = gateRegex(@"\\d+", 0);
    NSString *accented = @"caf\u00e9 42";
    NSRange digitRange = [digits rangeOfFirstMatchInString:accented
        options:0 range:gateFull(accented)];
    check(digitRange.location == 5 && digitRange.length == 2);

    // initWithPattern builds the same object shape.
    id error = nil;
    NSRegularExpression *built = [[NSRegularExpression alloc]
        initWithPattern:@"\\d+" options:1 error:&error];
    check(built != nil && error == nil);
    check([built options] == 1);
    check(gateCount(built, @"a1 b22", 0, gateFull(@"a1 b22")) == 2);

    _matchButton = [self buttonWithTitle:@"Match" x:65
        action:@selector(matchTapped:) inView:view];
    _replaceButton = [self buttonWithTitle:@"Replace" x:155
        action:@selector(replaceTapped:) inView:view];
    _badButton = [self buttonWithTitle:@"Bad" x:245
        action:@selector(badTapped:) inView:view];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Regex Ready F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)matchTapped:(UIButton *)sender {
    check(sender == _matchButton);
    // matchesInString returns every non-overlapping match
    // in order; enumerate sees the same, then completion.
    NSRegularExpression *digits = gateRegex(@"\\d+", 0);
    NSString *text = @"a12 b345 c6";
    NSArray *matches = [digits matchesInString:text options:0
        range:gateFull(text)];
    check([matches count] == 3);
    check([[matches objectAtIndex:0] range].location == 1);
    check([[matches objectAtIndex:1] range].location == 5);
    check([[matches objectAtIndex:2] range].location == 10);
    _hits = 0;
    _completed = 0;
    [digits enumerateMatchesInString:text
        options:GateMatchReportCompletion range:gateFull(text)
        usingBlock:^(NSTextCheckingResult *result,
                     NSUInteger flags, BOOL *stop) {
        if (result == nil) {
            check((flags & 2) != 0);
            _completed++;
        } else {
            _hits++;
        }
    }];
    check(_hits == 3 && _completed == 1);
    // Stop ends enumeration after the first match.
    _stopped = 0;
    [digits enumerateMatchesInString:text options:0
        range:gateFull(text)
        usingBlock:^(NSTextCheckingResult *result,
                     NSUInteger flags, BOOL *stop) {
        _stopped++;
        *stop = YES;
    }];
    check(_stopped == 1);

    // Matching options: anchored only at the range start;
    // region bounds anchor ^ and hide outside text from
    // lookbehind unless transparent bounds are set.
    check(gateCount(digits, @"a12", GateMatchAnchored,
        NSMakeRange(0, 3)) == 0);
    check(gateCount(digits, @"a12", GateMatchAnchored,
        NSMakeRange(1, 2)) == 1);
    NSRegularExpression *caret = gateRegex(@"^b", 0);
    check(gateCount(caret, @"ab", 0, NSMakeRange(1, 1)) == 1);
    check(gateCount(caret, @"ab", GateMatchWithoutAnchoringBounds,
        NSMakeRange(1, 1)) == 0);
    NSRegularExpression *behind = gateRegex(@"(?<=a)b", 0);
    check(gateCount(behind, @"ab", 0, NSMakeRange(1, 1)) == 0);
    check(gateCount(behind, @"ab", GateMatchTransparentBounds,
        NSMakeRange(1, 1)) == 1);
    NSRegularExpression *dollar = gateRegex(@"a$", 0);
    check(gateCount(dollar, @"ab", 0, NSMakeRange(0, 1)) == 1);
    NSRegularExpression *altFit = gateRegex(@"ab|a", 0);
    check(gateCount(altFit, @"ab", 0, NSMakeRange(0, 1)) == 1);

    // Pattern options: case-insensitive, dot over line
    // separators, multiline anchors, comments and
    // whitespace, ignore-metacharacters.
    NSRegularExpression *hello =
        gateRegex(@"hello", GateRxCaseInsensitive);
    check(gateCount(hello, @"HELLO hello", 0,
        gateFull(@"HELLO hello")) == 2);
    NSRegularExpression *dot = gateRegex(@"a.b", 0);
    check(gateCount(dot, @"a\nb axb", 0,
        gateFull(@"a\nb axb")) == 1);
    NSRegularExpression *dotAll =
        gateRegex(@"a.b", GateRxDotMatchesLineSeparators);
    check(gateCount(dotAll, @"a\nb axb", 0,
        gateFull(@"a\nb axb")) == 2);
    NSRegularExpression *lines =
        gateRegex(@"^\\d+$", GateRxAnchorsMatchLines);
    check(gateCount(lines, @"12\n34", 0,
        gateFull(@"12\n34")) == 2);
    NSRegularExpression *verbose =
        gateRegex(@"a b # note", GateRxComments);
    check(gateCount(verbose, @"ab", 0, gateFull(@"ab")) == 1);
    NSRegularExpression *literal =
        gateRegex(@"a+b", GateRxIgnoreMetacharacters);
    check(gateCount(literal, @"a+b aab", 0,
        gateFull(@"a+b aab")) == 1);
    check([literal numberOfCaptureGroups] == 0);

    // ICU syntax: \Q quoting, comment and atomic groups,
    // class intersection, word boundaries, backreferences.
    NSRegularExpression *quoted = gateRegex(@"\\Q(a)+\\E", 0);
    check(gateCount(quoted, @"(a)+ (a)a", 0,
        gateFull(@"(a)+ (a)a")) == 1);
    check([quoted numberOfCaptureGroups] == 0);
    NSRegularExpression *comment = gateRegex(@"(?#note)(a)", 0);
    check(gateCount(comment, @"a", 0, gateFull(@"a")) == 1);
    NSRegularExpression *atomic = gateRegex(@"(?>a+)a", 0);
    check(gateCount(atomic, @"aaa", 0, gateFull(@"aaa")) == 0);
    NSRegularExpression *intersect = gateRegex(@"[a-z&&[^e]]+", 0);
    NSRange hit = [intersect rangeOfFirstMatchInString:@"abec"
        options:0 range:gateFull(@"abec")];
    check(hit.location == 0 && hit.length == 2);
    NSRegularExpression *words = gateRegex(@"\\bcat\\b", 0);
    check(gateCount(words, @"cat scatter cat.", 0,
        gateFull(@"cat scatter cat.")) == 2);
    NSRegularExpression *backref = gateRegex(@"(\\w+) \\1", 0);
    check(gateCount(backref, @"go go stop", 0,
        gateFull(@"go go stop")) == 1);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Match Hits:%ld F:%ld@%ld",
        (long)_hits, (long)g_failures, (long)g_first_fail]];
}
- (void)replaceTapped:(UIButton *)sender {
    check(sender == _replaceButton);
    // Template groups swap; $0 is the whole match, \$ a
    // literal dollar, $10 group 1 plus "0" with two groups.
    NSRegularExpression *mail = gateRegex(@"(\\w+)@(\\w+)", 0);
    NSString *text = @"bob@host and amy@site";
    check([[mail stringByReplacingMatchesInString:text options:0
        range:gateFull(text) withTemplate:@"$2/$1"]
        isEqualToString:@"host/bob and site/amy"]);
    check([[mail stringByReplacingMatchesInString:@"bob@host"
        options:0 range:gateFull(@"bob@host")
        withTemplate:@"<$0>"] isEqualToString:@"<bob@host>"]);
    check([[mail stringByReplacingMatchesInString:@"bob@host"
        options:0 range:gateFull(@"bob@host")
        withTemplate:@"\\$$2"] isEqualToString:@"$host"]);
    check([[mail stringByReplacingMatchesInString:@"bob@host"
        options:0 range:gateFull(@"bob@host")
        withTemplate:@"$10"] isEqualToString:@"bob0"]);
    // Replacement respects the search range.
    NSRegularExpression *digits = gateRegex(@"\\d+", 0);
    check([[digits stringByReplacingMatchesInString:@"a1 b2"
        options:0 range:NSMakeRange(0, 2) withTemplate:@"#"]
        isEqualToString:@"a# b2"]);
    // replaceMatches mutates and reports the count.
    NSMutableString *mutable =
        [NSMutableString stringWithString:@"a1 b22 c333"];
    NSUInteger replaced = [digits replaceMatchesInString:mutable
        options:0 range:gateFull(mutable) withTemplate:@"#"];
    check(replaced == 3);
    check([mutable isEqualToString:@"a# b# c#"]);
    // replacementStringForResult with an offset into a
    // shifted copy of the searched string.
    NSTextCheckingResult *match = [mail firstMatchInString:@"bob@host"
        options:0 range:gateFull(@"bob@host")];
    check([[mail replacementStringForResult:match
        inString:@"xxbob@host" offset:2 template:@"$2/$1"]
        isEqualToString:@"host/bob"]);
    check([[mail replacementStringForResult:match
        inString:@"bob@host" offset:0 template:@"$1"]
        isEqualToString:@"bob"]);
    // Escaped pattern matches the literal text; escaped
    // template inserts it verbatim.
    NSString *escaped =
        [NSRegularExpression escapedPatternForString:@"a+b.c"];
    NSRegularExpression *roundTrip = gateRegex(escaped, 0);
    check(gateCount(roundTrip, @"a+b.c aabxc", 0,
        gateFull(@"a+b.c aabxc")) == 1);
    NSString *template =
        [NSRegularExpression escapedTemplateForString:@"$1\\x"];
    check([[digits stringByReplacingMatchesInString:@"a1"
        options:0 range:gateFull(@"a1") withTemplate:template]
        isEqualToString:@"a$1\\x"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Repl host/bob F:%ld@%ld",
        (long)g_failures, (long)g_first_fail]];
}
- (void)badTapped:(UIButton *)sender {
    check(sender == _badButton);
    // Invalid patterns are nil with NSCocoaErrorDomain
    // 2048: dangling quantifiers, unbalanced group/class,
    // reversed range and unknown backreference.
    NSArray *bad = [NSArray arrayWithObjects:
        @"*a", @"a**", @"(a", @"[a-", @"[z-a]", nil];
    NSInteger nilCount = 0;
    for (NSUInteger i = 0; i < [bad count]; i++) {
        id error = nil;
        NSRegularExpression *regex = [NSRegularExpression
            regularExpressionWithPattern:[bad objectAtIndex:i]
            options:0 error:&error];
        check(regex == nil);
        check(error != nil);
        check([[error domain] isEqualToString:@"NSCocoaErrorDomain"]);
        check([error code] == 2048);
        if (regex == nil) nilCount++;
    }
    id error = nil;
    check([[NSRegularExpression alloc] initWithPattern:@"\\2"
        options:0 error:&error] == nil);
    check(error != nil && [error code] == 2048);
    // Valid neighbours of the bad shapes still compile.
    check(gateRegex(@"a\\*b", 0) != nil);
    check(gateRegex(@"[a-]", 0) != nil);
    check(gateRegex(@"{a}", 0) != nil);

    [_swatch setBackgroundColor:[UIColor redColor]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Bad Nil:%ld F:%ld@%ld",
        (long)nilCount, (long)g_failures, (long)g_first_fail]];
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
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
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
