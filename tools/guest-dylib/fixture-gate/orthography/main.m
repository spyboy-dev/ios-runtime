// App-gate fixture: NSOrthography edges. Custom language
// map with canonicalized script codes and dominant-first
// allScripts/allLanguages, default orthographies by
// language tag (region/script subtags, non-Latin scripts,
// unknown language Latn fallback), unknown script nil,
// plain init and re-init, copy/equality/hash, keyed
// archive round-trip. Labels plus swatch pixels (red
// ready, green run, blue edges). Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSKeyedArchiver : NSObject
+ (NSData *)archivedDataWithRootObject:(id)root;
@end

@interface NSKeyedUnarchiver : NSObject
+ (id)unarchiveObjectWithData:(NSData *)data;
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

static BOOL gateStringsEqual(NSArray *array, NSString *joined) {
    return [[array componentsJoinedByString:@","]
        isEqualToString:joined];
}

@interface GateOrthographyViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateOrthographyViewController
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
    [title setText:@"NSOrthography"];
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

    NSDictionary *map = [NSDictionary
        dictionaryWithObjectsAndKeys:
            [NSArray arrayWithObjects:@"ru", @"uk", nil], @"Cyrl",
            [NSArray arrayWithObjects:@"en", @"fr", @"en", nil],
                @"Latn",
            [NSArray arrayWithObjects:@"el", nil], @"Grek",
            nil];
    NSOrthography *ortho = [NSOrthography
        orthographyWithDominantScript:@"latn" languageMap:map];
    check(ortho != nil);
    check([ortho isKindOfClass:[NSOrthography class]]);
    check([ortho isKindOfClass:[NSObject class]]);
    check([[ortho dominantScript] isEqualToString:@"Latn"]);
    check([[ortho dominantLanguage] isEqualToString:@"en"]);
    check(gateStringsEqual([ortho allScripts],
        @"Latn,Cyrl,Grek"));
    check(gateStringsEqual([ortho allLanguages],
        @"en,fr,ru,uk,el"));
    check(gateStringsEqual([ortho languagesForScript:@"CYRL"],
        @"ru,uk"));
    check([[ortho dominantLanguageForScript:@"Grek"]
        isEqualToString:@"el"]);
    NSDictionary *stored = [ortho languageMap];
    check([stored count] == 3);
    check(gateStringsEqual([stored objectForKey:@"Latn"],
        @"en,fr"));
    check([[ortho description]
        containsString:@"dominantScript = Latn"]);

    [_stateLabel setText:gateLabel(@"Ortho Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Default orthographies by language tag.
    struct { NSString *language; NSString *script; } cases[] = {
        {@"en", @"Latn"}, {@"en-US", @"Latn"},
        {@"fr", @"Latn"}, {@"ru", @"Cyrl"},
        {@"el", @"Grek"}, {@"ar", @"Arab"},
        {@"he", @"Hebr"}, {@"hi", @"Deva"},
        {@"zh", @"Hans"}, {@"zh-Hant", @"Hant"},
        {@"zh-TW", @"Hant"}, {@"ja", @"Jpan"},
        {@"ko", @"Kore"}, {@"sr-Latn", @"Latn"},
        {@"xx", @"Latn"},
    };
    for (NSUInteger i = 0; i < sizeof(cases) / sizeof(cases[0]);
         i++) {
        NSOrthography *ortho = [NSOrthography
            defaultOrthographyForLanguage:cases[i].language];
        check(ortho != nil);
        check([[ortho dominantScript]
            isEqualToString:cases[i].script]);
        check(gateStringsEqual([ortho allScripts],
            cases[i].script));
        check([[ortho languagesForScript:cases[i].script]
            count] == 1);
    }
    NSOrthography *english = [NSOrthography
        defaultOrthographyForLanguage:@"en-US"];
    check([[english dominantLanguage] isEqualToString:@"en"]);
    check([NSOrthography supportsSecureCoding]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    NSDictionary *map = [NSDictionary
        dictionaryWithObjectsAndKeys:
            [NSArray arrayWithObjects:@"ru", @"uk", nil], @"Cyrl",
            [NSArray arrayWithObjects:@"en", @"fr", nil], @"Latn",
            nil];
    NSOrthography *ortho = [[NSOrthography alloc]
        initWithDominantScript:@"Latn" languageMap:map];
    // Unknown script answers nil.
    check([ortho languagesForScript:@"Arab"] == nil);
    check([ortho dominantLanguageForScript:@"Arab"] == nil);

    // Copy, equality and hash follow script plus map.
    NSOrthography *copied = [ortho copy];
    check(copied != nil);
    check([copied isEqual:ortho]);
    check([copied hash] == [ortho hash]);
    check(![ortho isEqual:nil]);
    check(![ortho isEqual:@"Latn"]);

    // Keyed archive round-trip keeps script and map.
    NSData *data = [NSKeyedArchiver
        archivedDataWithRootObject:ortho];
    check(data != nil && [data length] > 0);
    NSOrthography *restored = [NSKeyedUnarchiver
        unarchiveObjectWithData:data];
    check([restored isKindOfClass:[NSOrthography class]]);
    check([restored isEqual:ortho]);
    check([[restored dominantLanguage] isEqualToString:@"en"]);
    check(gateStringsEqual([restored allLanguages],
        @"en,fr,ru,uk"));

    // Plain init is English Latin; re-init replaces, and
    // a dominant script outside the map has no dominant
    // language.
    NSOrthography *plain = [[NSOrthography alloc] init];
    check([[plain dominantScript] isEqualToString:@"Latn"]);
    check([[plain dominantLanguage] isEqualToString:@"en"]);
    plain = [plain initWithDominantScript:@"Arab"
        languageMap:[NSDictionary dictionaryWithObject:
            [NSArray arrayWithObjects:@"ru", nil]
            forKey:@"Cyrl"]];
    check([[plain dominantScript] isEqualToString:@"Arab"]);
    check([plain dominantLanguage] == nil);
    check(gateStringsEqual([plain allScripts], @"Cyrl"));

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateOrthographyAppDelegate : NSObject {
    UIWindow *_window;
    GateOrthographyViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateOrthographyAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateOrthographyViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateOrthographyAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
