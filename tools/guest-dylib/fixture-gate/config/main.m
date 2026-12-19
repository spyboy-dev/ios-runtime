// App-gate fixture: Config. UIButtonConfiguration, the
// iOS 15 button shape real apps use: a filled Continue
// button (red base background, white base foreground,
// capsule corner, large size), Swap re-applies a
// borderedTinted configuration (light blue wash, blue
// text) through the configurationUpdateHandler, Reset
// restores filled. Reading -configuration returns a copy:
// mutating it must not change the button until set back.
// Sender identity, factory defaults, copy semantics, and
// exact colors are checked guest-side; the host checks
// the exact label plus the red/light fill in the frame.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_handler_calls = 0;
#define check(condition) do { \
    if (!(condition)) { \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

@interface GateConfigViewController : UIViewController {
    UIButton *_continueButton;
    UIButton *_swapButton;
    UIButton *_resetButton;
    UILabel *_stateLabel;
    NSInteger _taps;
    BOOL _tinted;
}
- (void)continueTapped:(UIButton *)sender;
- (void)swapTapped:(UIButton *)sender;
- (void)resetTapped:(UIButton *)sender;
- (void)applyFilled;
- (void)updateLabel;
@end

@implementation GateConfigViewController
- (void)updateLabel {
    [_stateLabel setText:[NSString stringWithFormat:
        @"Taps: %ld Style: %@ F:%ld@%ld",
        (long)_taps, _tinted ? @"Tinted" : @"Filled",
        (long)g_failures, (long)g_first_fail]];
}
- (void)applyFilled {
    UIButtonConfiguration *config =
        [UIButtonConfiguration filledButtonConfiguration];
    check([config title] == nil);
    check([config baseBackgroundColor] == nil);
    check([config baseForegroundColor] == nil);
    check([config cornerStyle] ==
          UIButtonConfigurationCornerStyleDynamic);
    check([config buttonSize] == UIButtonConfigurationSizeMedium);
    check(![config showsActivityIndicator]);
    NSDirectionalEdgeInsets insets = [config contentInsets];
    check(insets.top == 6 && insets.leading == 12 &&
          insets.bottom == 6 && insets.trailing == 12);
    [config setTitle:@"Continue"];
    [config setSubtitle:@"One tap"];
    UIColor *red = [UIColor colorWithRed:1 green:0 blue:0 alpha:1];
    [config setBaseBackgroundColor:red];
    [config setBaseForegroundColor:[UIColor whiteColor]];
    [config setCornerStyle:UIButtonConfigurationCornerStyleCapsule];
    [config setButtonSize:UIButtonConfigurationSizeLarge];
    [config setImagePadding:8];
    [config setContentInsets:
        NSDirectionalEdgeInsetsMake(10, 20, 10, 20)];
    [_continueButton setConfiguration:config];
    _tinted = NO;
    check([[_continueButton currentTitle] isEqualToString:@"Continue"]);
    check([_continueButton backgroundColor] == red);
    UIButtonConfiguration *readBack = [_continueButton configuration];
    check(readBack != config);
    check([[readBack title] isEqualToString:@"Continue"]);
    check([[readBack subtitle] isEqualToString:@"One tap"]);
    check([readBack baseBackgroundColor] == red);
    check([readBack cornerStyle] ==
          UIButtonConfigurationCornerStyleCapsule);
    check([readBack buttonSize] == UIButtonConfigurationSizeLarge);
    check([readBack imagePadding] == 8);
    insets = [readBack contentInsets];
    check(insets.top == 10 && insets.leading == 20 &&
          insets.bottom == 10 && insets.trailing == 20);
    // Copy semantics: mutating the copy changes nothing
    // until it is set back on the button.
    [readBack setTitle:@"Mutated"];
    check([[_continueButton currentTitle] isEqualToString:@"Continue"]);
    check([[[_continueButton configuration] title]
        isEqualToString:@"Continue"]);
}
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Config"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    // Every factory builds a distinct usable configuration.
    check([UIButtonConfiguration plainButtonConfiguration] != nil);
    check([UIButtonConfiguration grayButtonConfiguration] != nil);
    check([UIButtonConfiguration tintedButtonConfiguration] != nil);
    check([UIButtonConfiguration borderedButtonConfiguration] != nil);
    check([UIButtonConfiguration borderedProminentButtonConfiguration] != nil);
    check([UIButtonConfiguration borderlessButtonConfiguration] != nil);
    UIButtonConfiguration *plain =
        [UIButtonConfiguration plainButtonConfiguration];
    NSDirectionalEdgeInsets plainInsets = [plain contentInsets];
    check(plainInsets.top == 0 && plainInsets.leading == 0);

    _continueButton = [UIButton buttonWithType:UIButtonTypeSystem];
    [_continueButton setFrame:CGRectMake(20, 180, 350, 50)];
    [_continueButton addTarget:self action:@selector(continueTapped:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:_continueButton];
    check([_continueButton configuration] == nil);
    [self applyFilled];

    [_continueButton setConfigurationUpdateHandler:
        ^(UIButton *button) {
            g_handler_calls++;
            check(button != nil);
        }];
    check([_continueButton configurationUpdateHandler] != nil);
    [_continueButton updateConfiguration];
    check(g_handler_calls == 1);
    check([[_continueButton currentTitle] isEqualToString:@"Continue"]);

    _swapButton = [UIButton buttonWithType:UIButtonTypeSystem];
    [_swapButton setFrame:CGRectMake(20, 340, 170, 50)];
    UIButtonConfiguration *swapConfig =
        [UIButtonConfiguration plainButtonConfiguration];
    [swapConfig setTitle:@"Swap"];
    [_swapButton setConfiguration:swapConfig];
    check([[_swapButton currentTitle] isEqualToString:@"Swap"]);
    [_swapButton addTarget:self action:@selector(swapTapped:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:_swapButton];

    _resetButton = [UIButton buttonWithType:UIButtonTypeSystem];
    [_resetButton setFrame:CGRectMake(200, 340, 170, 50)];
    UIButtonConfiguration *resetConfig =
        [UIButtonConfiguration grayButtonConfiguration];
    [resetConfig setTitle:@"Reset"];
    [_resetButton setConfiguration:resetConfig];
    check([[_resetButton currentTitle] isEqualToString:@"Reset"]);
    [_resetButton addTarget:self action:@selector(resetTapped:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:_resetButton];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 440, 350, 30)];
    [_stateLabel setFont:[UIFont systemFontOfSize:16]];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];
    [self updateLabel];
}
- (void)continueTapped:(UIButton *)sender {
    check(sender == _continueButton);
    _taps++;
    [self updateLabel];
}
- (void)swapTapped:(UIButton *)sender {
    check(sender == _swapButton);
    UIButtonConfiguration *config =
        [UIButtonConfiguration borderedTintedButtonConfiguration];
    [config setTitle:@"Continue"];
    UIColor *wash = [UIColor colorWithRed:0.85 green:0.9 blue:1 alpha:1];
    UIColor *blue = [UIColor colorWithRed:0 green:0 blue:1 alpha:1];
    [config setBaseBackgroundColor:wash];
    [config setBaseForegroundColor:blue];
    [config setShowsActivityIndicator:YES];
    [_continueButton setConfiguration:config];
    _tinted = YES;
    check([_continueButton backgroundColor] == wash);
    check([_continueButton titleColorForState:UIControlStateNormal] == blue);
    check([[_continueButton configuration] showsActivityIndicator]);
    NSInteger before = g_handler_calls;
    [_continueButton updateConfiguration];
    check(g_handler_calls == before + 1);
    check([_continueButton backgroundColor] == wash);
    [self updateLabel];
}
- (void)resetTapped:(UIButton *)sender {
    check(sender == _resetButton);
    [self applyFilled];
    [self updateLabel];
}
@end

@interface GateConfigAppDelegate : NSObject {
    UIWindow *_window;
    GateConfigViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateConfigAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateConfigViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateConfigAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
