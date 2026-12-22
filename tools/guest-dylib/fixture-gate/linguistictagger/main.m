// App-gate fixture: NSLinguisticTagger edges. Available
// schemes by unit and language, lexical/name/lemma tags
// with exact token ranges, omit options, JoinNames,
// enumerate blocks (instance, unit and class spellings),
// possible tags with scores, sentence/token ranges,
// orthography handling, dominant language by script and
// stopwords. Labels plus swatch pixels (red ready, green
// run, blue edges). Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSValue (GateRange)
- (NSRange)rangeValue;
@end

static NSInteger g_seen = 0;
static NSString *g_joined = @"";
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

static BOOL gateStringsEqual(NSArray *array, NSString *joined) {
    return [[array componentsJoinedByString:@","]
        isEqualToString:joined];
}

static BOOL gateRangeEqual(NSRange range,
                           NSUInteger location,
                           NSUInteger length) {
    return range.location == location && range.length == length;
}

static NSString *gateText(void) {
    return @"The quick brown fox jumps over 42 lazy dogs. "
           @"Mary Smith lives in New York City!";
}

static NSArray *gateSchemes(void) {
    return [NSArray arrayWithObjects:
        NSLinguisticTagSchemeTokenType,
        NSLinguisticTagSchemeLexicalClass,
        NSLinguisticTagSchemeNameType,
        NSLinguisticTagSchemeNameTypeOrLexicalClass,
        NSLinguisticTagSchemeLemma,
        NSLinguisticTagSchemeLanguage,
        NSLinguisticTagSchemeScript, nil];
}

