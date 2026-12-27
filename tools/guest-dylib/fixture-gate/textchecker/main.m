// App-gate fixture:
// textchecker edges.
// Values held real; nothing
// shown, run or faked.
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



@interface GateViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UITextChecker *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateViewController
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
    [title setText:@"TextChecker"];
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
_subject = [[UITextChecker alloc] init];
    check(_subject != nil);
    check([[_subject ignoredWords] count] == 0);
    check([[_subject availableLanguages] count] == 0);
    check([_subject description] != nil);
    [_stateLabel setText:gateLabel(@"TextChecker Ready")];
}

- (void)runTapped:(UIButton *)sender {
[_subject setIgnoredWords:
        [NSArray arrayWithObjects:@"spyboy", @"termx", nil]];
    [_subject ignoreWord:@"spytube"];
    [_subject ignoreWord:@"spytube"];
    check([[_subject ignoredWords] count] == 3);
    check([[[_subject ignoredWords] objectAtIndex:0]
        isEqualToString:@"spyboy"]);
    [_subject learnWord:@"kernarium"];
    check([_subject hasLearnedWord:@"kernarium"]);
    check([UITextChecker hasLearnedWord:@"kernarium"]);
    [UITextChecker unlearnWord:@"kernarium"];
    check(![_subject hasLearnedWord:@"kernarium"]);
    NSRange bad = [_subject
        rangeOfMisspelledWordInString:@"helo wrld"
        range:NSMakeRange(0, 9) startingAt:0 wrap:YES
        language:@"en_US"];
    check(bad.location == NSNotFound);
    check(bad.length == 0);
    check([_subject guessesForWordRange:NSMakeRange(0, 4)
        inString:@"helo" language:nil] == nil);
    check([_subject completionsForPartialWordRange:
        NSMakeRange(0, 2) inString:@"he"
        language:nil] == nil);
    [_subject ignoreGrammarRange:NSMakeRange(0, 4)
        inSentence:@"helo wrld"];
    [_subject requestGrammarCheckingOf:@"helo"
        range:NSMakeRange(0, 4) waitForAllResults:NO
        completionHandler:nil];
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
check([_subject isEqual:_subject]);
    check(![_subject isEqual:nil]);
    check(![_subject respondsToSelector:
        @selector(setAvailableLanguages:)]);
    check(![_subject respondsToSelector:
        @selector(cursorView)]);
    [_subject ignoreWord:@""];
    [_subject ignoreWord:nil];
    [_subject learnWord:@""];
    check(![_subject hasLearnedWord:@""]);
    check([[_subject ignoredWords] count] == 3);
    [_subject setIgnoredWords:
        [NSArray arrayWithObject:@""]];
    check([[_subject ignoredWords] count] == 3);
    NSRange oob = [_subject
        rangeOfMisspelledWordInString:@"hi"
        range:NSMakeRange(0, 9) startingAt:0 wrap:YES
        language:nil];
    check(oob.location == NSNotFound);
    check([_subject guessesForWordRange:NSMakeRange(3, 4)
        inString:@"helo" language:nil] == nil);
    [_subject setIgnoredWords:nil];
    check([[_subject ignoredWords] count] == 0);
    [_subject init];
    check([[_subject ignoredWords] count] == 0);
    UITextChecker *fresh =
        [[UITextChecker alloc] initWithCoder:nil];
    check(fresh != nil);
    check([[fresh ignoredWords] count] == 0);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}

@end

@interface GateAppDelegate : NSObject {
    UIWindow *_window;
    GateViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateViewController alloc] init];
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
                [GateAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
