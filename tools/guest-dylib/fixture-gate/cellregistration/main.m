// App-gate fixture:
// CellRegistration edges.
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



@interface GateCellRegistrationViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UICollectionViewCellRegistration *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateCellRegistrationViewController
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
    [title setText:@"CellRegistration"];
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

    // Plain init: no class,
    // nib or handler.
    _subject = [[UICollectionViewCellRegistration alloc] init];
    check(_subject != nil);
    check([_subject cellClass] == nil);
    check([_subject cellNib] == nil);
    check([_subject configurationHandler] == nil);


    [_stateLabel setText:
        gateLabel(@"CellRegistration Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Class and nib factory
    // forms hold handles as
    // given, the other nil.
    UIColor *red = [UIColor redColor];
    UIColor *blue = [UIColor blueColor];
    _subject = [UICollectionViewCellRegistration
        registrationWithCellClass:[UICollectionViewCell class]
        configurationHandler:red];
    check(_subject != nil);
    check([_subject cellClass] ==
        [UICollectionViewCell class]);
    check([_subject cellNib] == nil);
    check([_subject configurationHandler] == red);
    UICollectionViewCellRegistration *byNib =
        [UICollectionViewCellRegistration
            registrationWithCellNib:blue
            configurationHandler:red];
    check(byNib != nil);
    check([byNib cellClass] == nil);
    check([byNib cellNib] == blue);
    check([byNib configurationHandler] == red);


    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil class, nib or
    // handler refused; made
    // registration stays;
    // description names class.
    UIColor *red = [UIColor redColor];
    check([UICollectionViewCellRegistration
        registrationWithCellClass:nil
        configurationHandler:red] == nil);
    check([UICollectionViewCellRegistration
        registrationWithCellClass:
            [UICollectionViewCell class]
        configurationHandler:nil] == nil);
    check([UICollectionViewCellRegistration
        registrationWithCellNib:nil
        configurationHandler:red] == nil);
    check([UICollectionViewCellRegistration
        registrationWithCellNib:red
        configurationHandler:nil] == nil);
    check([_subject cellClass] ==
        [UICollectionViewCell class]);
    check([_subject configurationHandler] == red);
    check([[_subject description]
        containsString:@"UICollectionViewCellRegistration"]);


    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateCellRegistrationAppDelegate : NSObject {
    UIWindow *_window;
    GateCellRegistrationViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCellRegistrationAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCellRegistrationViewController alloc] init];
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
                [GateCellRegistrationAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