@interface GateTaggerViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateTaggerViewController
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
    [title setText:@"NSLinguisticTagger"];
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
    [self buttonWithTitle:@"Run" x:60
        action:@selector(runTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    // Available schemes by unit and language.
    NSArray *wordEn = [NSLinguisticTagger
        availableTagSchemesForUnit:NSLinguisticTaggerUnitWord
        language:@"en"];
    check([wordEn count] == 7);
    check([wordEn containsObject:NSLinguisticTagSchemeLemma]);
    NSArray *sentenceEn = [NSLinguisticTagger
        availableTagSchemesForUnit:NSLinguisticTaggerUnitSentence
        language:@"en"];
    check(gateStringsEqual(sentenceEn,
        @"NSLinguisticTagSchemeLanguage,"
        @"NSLinguisticTagSchemeScript"));
    NSArray *wordZh = [NSLinguisticTagger
        availableTagSchemesForUnit:NSLinguisticTaggerUnitWord
        language:@"zh"];
    check([wordZh count] == 4);
    check(![wordZh containsObject:NSLinguisticTagSchemeLemma]);
    check([[NSLinguisticTagger
        availableTagSchemesForLanguage:@"en"] count] == 7);

    NSString *text = gateText();
    NSLinguisticTagger *tagger = [[NSLinguisticTagger alloc]
        initWithTagSchemes:gateSchemes() options:0];
    check(tagger != nil);
    check([tagger isKindOfClass:[NSLinguisticTagger class]]);
    check([tagger isKindOfClass:[NSObject class]]);
    check([[tagger tagSchemes] count] == 7);
    check([tagger string] == nil);
    check([tagger dominantLanguage] == nil);
    [tagger setString:text];
    check([[tagger string] isEqualToString:text]);
    check([[tagger dominantLanguage] isEqualToString:@"en"]);
    check([[[tagger orthography] dominantScript]
        isEqualToString:@"Latn"]);
    check([[[tagger orthography] dominantLanguage]
        isEqualToString:@"en"]);

    // Lexical tags with omit options and token ranges.
    NSArray *ranges = nil;
    NSArray *tags = [tagger
        tagsInRange:NSMakeRange(0, [text length])
        scheme:NSLinguisticTagSchemeLexicalClass
        options:NSLinguisticTaggerOmitWhitespace |
                NSLinguisticTaggerOmitPunctuation
        tokenRanges:&ranges];
    check(gateStringsEqual(tags,
        @"Determiner,Adjective,Adjective,Noun,Verb,"
        @"Preposition,Number,Adjective,Noun,Noun,Noun,Verb,"
        @"Preposition,Adjective,Noun,Noun"));
    check([ranges count] == [tags count]);
    check(gateRangeEqual([[ranges objectAtIndex:3] rangeValue],
        16, 3));
    check(gateRangeEqual([[ranges objectAtIndex:6] rangeValue],
        31, 2));

    // Name type or lexical class, and name type alone.
    NSArray *named = [tagger
        tagsInRange:NSMakeRange(0, [text length])
        unit:NSLinguisticTaggerUnitWord
        scheme:NSLinguisticTagSchemeNameTypeOrLexicalClass
        options:NSLinguisticTaggerOmitWhitespace |
                NSLinguisticTaggerOmitPunctuation
        tokenRanges:(NSArray **)0];
    check(gateStringsEqual(named,
        @"Determiner,Adjective,Adjective,Noun,Verb,"
        @"Preposition,Number,Adjective,Noun,PersonalName,"
        @"PersonalName,Verb,Preposition,Adjective,"
        @"PersonalName,PlaceName"));
    NSArray *names = [tagger
        tagsInRange:NSMakeRange(0, [text length])
        scheme:NSLinguisticTagSchemeNameType
        options:0 tokenRanges:(NSArray **)0];
    check(gateStringsEqual(names,
        @"PersonalName,PersonalName,PersonalName,PlaceName"));

    [_stateLabel setText:gateLabel(@"Tagger Ready")];
}

- (void)runTapped:(UIButton *)sender {
    NSString *text = gateText();
    NSLinguisticTagger *tagger = [[NSLinguisticTagger alloc]
        initWithTagSchemes:gateSchemes() options:0];
    [tagger setString:text];

    // Tag at index, every spelling, with out ranges.
    NSRange token = NSMakeRange(0, 0);
    NSRange sentence = NSMakeRange(0, 0);
    NSString *tag = [tagger tagAtIndex:16
        scheme:NSLinguisticTagSchemeLexicalClass
        tokenRange:&token sentenceRange:&sentence];
    check([tag isEqualToString:@"Noun"]);
    check(gateRangeEqual(token, 16, 3));
    check(gateRangeEqual(sentence, 0, 45));
    tag = [tagger tagAtIndex:31
        unit:NSLinguisticTaggerUnitWord
        scheme:NSLinguisticTagSchemeTokenType
        tokenRange:&token];
    check([tag isEqualToString:@"Word"]);
    check(gateRangeEqual(token, 31, 2));
    tag = [tagger tagAtIndex:43
        scheme:NSLinguisticTagSchemeLexicalClass
        tokenRange:&token];
    check([tag isEqualToString:@"SentenceTerminator"]);
    check(gateRangeEqual(token, 43, 1));

    // Sentence and token ranges.
    check(gateRangeEqual(
        [tagger sentenceRangeForRange:NSMakeRange(50, 5)],
        45, 34));
    check(gateRangeEqual(
        [tagger tokenRangeAtIndex:46
            unit:NSLinguisticTaggerUnitWord], 45, 4));
    check(gateRangeEqual(
        [tagger tokenRangeAtIndex:46
            unit:NSLinguisticTaggerUnitSentence], 45, 34));
    check(gateRangeEqual(
        [tagger tokenRangeAtIndex:46
            unit:NSLinguisticTaggerUnitDocument], 0, 79));

    // Enumerate instance spelling with stop.
    g_seen = 0;
    g_joined = @"";
    [tagger enumerateTagsInRange:NSMakeRange(0, [text length])
        scheme:NSLinguisticTagSchemeTokenType
        options:NSLinguisticTaggerOmitWhitespace
        usingBlock:^(NSString *value, NSRange tokenRange,
                     NSRange sentenceRange, BOOL *stop) {
            g_seen++;
            g_joined = [g_joined stringByAppendingFormat:
                @"%@%lu,%lu;", value,
                (unsigned long)tokenRange.location,
                (unsigned long)tokenRange.length];
            if (g_seen == 3) *stop = YES;
        }];
    check(g_seen == 3);
    check([g_joined isEqualToString:@"Word0,3;Word4,5;Word10,5;"]);

    // Enumerate unit spelling: sentence language tags.
    g_seen = 0;
    g_joined = @"";
    [tagger enumerateTagsInRange:NSMakeRange(0, [text length])
        unit:NSLinguisticTaggerUnitSentence
        scheme:NSLinguisticTagSchemeLanguage
        options:0
        usingBlock:^(NSString *value, NSRange tokenRange,
                     NSRange sentenceRange, BOOL *stop) {
            g_seen++;
            g_joined = [g_joined stringByAppendingFormat:
                @"%@%lu,%lu;", value,
                (unsigned long)tokenRange.location,
                (unsigned long)tokenRange.length];
        }];
    check(g_seen == 2);
    check([g_joined isEqualToString:@"en0,45;en45,34;"]);

    // Class spellings: tags, tag, enumerate, lemma.
    NSArray *classRanges = nil;
    NSArray *lemmas = [NSLinguisticTagger
        tagsForString:@"The children went running."
        range:NSMakeRange(0, 26)
        unit:NSLinguisticTaggerUnitWord
        scheme:NSLinguisticTagSchemeLemma
        options:NSLinguisticTaggerOmitWhitespace |
                NSLinguisticTaggerOmitPunctuation
        orthography:nil tokenRanges:&classRanges];
    check(gateStringsEqual(lemmas, @"the,child,go,run"));
    check([classRanges count] == 4);
    tag = [NSLinguisticTagger tagForString:@"Hello world"
        atIndex:6 unit:NSLinguisticTaggerUnitWord
        scheme:NSLinguisticTagSchemeTokenType
        orthography:nil tokenRange:&token];
    check([tag isEqualToString:@"Word"]);
    check(gateRangeEqual(token, 6, 5));
    g_seen = 0;
    [NSLinguisticTagger
        enumerateTagsForString:@"One two three"
        range:NSMakeRange(0, 13)
        unit:NSLinguisticTaggerUnitWord
        scheme:NSLinguisticTagSchemeLexicalClass
        options:NSLinguisticTaggerOmitWhitespace
        orthography:nil
        usingBlock:^(NSString *value, NSRange tokenRange,
                     NSRange sentenceRange, BOOL *stop) {
            g_seen++;
        }];
    check(g_seen == 3);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    NSString *text = gateText();
    NSLinguisticTagger *tagger = [[NSLinguisticTagger alloc]
        initWithTagSchemes:gateSchemes() options:0];
    [tagger setString:text];

    // JoinNames merges consecutive names.
    NSArray *ranges = nil;
    NSArray *joinedNames = [tagger
        tagsInRange:NSMakeRange(0, [text length])
        scheme:NSLinguisticTagSchemeNameType
        options:NSLinguisticTaggerJoinNames
        tokenRanges:&ranges];
    check([joinedNames count] == 2);
    check(gateRangeEqual([[ranges objectAtIndex:0] rangeValue],
        45, 10));
    check(gateRangeEqual([[ranges objectAtIndex:1] rangeValue],
        69, 9));

    // OmitWords leaves punctuation and whitespace.
    NSArray *rest = [tagger
        tagsInRange:NSMakeRange(0, 44)
        scheme:NSLinguisticTagSchemeTokenType
        options:NSLinguisticTaggerOmitWords
        tokenRanges:(NSArray **)0];
    check(gateStringsEqual(rest,
        @"Whitespace,Whitespace,Whitespace,Whitespace,"
        @"Whitespace,Whitespace,Whitespace,Whitespace,"
        @"Punctuation"));

    // Possible tags with scores.
    NSRange token = NSMakeRange(0, 0);
    NSRange sentence = NSMakeRange(0, 0);
    NSArray *scores = nil;
    NSArray *possible = [tagger possibleTagsAtIndex:20
        scheme:NSLinguisticTagSchemeLexicalClass
        tokenRange:&token sentenceRange:&sentence
        scores:&scores];
    check([possible count] >= 1);
    check([[possible objectAtIndex:0] isEqualToString:@"Verb"]);
    check([scores count] == [possible count]);
    check([[scores objectAtIndex:0] doubleValue] > 0.5);
    check(gateRangeEqual(token, 20, 5));
    check(gateRangeEqual(sentence, 0, 45));

    // Orthography set, ranged, and at index.
    NSOrthography *french = [NSOrthography
        defaultOrthographyForLanguage:@"fr"];
    [tagger setOrthography:french range:NSMakeRange(45, 34)];
    NSRange effective = NSMakeRange(0, 0);
    NSOrthography *at = [tagger orthographyAtIndex:50
        effectiveRange:&effective];
    check([[at dominantLanguage] isEqualToString:@"fr"]);
    check(gateRangeEqual(effective, 45, 34));
    at = [tagger orthographyAtIndex:0 effectiveRange:&effective];
    check([[at dominantLanguage] isEqualToString:@"en"]);
    check(gateRangeEqual(effective, 0, 79));
    [tagger setOrthography:nil];
    check([[[tagger orthography] dominantLanguage]
        isEqualToString:@"en"]);
    [tagger stringEditedInRange:NSMakeRange(0, 3)
        changeInLength:1];

    // Dominant language by script and stopwords.
    check([[NSLinguisticTagger dominantLanguageForString:
        @"Le chat est dans la maison et le chien est "
        @"dans le jardin"] isEqualToString:@"fr"]);
    check([[NSLinguisticTagger dominantLanguageForString:
        @"El perro y el gato estan en la casa con "
        @"los ninos"] isEqualToString:@"es"]);
    check([[NSLinguisticTagger dominantLanguageForString:
        @"\u041f\u0440\u0438\u0432\u0435\u0442 "
        @"\u043c\u0438\u0440"] isEqualToString:@"ru"]);
    check([[NSLinguisticTagger dominantLanguageForString:
        @"\u3053\u3093\u306b\u3061\u306f"
        @"\u4e16\u754c"] isEqualToString:@"ja"]);
    check([[NSLinguisticTagger dominantLanguageForString:
        @"\u4f60\u597d\u4e16\u754c"] isEqualToString:@"zh"]);
    check([[NSLinguisticTagger dominantLanguageForString:
        @"\uc548\ub155\ud558\uc138\uc694"]
        isEqualToString:@"ko"]);
    check([NSLinguisticTagger dominantLanguageForString:@""] == nil);
    check([NSLinguisticTagger
        dominantLanguageForString:@"12345"] == nil);

    // Plain init and re-init.
    NSLinguisticTagger *plain = [[NSLinguisticTagger alloc] init];
    check([[plain tagSchemes] count] == 0);
    check([plain string] == nil);
    plain = [plain initWithTagSchemes:
        [NSArray arrayWithObject:NSLinguisticTagSchemeLemma]
        options:0];
    check([[plain tagSchemes] count] == 1);
    [plain setString:@"Dogs"];
    check([[plain dominantLanguage] isEqualToString:@"en"]);
    [plain setString:nil];
    check([plain string] == nil);
    check([plain dominantLanguage] == nil);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateTaggerAppDelegate : NSObject {
    UIWindow *_window;
    GateTaggerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateTaggerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateTaggerViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateTaggerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
