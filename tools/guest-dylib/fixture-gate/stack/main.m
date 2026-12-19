// App-gate fixture: Stack. A UIStackView, the layout
// shape real apps build screens from. Three colored
// arranged subviews in a 350x60 horizontal stack at
// 20,140 with spacing 10: distribution Fill stretches
// the first child (230,50,50), FillEqually gives
// 110,110,110 at x 0/120/240, custom spacing after the
// first child shifts the second, inserting a fourth
// child reflows to 80s, removing it restores 110s,
// hiding the middle child reflows the visible pair to
// 170,170, and flipping to a vertical 110x200 stack
// gives 60-tall rows. Guest side checks defaults,
// getters, arranged order, exact frames, and sender
// identity; the host checks the exact label plus the
// red/green/blue pixels (and the white spacing gap
// while the middle child is hidden).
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

static void checkFrame(UIView *view, double x, double y,
                       double w, double h) {
    CGRect f = [view frame];
    check(f.origin.x == x && f.origin.y == y &&
          f.size.width == w && f.size.height == h);
}

@interface GateStackViewController : UIViewController {
    UIStackView *_stack;
    UIView *_red;
    UIView *_green;
    UIView *_blue;
    UILabel *_stateLabel;
    UIButton *_hideButton;
    UIButton *_showButton;
    UIButton *_verticalButton;
    UIButton *_horizontalButton;
}
- (void)hideTapped:(UIButton *)sender;
- (void)showTapped:(UIButton *)sender;
- (void)verticalTapped:(UIButton *)sender;
- (void)horizontalTapped:(UIButton *)sender;
- (void)updateLabel;
@end

