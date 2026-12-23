// App-gate fixture:
// NSAttributedStringMarkdownParsingOptions
// edges. Flags, failure policy,
// interpreted syntax and language code
// held as real values in-process; no
// markdown is parsed anywhere.
// Invalid values raise in the foundation
// unit test; the guest reaches valid
// values only.
// Labels plus swatch (red/green/blue).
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

@interface GateMarkdownParsingOptionsViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSAttributedStringMarkdownParsingOptions *_options;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateMarkdownParsingOptionsViewController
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
    [title setText:@"MarkdownParsingOptions"];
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

    // Plain init: Apple defaults, flags off,
    // policy 0, syntax 0, no language code.
    _options =
        [[NSAttributedStringMarkdownParsingOptions alloc] init];
    check(_options != nil);
    check([_options isKindOfClass:
        [NSAttributedStringMarkdownParsingOptions class]]);
    check([_options allowsExtendedAttributes] == NO);
    check([_options appliesSourcePositionAttributes] == NO);
    check([_options failurePolicy] == 0);
    check([_options interpretedSyntax] == 0);
    check([_options languageCode] == nil);
    check([[_options description] containsString:
        @"NSAttributedStringMarkdownParsingOptions"]);
    check([[_options description] containsString:
        @"allowsExtendedAttributes: false"]);
    check([[_options description] containsString:
        @"failurePolicy: 0"]);
    check([[_options description] containsString:
        @"interpretedSyntax: 0"]);
    check([[_options description] containsString:
        @"languageCode: none"]);

    [_stateLabel setText:
        gateLabel(@"MarkdownParsingOptions Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Setters hold validated real values.
    [_options setAllowsExtendedAttributes:YES];
    [_options setAppliesSourcePositionAttributes:YES];
    [_options setFailurePolicy:1];
    [_options setInterpretedSyntax:2];
    [_options setLanguageCode:@"en"];
    check([_options allowsExtendedAttributes] == YES);
    check([_options appliesSourcePositionAttributes] == YES);
    check([_options failurePolicy] == 1);
    check([_options interpretedSyntax] == 2);
    check([[_options languageCode] isEqualToString:@"en"]);
    check([[_options description] containsString:
        @"allowsExtendedAttributes: true"]);
    check([[_options description] containsString:
        @"languageCode: en"]);
    check([_options isEqual:_options]);
    check(![_options isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil language code clears; re-init
    // restores defaults.
    [_options setLanguageCode:nil];
    check([_options languageCode] == nil);
    NSAttributedStringMarkdownParsingOptions *other =
        [[NSAttributedStringMarkdownParsingOptions alloc] init];
    check(other != nil && other != _options);
    [_options init];
    check([_options allowsExtendedAttributes] == NO);
    check([_options appliesSourcePositionAttributes] == NO);
    check([_options failurePolicy] == 0);
    check([_options interpretedSyntax] == 0);
    check([_options languageCode] == nil);
    check(![_options isEqual:other]);
    check([_options hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateMarkdownParsingOptionsAppDelegate : NSObject {
    UIWindow *_window;
    GateMarkdownParsingOptionsViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateMarkdownParsingOptionsAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateMarkdownParsingOptionsViewController alloc] init];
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
                [GateMarkdownParsingOptionsAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
