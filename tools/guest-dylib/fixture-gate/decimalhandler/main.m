// App-gate fixture: NSDecimalNumberHandler edges.
// Rounding mode, scale and raise flags held as real
// values; NSDecimalNumber rounds through them.
// Default is plain with NSDecimalNoScale. Labels
// plus swatch pixels (red ready, green run, blue
// edges). Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSDecimalNumber : NSNumber
+ (NSDecimalNumber *)decimalNumberWithString:(NSString *)string;
- (NSDecimalNumber *)decimalNumberByRoundingAccordingToBehavior:(id)behavior;
- (NSString *)stringValue;
@end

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

@interface GateDecimalHandlerViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSDecimalNumberHandler *_bankers;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateDecimalHandlerViewController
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
    [title setText:@"DecimalNumberHandler"];
    [title setFont:[UIFont boldSystemFontOfSize:24]];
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

    NSDecimalNumberHandler *stock =
        [NSDecimalNumberHandler defaultDecimalNumberHandler];
    check(stock != nil);
    check([stock isKindOfClass:
        [NSDecimalNumberHandler class]]);
    check([stock isKindOfClass:[NSObject class]]);
    check([stock roundingMode] == NSRoundPlain);
    check([stock scale] == NSDecimalNoScale);
    _bankers = [[NSDecimalNumberHandler alloc]
        initWithRoundingMode:NSRoundBankers scale:0
        raiseOnExactness:NO raiseOnOverflow:YES
        raiseOnUnderflow:YES raiseOnDivideByZero:YES];
    check([_bankers roundingMode] == NSRoundBankers);
    check([_bankers scale] == 0);
    check(![_bankers isEqual:stock]);

    [_stateLabel setText:gateLabel(@"Handler Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Bankers scale 0: 2.5 rounds to 2, 3.5 to 4.
    NSDecimalNumber *twoHalf =
        [NSDecimalNumber decimalNumberWithString:@"2.5"];
    NSDecimalNumber *rounded =
        [twoHalf decimalNumberByRoundingAccordingToBehavior:_bankers];
    check([[rounded stringValue] isEqualToString:@"2"]);
    NSDecimalNumber *threeHalf =
        [NSDecimalNumber decimalNumberWithString:@"3.5"];
    NSDecimalNumber *roundedUp =
        [threeHalf decimalNumberByRoundingAccordingToBehavior:_bankers];
    check([[roundedUp stringValue] isEqualToString:@"4"]);
    // Factory form with negative scale: 12350 to 12400.
    NSDecimalNumberHandler *hundreds =
        [NSDecimalNumberHandler
            decimalNumberHandlerWithRoundingMode:NSRoundPlain
            scale:-2 raiseOnExactness:NO raiseOnOverflow:YES
            raiseOnUnderflow:YES raiseOnDivideByZero:YES];
    check([hundreds scale] == -2);
    NSDecimalNumber *big =
        [NSDecimalNumber decimalNumberWithString:@"12350"];
    NSDecimalNumber *toHundreds =
        [big decimalNumberByRoundingAccordingToBehavior:hundreds];
    check([[toHundreds stringValue] isEqualToString:@"12400"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Copy and equality by held values.
    NSDecimalNumberHandler *copy = [_bankers copy];
    check([copy isEqual:_bankers]);
    check([copy hash] == [_bankers hash]);
    check([copy roundingMode] == NSRoundBankers);
    // Plain init equals the default handler.
    NSDecimalNumberHandler *plain =
        [[NSDecimalNumberHandler alloc] init];
    check([plain isEqual:
        [NSDecimalNumberHandler defaultDecimalNumberHandler]]);
    check([plain scale] == NSDecimalNoScale);
    // Raise flag off answers the left operand.
    NSDecimalNumberHandler *lax = [[NSDecimalNumberHandler alloc]
        initWithRoundingMode:NSRoundPlain scale:2
        raiseOnExactness:NO raiseOnOverflow:NO
        raiseOnUnderflow:NO raiseOnDivideByZero:NO];
    NSDecimalNumber *num =
        [NSDecimalNumber decimalNumberWithString:@"1.5"];
    NSDecimalNumber *answered = [lax
        exceptionDuringOperation:@selector(decimalNumberByDividingBy:)
        error:NSCalculationDivideByZero
        leftOperand:num rightOperand:num];
    check(answered == num);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateDecimalHandlerAppDelegate : NSObject {
    UIWindow *_window;
    GateDecimalHandlerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDecimalHandlerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDecimalHandlerViewController alloc] init];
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
                [GateDecimalHandlerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
