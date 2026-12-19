// App-gate fixture: Effect. A UIVisualEffectView over a
// blue backdrop, the material card shape real apps use for
// bars, sheets, and overlays. The contentView exists from
// the start, is the effect view's only direct subview, and
// tracks its bounds across a resize; a button inside the
// contentView still hit-tests. Dark, Clear, and Light swap
// the effect (identity checked guest-side, material pixel
// checked host-side): a missing contentView, views added
// to the effect view itself, a stale effect after nil, or
// a tint that ignores the style all fail.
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

@interface GateEffectViewController : UIViewController {
    UIVisualEffectView *_effectView;
    UIView *_contentView;
    UILabel *_stateLabel;
    NSInteger _taps;
    NSString *_effectName;
}
- (void)insideTapped:(UIButton *)sender;
- (void)darkTapped:(UIButton *)sender;
- (void)clearTapped:(UIButton *)sender;
- (void)lightTapped:(UIButton *)sender;
- (void)updateLabel;
@end

@implementation GateEffectViewController
- (void)updateLabel {
    [_stateLabel setText:[NSString stringWithFormat:
        @"Effect: %@ Taps: %ld F:%ld@%ld",
        _effectName, (long)_taps, (long)g_failures,
        (long)g_first_fail]];
}
- (void)checkContentView {
    check([_effectView contentView] == _contentView);
    check([_contentView superview] == _effectView);
    check([[_effectView subviews] count] == 1);
    check([[_effectView subviews] objectAtIndex:0] == _contentView);
    CGRect bounds = [_effectView bounds];
    CGRect frame = [_contentView frame];
    check(frame.origin.x == 0 && frame.origin.y == 0);
    check(frame.size.width == bounds.size.width);
    check(frame.size.height == bounds.size.height);
}
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Effect"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    UIView *backdrop = [[UIView alloc] initWithFrame:CGRectMake(20, 190, 350, 210)];
    [backdrop setBackgroundColor:[UIColor systemBlueColor]];
    [view addSubview:backdrop];

    UIBlurEffect *light = [UIBlurEffect effectWithStyle:UIBlurEffectStyleLight];
    check(light != nil);
    check([light isKindOfClass:[UIVisualEffect class]]);
    _effectView = [[UIVisualEffectView alloc] initWithEffect:light];
    [_effectView setFrame:CGRectMake(45, 210, 300, 140)];
    [view addSubview:_effectView];
    check([_effectView effect] == light);
    _contentView = [_effectView contentView];
    check(_contentView != nil);
    [self checkContentView];

    UILabel *material = [[UILabel alloc] initWithFrame:CGRectMake(20, 16, 260, 36)];
    [material setText:@"Material"];
    [material setFont:[UIFont boldSystemFontOfSize:22]];
    [material setTextAlignment:NSTextAlignmentCenter];
    [_contentView addSubview:material];
    check([material superview] == _contentView);

    UIButton *inside = [UIButton buttonWithType:UIButtonTypeSystem];
    [inside setFrame:CGRectMake(75, 100, 150, 50)];
    [inside setTitle:@"Inside" forState:UIControlStateNormal];
    [inside addTarget:self action:@selector(insideTapped:)
        forControlEvents:UIControlEventTouchUpInside];
    [_contentView addSubview:inside];
    check([inside superview] == _contentView);
    [self checkContentView];

    // Resize: the contentView tracks the new bounds and
    // keeps its identity and children.
    [_effectView setFrame:CGRectMake(45, 210, 300, 170)];
    [_effectView layoutIfNeeded];
    [self checkContentView];
    check([[_contentView subviews] count] == 2);

    UIButton *dark = [UIButton buttonWithType:UIButtonTypeSystem];
    [dark setFrame:CGRectMake(20, 440, 110, 50)];
    [dark setTitle:@"Dark" forState:UIControlStateNormal];
    [dark addTarget:self action:@selector(darkTapped:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:dark];

    UIButton *clear = [UIButton buttonWithType:UIButtonTypeSystem];
    [clear setFrame:CGRectMake(140, 440, 110, 50)];
    [clear setTitle:@"Clear" forState:UIControlStateNormal];
    [clear addTarget:self action:@selector(clearTapped:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:clear];

    UIButton *lightButton = [UIButton buttonWithType:UIButtonTypeSystem];
    [lightButton setFrame:CGRectMake(260, 440, 110, 50)];
    [lightButton setTitle:@"Light" forState:UIControlStateNormal];
    [lightButton addTarget:self action:@selector(lightTapped:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:lightButton];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 530, 350, 30)];
    [_stateLabel setFont:[UIFont systemFontOfSize:16]];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];
    _effectName = @"light";
    [self updateLabel];
}
- (void)insideTapped:(UIButton *)sender {
    check([sender superview] == _contentView);
    _taps++;
    [self updateLabel];
}
- (void)darkTapped:(UIButton *)sender {
    UIBlurEffect *dark = [UIBlurEffect effectWithStyle:UIBlurEffectStyleDark];
    [_effectView setEffect:dark];
    check([_effectView effect] == dark);
    [self checkContentView];
    _effectName = @"dark";
    [self updateLabel];
}
- (void)clearTapped:(UIButton *)sender {
    [_effectView setEffect:nil];
    check([_effectView effect] == nil);
    [self checkContentView];
    _effectName = @"none";
    [self updateLabel];
}
- (void)lightTapped:(UIButton *)sender {
    UIVibrancyEffect *vibrancy = [UIVibrancyEffect
        effectForBlurEffect:[UIBlurEffect
            effectWithStyle:UIBlurEffectStyleSystemMaterial]
                      style:UIVibrancyEffectStyleLabel];
    check(vibrancy != nil);
    check([vibrancy isKindOfClass:[UIVisualEffect class]]);
    [_effectView setEffect:vibrancy];
    check([_effectView effect] == vibrancy);
    [self checkContentView];
    _effectName = @"vibrancy";
    [self updateLabel];
}
@end

@interface GateEffectAppDelegate : NSObject {
    UIWindow *_window;
    GateEffectViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateEffectAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateEffectViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateEffectAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
