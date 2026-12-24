// App-gate fixture:
// NSMorphology edges.
// Grammatical gender, number
// and part of speech held as
// real enum values in-process,
// plus one custom pronoun held
// by language; read-only values
// answer notSet and
// userMorphology is fresh
// unspecified. Invalid values
// raise in the foundation unit
// test; the guest reaches valid
// values only. Labels plus
// swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);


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

@interface GateMorphologyViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSMorphology *_morphology;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateMorphologyViewController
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
    [title setText:@"Morphology"];
    [title setFont:[UIFont boldSystemFontOfSize:22]];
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

    // Plain init unspecified, all
    // enum values notSet; fresh
    // userMorphology.
    _morphology = [[NSMorphology alloc] init];
    check(_morphology != nil);
    check([_morphology isKindOfClass:
        [NSMorphology class]]);
    check([_morphology isUnspecified]);
    check([_morphology grammaticalGender] == 0);
    check([_morphology number] == 0);
    check([_morphology partOfSpeech] == 0);
    check([_morphology definiteness] == 0);
    check([_morphology grammaticalCase] == 0);
    NSMorphology *user = [NSMorphology userMorphology];
    check(user != nil && user != _morphology);
    check([user isUnspecified]);

    [_stateLabel setText:
        gateLabel(@"Morphology Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Held gender, number and part
    // of speech; custom pronoun
    // held by language.
    [_morphology setGrammaticalGender:1];
    [_morphology setNumber:2];
    [_morphology setPartOfSpeech:5];
    check([_morphology grammaticalGender] == 1);
    check([_morphology number] == 2);
    check([_morphology partOfSpeech] == 5);
    check(![_morphology isUnspecified]);
    NSMorphology *pronoun =
        [[NSMorphology alloc] init];
    check([_morphology setCustomPronoun:pronoun
        forLanguage:@"en" error:0]);
    check([_morphology
        customPronounForLanguage:@"en"] == pronoun);
    check([_morphology
        customPronounForLanguage:@"fr"] == nil);
    check([[_morphology description] length] > 0);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Copy value equality, re-init
    // clears held values, hash.
    NSMorphology *copy = [_morphology copy];
    check(copy != nil && copy != _morphology);
    check([_morphology isEqual:copy]);
    check([_morphology hash] == [copy hash]);
    [_morphology init];
    check([_morphology isUnspecified]);
    check([_morphology grammaticalGender] == 0);
    check([_morphology
        customPronounForLanguage:@"en"] == nil);
    check(![_morphology isEqual:copy]);
    check(![_morphology isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateMorphologyAppDelegate : NSObject {
    UIWindow *_window;
    GateMorphologyViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateMorphologyAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateMorphologyViewController alloc] init];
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
                [GateMorphologyAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
