// App-gate fixture:
// NSMorphologyCustomPronoun
// edges. The five pronoun forms
// held as real strings
// in-process, nil unset;
// supported languages and
// required keys for the
// agreement languages modelled
// here. Invalid values raise in
// the foundation unit test; the
// guest reaches valid values
// only. Labels plus swatch
// (red/green/blue).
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

@interface GateMorphologyCustomPronounViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSMorphologyCustomPronoun *_custom;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateMorphologyCustomPronounViewController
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
    [title setText:@"MorphologyCustomPronoun"];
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

    // Plain init, all forms nil;
    // en supported with five
    // required keys, ja not.
    _custom = [[NSMorphologyCustomPronoun alloc] init];
    check(_custom != nil);
    check([_custom isKindOfClass:
        [NSMorphologyCustomPronoun class]]);
    check([_custom subjectForm] == nil);
    check([_custom objectForm] == nil);
    check([_custom possessiveForm] == nil);
    check([_custom possessiveAdjectiveForm] == nil);
    check([_custom reflexiveForm] == nil);
    check([NSMorphologyCustomPronoun
        isSupportedForLanguage:@"en"]);
    check(![NSMorphologyCustomPronoun
        isSupportedForLanguage:@"ja"]);
    check([(id)[NSMorphologyCustomPronoun
        requiredKeysForLanguage:@"en"] count] == 5);
    check([(id)[NSMorphologyCustomPronoun
        requiredKeysForLanguage:@"ja"] count] == 0);

    [_stateLabel setText:
        gateLabel(@"MorphologyCustomPronoun Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Held five forms.
    [_custom setSubjectForm:@"xe"];
    [_custom setObjectForm:@"xem"];
    [_custom setPossessiveForm:@"xyrs"];
    [_custom setPossessiveAdjectiveForm:@"xyr"];
    [_custom setReflexiveForm:@"xemself"];
    check([[_custom subjectForm]
        isEqualToString:@"xe"]);
    check([[_custom objectForm]
        isEqualToString:@"xem"]);
    check([[_custom possessiveForm]
        isEqualToString:@"xyrs"]);
    check([[_custom possessiveAdjectiveForm]
        isEqualToString:@"xyr"]);
    check([[_custom reflexiveForm]
        isEqualToString:@"xemself"]);
    check([[_custom description] length] > 0);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Copy value equality, nil
    // setter clears, re-init
    // clears held forms, hash.
    NSMorphologyCustomPronoun *copy = [_custom copy];
    check(copy != nil && copy != _custom);
    check([_custom isEqual:copy]);
    check([_custom hash] == [copy hash]);
    [_custom setSubjectForm:nil];
    check([_custom subjectForm] == nil);
    check(![_custom isEqual:copy]);
    [_custom init];
    check([_custom objectForm] == nil);
    check([_custom reflexiveForm] == nil);
    check(![_custom isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateMorphologyCustomPronounAppDelegate : NSObject {
    UIWindow *_window;
    GateMorphologyCustomPronounViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateMorphologyCustomPronounAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateMorphologyCustomPronounViewController alloc] init];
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
                [GateMorphologyCustomPronounAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
