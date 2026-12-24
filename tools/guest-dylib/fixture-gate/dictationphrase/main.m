// App-gate fixture:
// UIDictationPhrase edges.
// Text and alternatives
// held real; no dictation is
// recognized or faked.
// Labels plus swatch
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

static BOOL doubleEq(double a, double b) {
    double d = a - b;
    if (d < 0) d = -d;
    return d < 0.001;
}


@interface GateDictationPhraseViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIDictationPhrase *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateDictationPhraseViewController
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
    [title setText:@"DictationPhrase"];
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

    // Plain init: empty text, no
    // alternatives invented.
    _subject = [[UIDictationPhrase alloc] init];
    check(_subject != nil);
    check([[_subject text] length] == 0);
    check([[_subject alternativeInterpretations]
        count] == 0);

    [_stateLabel setText:
        gateLabel(@"DictationPhrase Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Value init holds text and
    // alternatives exactly.
    UIDictationPhrase *phrase =
        [[UIDictationPhrase alloc]
            initWithText:@"hello world"
            alternativeInterpretations:
                [NSArray arrayWithObjects:
                    @"hello word", @"hullo world",
                    nil]];
    check(phrase != nil);
    check([[phrase text]
        isEqualToString:@"hello world"]);
    check([[phrase alternativeInterpretations]
        count] == 2);
    check([[[phrase alternativeInterpretations]
        objectAtIndex:0]
        isEqualToString:@"hello word"]);
    check([[_subject text] length] == 0);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil text is refused and old
    // values stay; nil alternatives
    // hold as empty; description
    // names the class.
    UIDictationPhrase *bad =
        [[UIDictationPhrase alloc]
            initWithText:nil
            alternativeInterpretations:nil];
    check(bad == nil);
    UIDictationPhrase *solo =
        [[UIDictationPhrase alloc]
            initWithText:@"solo"
            alternativeInterpretations:nil];
    check(solo != nil);
    check([[solo alternativeInterpretations]
        count] == 0);
    check([[_subject text] length] == 0);
    check([[_subject description]
        containsString:@"UIDictationPhrase"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateDictationPhraseAppDelegate : NSObject {
    UIWindow *_window;
    GateDictationPhraseViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDictationPhraseAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDictationPhraseViewController alloc] init];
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
                [GateDictationPhraseAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
