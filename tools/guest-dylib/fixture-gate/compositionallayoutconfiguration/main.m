// App-gate fixture:
// CompositionalConfig edges.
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



@interface GateCompositionalLayoutConfigurationViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UICollectionViewCompositionalLayoutConfiguration *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateCompositionalLayoutConfigurationViewController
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
    [title setText:@"CompositionalConfig"];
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

    // Plain init: vertical,
    // zero spacing, automatic
    // reference, no items.
    _subject =
        [[UICollectionViewCompositionalLayoutConfiguration alloc]
            init];
    check(_subject != nil);
    check([_subject scrollDirection] == 0);
    check(doubleEq([_subject interSectionSpacing], 0));
    check([_subject contentInsetsReference] == 0);
    check([[_subject boundarySupplementaryItems] count] == 0);


    [_stateLabel setText:
        gateLabel(@"CompositionalConfig Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Setters hold values and
    // item handles as given;
    // items may go empty.
    UIColor *red = [UIColor redColor];
    UIColor *blue = [UIColor blueColor];
    [_subject setScrollDirection:1];
    [_subject setInterSectionSpacing:12.5];
    [_subject setContentInsetsReference:2];
    [_subject setBoundarySupplementaryItems:
        [NSArray arrayWithObjects:red, blue, nil]];
    check([_subject scrollDirection] == 1);
    check(doubleEq([_subject interSectionSpacing], 12.5));
    check([_subject contentInsetsReference] == 2);
    check([[_subject boundarySupplementaryItems] count] == 2);
    check([[_subject boundarySupplementaryItems]
        objectAtIndex:0] == red);
    check([[_subject boundarySupplementaryItems]
        objectAtIndex:1] == blue);
    [_subject setBoundarySupplementaryItems:nil];
    check([[_subject boundarySupplementaryItems] count] == 0);
    [_subject setBoundarySupplementaryItems:
        [NSArray arrayWithObjects:red, blue, nil]];


    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Unknown direction and
    // reference and invalid
    // spacing refused; old
    // values stay; description
    // names class.
    double nanValue = 0.0 / 0.0;
    double infValue = 1.0 / 0.0;
    [_subject setScrollDirection:2];
    [_subject setScrollDirection:-1];
    [_subject setContentInsetsReference:5];
    [_subject setContentInsetsReference:-1];
    [_subject setInterSectionSpacing:-1];
    [_subject setInterSectionSpacing:nanValue];
    [_subject setInterSectionSpacing:infValue];
    check([_subject scrollDirection] == 1);
    check(doubleEq([_subject interSectionSpacing], 12.5));
    check([_subject contentInsetsReference] == 2);
    check([[_subject boundarySupplementaryItems] count] == 2);
    check([[_subject description] containsString:
        @"UICollectionViewCompositionalLayoutConfiguration"]);


    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateCompositionalLayoutConfigurationAppDelegate : NSObject {
    UIWindow *_window;
    GateCompositionalLayoutConfigurationViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCompositionalLayoutConfigurationAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCompositionalLayoutConfigurationViewController alloc] init];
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
                [GateCompositionalLayoutConfigurationAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
