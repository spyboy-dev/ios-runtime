// Utility sample: Calculator. Our own fixture, built from
// this source, so CI always runs a calculator row without
// provisioning a third-party IPA. Digit, operator, and
// equals buttons drive a real accumulator; the gate taps
// 7 + 8 = and expects the display label "15".
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface CalculatorViewController : UIViewController {
    UILabel *_display;
    NSInteger _accumulator;
    NSInteger _entry;
    BOOL _entering;
    BOOL _pendingAdd;
}
- (void)digit:(UIButton *)sender;
- (void)plus:(UIButton *)sender;
- (void)equals:(UIButton *)sender;
- (void)clear:(UIButton *)sender;
@end

@implementation CalculatorViewController
- (UIButton *)key:(NSString *)title x:(CGFloat)x y:(CGFloat)y
           action:(SEL)action inView:(UIView *)view {
    UIButton *b = [UIButton buttonWithType:UIButtonTypeSystem];
    [b setFrame:CGRectMake(x, y, 80, 60)];
    [b setTitle:title forState:UIControlStateNormal];
    [b setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [b setBackgroundColor:[UIColor systemBlueColor]];
    [b addTarget:self action:action
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:b];
    return b;
}
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Calculator"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];
    _display = [[UILabel alloc] initWithFrame:CGRectMake(20, 120, 350, 60)];
    [_display setText:@"0"];
    [_display setFont:[UIFont boldSystemFontOfSize:36]];
    [_display setTextAlignment:NSTextAlignmentCenter];
    [_display setTextColor:[UIColor systemBlueColor]];
    [view addSubview:_display];
    [self key:@"7" x:20 y:220 action:@selector(digit:) inView:view];
    [self key:@"8" x:115 y:220 action:@selector(digit:) inView:view];
    [self key:@"9" x:210 y:220 action:@selector(digit:) inView:view];
    [self key:@"+" x:305 y:220 action:@selector(plus:) inView:view];
    [self key:@"4" x:20 y:300 action:@selector(digit:) inView:view];
    [self key:@"5" x:115 y:300 action:@selector(digit:) inView:view];
    [self key:@"6" x:210 y:300 action:@selector(digit:) inView:view];
    [self key:@"=" x:305 y:300 action:@selector(equals:) inView:view];
    [self key:@"C" x:20 y:380 action:@selector(clear:) inView:view];
    check([_display superview] == view);
}
- (void)show:(NSInteger)value {
    [_display setText:[NSString stringWithFormat:@"%ld", (long)value]];
}
- (void)digit:(UIButton *)sender {
    NSInteger d = [[sender titleForState:UIControlStateNormal] integerValue];
    _entry = _entering ? _entry * 10 + d : d;
    _entering = YES;
    [self show:_entry];
}
- (void)plus:(UIButton *)sender {
    _accumulator = _pendingAdd ? _accumulator + _entry : _entry;
    _pendingAdd = YES;
    _entering = NO;
    [self show:_accumulator];
}
- (void)equals:(UIButton *)sender {
    if (_pendingAdd) _accumulator += _entry;
    else _accumulator = _entry;
    _pendingAdd = NO;
    _entering = NO;
    _entry = _accumulator;
    [self show:_accumulator];
}
- (void)clear:(UIButton *)sender {
    _accumulator = 0;
    _entry = 0;
    _entering = NO;
    _pendingAdd = NO;
    [self show:0];
}
@end

@interface CalculatorAppDelegate : NSObject {
    UIWindow *_window;
    CalculatorViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation CalculatorAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[CalculatorViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([CalculatorAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
