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



@interface GateSectionSnapshotHandlersViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UICollectionViewDiffableDataSourceSectionSnapshotHandlers *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateSectionSnapshotHandlersViewController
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
    [title setText:@"SectionSnapshotHandlers"];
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
    _subject = [[UICollectionViewDiffableDataSourceSectionSnapshotHandlers alloc] init];
    check(_subject != nil);
    check([_subject shouldExpandItemHandler] == nil);
    check([_subject shouldCollapseItemHandler] == nil);
    check([_subject snapshotForExpandingParentItemHandler] == nil);
    check([_subject willExpandItemHandler] == nil);
    check([_subject willCollapseItemHandler] == nil);
    [_stateLabel setText:gateLabel(@"SectionSnap Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setShouldExpandItemHandler:[UIColor redColor]];
    [_subject setShouldCollapseItemHandler:[UIColor blueColor]];
    [_subject setSnapshotForExpandingParentItemHandler:[UIColor greenColor]];
    [_subject setWillExpandItemHandler:[UIColor redColor]];
    [_subject setWillCollapseItemHandler:[UIColor blueColor]];
    check([_subject shouldExpandItemHandler] == [UIColor redColor]);
    check([_subject shouldCollapseItemHandler] == [UIColor blueColor]);
    check([_subject snapshotForExpandingParentItemHandler] == [UIColor greenColor]);
    check([_subject willExpandItemHandler] == [UIColor redColor]);
    check([_subject willCollapseItemHandler] == [UIColor blueColor]);
    [_subject setShouldExpandItemHandler:nil];
    check([_subject shouldExpandItemHandler] == nil);
    [_subject setShouldExpandItemHandler:[UIColor redColor]];
    check([_subject shouldExpandItemHandler] == [UIColor redColor]);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    UICollectionViewDiffableDataSourceSectionSnapshotHandlers *other = [[UICollectionViewDiffableDataSourceSectionSnapshotHandlers alloc] init];
    check(other != nil);
    check([other shouldExpandItemHandler] == nil);
    check([_subject isEqual:_subject]);
    check(![_subject isEqual:other]);
    check([[_subject description] containsString:@"UICollectionViewDiffableDataSourceSectionSnapshotHandlers"]);
    [_subject init];
    check([_subject shouldExpandItemHandler] == nil);
    check([_subject shouldCollapseItemHandler] == nil);
    check([_subject snapshotForExpandingParentItemHandler] == nil);
    check([_subject willExpandItemHandler] == nil);
    check([_subject willCollapseItemHandler] == nil);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateSectionSnapshotHandlersAppDelegate : NSObject {
    UIWindow *_window;
    GateSectionSnapshotHandlersViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateSectionSnapshotHandlersAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateSectionSnapshotHandlersViewController alloc] init];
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
                [GateSectionSnapshotHandlersAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
