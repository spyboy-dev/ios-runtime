// App-gate fixture:
// handlers edges.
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



@interface GateSupplementaryRegistrationViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UICollectionViewSupplementaryRegistration *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateSupplementaryRegistrationViewController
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
    [title setText:@"SupplementaryReg"];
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
    _subject = [[UICollectionViewSupplementaryRegistration alloc] init];
    check(_subject != nil);
    check([_subject supplementaryClass] == nil);
    check([_subject supplementaryNib] == nil);
    check([_subject elementKind] == nil);
    check([_subject configurationHandler] == nil);
    [_stateLabel setText:gateLabel(@"Supplementary Ready")];
}

- (void)runTapped:(UIButton *)sender {
    UIColor *red = [UIColor redColor];
    UIColor *blue = [UIColor blueColor];
    _subject = [UICollectionViewSupplementaryRegistration
        registrationWithSupplementaryClass:
            [UICollectionReusableView class]
        elementKind:@"header"
        configurationHandler:red];
    check(_subject != nil);
    check([_subject supplementaryClass] ==
        [UICollectionReusableView class]);
    check([_subject supplementaryNib] == nil);
    check([[_subject elementKind] isEqualToString:@"header"]);
    check([_subject configurationHandler] == red);
    UICollectionViewSupplementaryRegistration *byNib =
        [UICollectionViewSupplementaryRegistration
            registrationWithSupplementaryNib:blue
            elementKind:@"footer"
            configurationHandler:red];
    check(byNib != nil);
    check([byNib supplementaryClass] == nil);
    check([byNib supplementaryNib] == blue);
    check([[byNib elementKind] isEqualToString:@"footer"]);
    check([byNib configurationHandler] == red);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    UIColor *red = [UIColor redColor];
    check([UICollectionViewSupplementaryRegistration
        registrationWithSupplementaryClass:nil
        elementKind:@"header"
        configurationHandler:red] == nil);
    check([UICollectionViewSupplementaryRegistration
        registrationWithSupplementaryClass:
            [UICollectionReusableView class]
        elementKind:nil
        configurationHandler:red] == nil);
    check([UICollectionViewSupplementaryRegistration
        registrationWithSupplementaryClass:
            [UICollectionReusableView class]
        elementKind:@""
        configurationHandler:red] == nil);
    check([UICollectionViewSupplementaryRegistration
        registrationWithSupplementaryNib:nil
        elementKind:@"footer"
        configurationHandler:red] == nil);
    check([UICollectionViewSupplementaryRegistration
        registrationWithSupplementaryNib:red
        elementKind:@"footer"
        configurationHandler:nil] == nil);
    check([_subject supplementaryClass] ==
        [UICollectionReusableView class]);
    check([[_subject elementKind] isEqualToString:@"header"]);
    check([[_subject description]
        containsString:@"UICollectionViewSupplementaryRegistration"]);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateSupplementaryRegistrationAppDelegate : NSObject {
    UIWindow *_window;
    GateSupplementaryRegistrationViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateSupplementaryRegistrationAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateSupplementaryRegistrationViewController alloc] init];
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
                [GateSupplementaryRegistrationAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
