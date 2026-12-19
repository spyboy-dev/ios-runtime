// App-gate fixture: Progress. A UIProgressView plus a
// UIActivityIndicatorView, the loading shape real apps use.
// Programmatic progress clamps to [0, 1] and style/tint
// round-trip; Advance steps 25% at a time and clamps at
// 100%. The spinner uses the modern initWithStyle:/style/
// animating API, starts stopped and hidden
// (hidesWhenStopped defaults YES), Start/Stop are
// idempotent, and hidesWhenStopped=NO shows a stopped
// spinner. Sender identity and exact values are checked
// guest-side; the host checks the exact label plus the
// red fill and blue spokes in the rendered frame.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
#define check(condition) do { \
    if (!(condition)) { \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

@interface GateProgressViewController : UIViewController {
    UIProgressView *_progress;
    UIActivityIndicatorView *_spinner;
    UILabel *_stateLabel;
    UIButton *_advanceButton;
    UIButton *_startButton;
    UIButton *_stopButton;
}
- (void)advanceTapped:(UIButton *)sender;
- (void)startTapped:(UIButton *)sender;
- (void)stopTapped:(UIButton *)sender;
- (void)updateLabel;
@end

@implementation GateProgressViewController
- (void)updateLabel {
    [_stateLabel setText:[NSString stringWithFormat:
        @"Progress: %ld%% Animating: %@ F:%ld@%ld",
        (long)([_progress progress] * 100.0f),
        [_spinner isAnimating] ? @"YES" : @"NO",
        (long)g_failures, (long)g_first_fail]];
}
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Progress"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _progress = [[UIProgressView alloc]
        initWithProgressViewStyle:UIProgressViewStyleDefault];
    [_progress setFrame:CGRectMake(20, 180, 350, 12)];
    UIColor *red = [UIColor colorWithRed:1 green:0 blue:0 alpha:1];
    UIColor *track = [UIColor colorWithRed:0.9 green:0.9 blue:0.9 alpha:1];
    [_progress setProgressTintColor:red];
    [_progress setTrackTintColor:track];
    [view addSubview:_progress];
    check([_progress progress] == 0);
    check([_progress progressViewStyle] == UIProgressViewStyleDefault);
    check([_progress progressTintColor] == red);
    check([_progress trackTintColor] == track);
    [_progress setProgressViewStyle:UIProgressViewStyleBar];
    check([_progress progressViewStyle] == UIProgressViewStyleBar);
    [_progress setProgressViewStyle:UIProgressViewStyleDefault];
    check([_progress progressViewStyle] == UIProgressViewStyleDefault);
    // Programmatic sets clamp, animated or not.
    [_progress setProgress:1.5f];
    check([_progress progress] == 1.0f);
    [_progress setProgress:-0.5f animated:YES];
    check([_progress progress] == 0.0f);
    [_progress setProgress:0.25f animated:YES];
    check([_progress progress] == 0.25f);

    _spinner = [[UIActivityIndicatorView alloc]
        initWithStyle:UIActivityIndicatorViewStyleLarge];
    check([_spinner style] == UIActivityIndicatorViewStyleLarge);
    check([_spinner activityIndicatorViewStyle] ==
          UIActivityIndicatorViewStyleLarge);
    CGSize intrinsic = [_spinner intrinsicContentSize];
    check(intrinsic.width == 37 && intrinsic.height == 37);
    check(![_spinner isAnimating]);
    check(![_spinner animating]);
    check([_spinner hidesWhenStopped]);
    check([_spinner isHidden]);
    [_spinner setStyle:UIActivityIndicatorViewStyleMedium];
    check([_spinner style] == UIActivityIndicatorViewStyleMedium);
    check([_spinner activityIndicatorViewStyle] ==
          UIActivityIndicatorViewStyleMedium);
    intrinsic = [_spinner intrinsicContentSize];
    check(intrinsic.width == 20 && intrinsic.height == 20);
    [_spinner setActivityIndicatorViewStyle:UIActivityIndicatorViewStyleLarge];
    check([_spinner style] == UIActivityIndicatorViewStyleLarge);
    UIColor *blue = [UIColor colorWithRed:0 green:0 blue:1 alpha:1];
    [_spinner setColor:blue];
    check([_spinner color] == blue);
    // A stopped spinner shows only when hidesWhenStopped is NO.
    [_spinner setHidesWhenStopped:NO];
    check(![_spinner hidesWhenStopped]);
    check(![_spinner isHidden]);
    [_spinner setHidesWhenStopped:YES];
    check([_spinner hidesWhenStopped]);
    check([_spinner isHidden]);
    // The animating property drives start/stop.
    [_spinner setAnimating:YES];
    check([_spinner isAnimating]);
    check([_spinner animating]);
    check(![_spinner isHidden]);
    [_spinner setAnimating:NO];
    check(![_spinner isAnimating]);
    check([_spinner isHidden]);
    [_spinner setFrame:CGRectMake(175, 240, 40, 40)];
    [view addSubview:_spinner];

    _advanceButton = [UIButton buttonWithType:UIButtonTypeSystem];
    [_advanceButton setFrame:CGRectMake(20, 340, 110, 50)];
    [_advanceButton setTitle:@"Advance" forState:UIControlStateNormal];
    [_advanceButton addTarget:self action:@selector(advanceTapped:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:_advanceButton];

    _startButton = [UIButton buttonWithType:UIButtonTypeSystem];
    [_startButton setFrame:CGRectMake(140, 340, 110, 50)];
    [_startButton setTitle:@"Start" forState:UIControlStateNormal];
    [_startButton addTarget:self action:@selector(startTapped:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:_startButton];

    _stopButton = [UIButton buttonWithType:UIButtonTypeSystem];
    [_stopButton setFrame:CGRectMake(260, 340, 110, 50)];
    [_stopButton setTitle:@"Stop" forState:UIControlStateNormal];
    [_stopButton addTarget:self action:@selector(stopTapped:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:_stopButton];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 440, 350, 30)];
    [_stateLabel setFont:[UIFont systemFontOfSize:16]];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];
    [self updateLabel];
}
- (void)advanceTapped:(UIButton *)sender {
    check(sender == _advanceButton);
    float before = [_progress progress];
    [_progress setProgress:before + 0.25f animated:YES];
    float expected = before + 0.25f;
    if (expected > 1.0f) expected = 1.0f;
    check([_progress progress] == expected);
    [self updateLabel];
}
- (void)startTapped:(UIButton *)sender {
    check(sender == _startButton);
    [_spinner startAnimating];
    [_spinner startAnimating];
    check([_spinner isAnimating]);
    check(![_spinner isHidden]);
    [self updateLabel];
}
- (void)stopTapped:(UIButton *)sender {
    check(sender == _stopButton);
    [_spinner stopAnimating];
    [_spinner stopAnimating];
    check(![_spinner isAnimating]);
    check([_spinner isHidden]);
    [self updateLabel];
}
@end

@interface GateProgressAppDelegate : NSObject {
    UIWindow *_window;
    GateProgressViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateProgressAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateProgressViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateProgressAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