@implementation GateStackViewController
- (void)updateLabel {
    NSMutableString *sizes = [NSMutableString stringWithString:@""];
    NSArray *arranged = [_stack arrangedSubviews];
    BOOL vertical = [_stack axis] == UILayoutConstraintAxisVertical;
    for (NSUInteger i = 0; i < [arranged count]; i++) {
        UIView *child = [arranged objectAtIndex:i];
        if ([child isHidden]) {
            continue;
        }
        CGRect f = [child frame];
        [sizes appendFormat:@"%@%ld", [sizes length] ? @"," : @"",
            (long)(vertical ? f.size.height : f.size.width)];
    }
    [_stateLabel setText:[NSString stringWithFormat:
        @"Stack: %@ %@ F:%ld@%ld", vertical ? @"V" : @"H",
        sizes, (long)g_failures, (long)g_first_fail]];
}
- (UIView *)childWithColor:(UIColor *)color {
    UIView *child = [[UIView alloc]
        initWithFrame:CGRectMake(0, 0, 50, 60)];
    [child setBackgroundColor:color];
    return child;
}
- (UIButton *)buttonWithTitle:(NSString *)title x:(double)x
                       action:(SEL)action inView:(UIView *)view {
    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(x, 560, 80, 50)];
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

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Stack"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _red = [self childWithColor:[UIColor redColor]];
    _green = [self childWithColor:[UIColor greenColor]];
    _blue = [self childWithColor:[UIColor blueColor]];
    _stack = [[UIStackView alloc] initWithArrangedSubviews:
        [NSArray arrayWithObjects:_red, _green, _blue, nil]];
    check([_stack axis] == UILayoutConstraintAxisHorizontal);
    check([_stack spacing] == 0);
    check([_stack distribution] == UIStackViewDistributionFill);
    check([_stack alignment] == UIStackViewAlignmentFill);
    check(![_stack isBaselineRelativeArrangement]);
    check(![_stack isLayoutMarginsRelativeArrangement]);
    check([[_stack arrangedSubviews] count] == 3);
    check([[_stack arrangedSubviews] objectAtIndex:0] == _red);
    check([[_stack arrangedSubviews] objectAtIndex:1] == _green);
    check([[_stack arrangedSubviews] objectAtIndex:2] == _blue);
    check([_red superview] == _stack);
    [_stack setFrame:CGRectMake(20, 140, 350, 60)];
    [_stack setSpacing:10];
    check([_stack spacing] == 10);
    // Fill: the extra 180pt lands on the first child.
    checkFrame(_red, 0, 0, 230, 60);
    checkFrame(_green, 240, 0, 50, 60);
    checkFrame(_blue, 300, 0, 50, 60);
    [_stack setDistribution:UIStackViewDistributionFillEqually];
    check([_stack distribution] == UIStackViewDistributionFillEqually);
    checkFrame(_red, 0, 0, 110, 60);
    checkFrame(_green, 120, 0, 110, 60);
    checkFrame(_blue, 240, 0, 110, 60);
    CGSize intrinsic = [_stack intrinsicContentSize];
    check(intrinsic.width == 350 && intrinsic.height == 60);
    // Custom spacing overrides the uniform gap after red.
    check([_stack customSpacingAfterView:_red] == 10);
    [_stack setCustomSpacing:30 afterView:_red];
    check([_stack customSpacingAfterView:_red] == 30);
    check([_green frame].origin.x > 130 &&
          [_green frame].origin.x < 137);
    [_stack setCustomSpacing:10 afterView:_red];
    check([_stack customSpacingAfterView:_red] == 10);
    checkFrame(_green, 120, 0, 110, 60);
    // Insert a fourth child, then remove it again.
    UIView *yellow = [self childWithColor:[UIColor yellowColor]];
    [_stack insertArrangedSubview:yellow atIndex:1];
    check([[_stack arrangedSubviews] count] == 4);
    check([[_stack arrangedSubviews] objectAtIndex:1] == yellow);
    checkFrame(_red, 0, 0, 80, 60);
    checkFrame(yellow, 90, 0, 80, 60);
    checkFrame(_green, 180, 0, 80, 60);
    checkFrame(_blue, 270, 0, 80, 60);
    [_stack removeArrangedSubview:yellow];
    check([[_stack arrangedSubviews] count] == 3);
    // Removing from arranged does not remove the subview.
    check([yellow superview] == _stack);
    [yellow removeFromSuperview];
    check([yellow superview] == nil);
    checkFrame(_red, 0, 0, 110, 60);
    checkFrame(_green, 120, 0, 110, 60);
    checkFrame(_blue, 240, 0, 110, 60);
    // Alignment and arrangement flags round-trip.
    [_stack setAlignment:UIStackViewAlignmentCenter];
    check([_stack alignment] == UIStackViewAlignmentCenter);
    [_stack setAlignment:UIStackViewAlignmentFill];
    check([_stack alignment] == UIStackViewAlignmentFill);
    [_stack setBaselineRelativeArrangement:YES];
    check([_stack isBaselineRelativeArrangement]);
    [_stack setBaselineRelativeArrangement:NO];
    check(![_stack isBaselineRelativeArrangement]);
    [_stack setLayoutMarginsRelativeArrangement:YES];
    check([_stack isLayoutMarginsRelativeArrangement]);
    [_stack setLayoutMarginsRelativeArrangement:NO];
    check(![_stack isLayoutMarginsRelativeArrangement]);
    checkFrame(_red, 0, 0, 110, 60);
    checkFrame(_blue, 240, 0, 110, 60);
    [view addSubview:_stack];

    _hideButton = [self buttonWithTitle:@"Hide" x:20
        action:@selector(hideTapped:) inView:view];
    _showButton = [self buttonWithTitle:@"Show" x:110
        action:@selector(showTapped:) inView:view];
    _verticalButton = [self buttonWithTitle:@"Vertical" x:200
        action:@selector(verticalTapped:) inView:view];
    _horizontalButton = [self buttonWithTitle:@"Horizontal" x:290
        action:@selector(horizontalTapped:) inView:view];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 640, 350, 30)];
    [_stateLabel setFont:[UIFont systemFontOfSize:16]];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];
    [self updateLabel];
}
- (void)hideTapped:(UIButton *)sender {
    check(sender == _hideButton);
    [_green setHidden:YES];
    check([_green isHidden]);
    checkFrame(_red, 0, 0, 170, 60);
    checkFrame(_blue, 180, 0, 170, 60);
    [self updateLabel];
}
- (void)showTapped:(UIButton *)sender {
    check(sender == _showButton);
    [_green setHidden:NO];
    check(![_green isHidden]);
    checkFrame(_red, 0, 0, 110, 60);
    checkFrame(_green, 120, 0, 110, 60);
    checkFrame(_blue, 240, 0, 110, 60);
    [self updateLabel];
}
- (void)verticalTapped:(UIButton *)sender {
    check(sender == _verticalButton);
    [_stack setAxis:UILayoutConstraintAxisVertical];
    [_stack setFrame:CGRectMake(140, 140, 110, 200)];
    check([_stack axis] == UILayoutConstraintAxisVertical);
    checkFrame(_red, 0, 0, 110, 60);
    checkFrame(_green, 0, 70, 110, 60);
    checkFrame(_blue, 0, 140, 110, 60);
    [self updateLabel];
}
- (void)horizontalTapped:(UIButton *)sender {
    check(sender == _horizontalButton);
    [_stack setAxis:UILayoutConstraintAxisHorizontal];
    [_stack setFrame:CGRectMake(20, 140, 350, 60)];
    check([_stack axis] == UILayoutConstraintAxisHorizontal);
    checkFrame(_red, 0, 0, 110, 60);
    checkFrame(_green, 120, 0, 110, 60);
    checkFrame(_blue, 240, 0, 110, 60);
    [self updateLabel];
}
@end

@interface GateStackAppDelegate : NSObject {
    UIWindow *_window;
    GateStackViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateStackAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateStackViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateStackAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
