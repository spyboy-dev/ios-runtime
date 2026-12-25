// App-gate fixture:
// DiffableDataSource edges.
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



@interface GateDiffableDataSourceViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UICollectionViewDiffableDataSource *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateDiffableDataSourceViewController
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
    [title setText:@"DiffableDataSource"];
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

    _subject = [[UICollectionViewDiffableDataSource alloc] init];
    check(_subject != nil);
    check([_subject collectionView] == nil);
    check([_subject cellProvider] == nil);
    check([_subject supplementaryViewProvider] == nil);
    check([_subject reorderingHandlers] == nil);
    check([_subject sectionSnapshotHandlers] == nil);
    check([_subject snapshot] == nil);
    [_stateLabel setText:
        gateLabel(@"DiffableDS Ready")];
}

- (void)runTapped:(UIButton *)sender {
    UIColor *red = [UIColor redColor];
    UIColor *blue = [UIColor blueColor];
    UIColor *green = [UIColor greenColor];
    _subject = [[UICollectionViewDiffableDataSource alloc]
        initWithCollectionView:red cellProvider:blue];
    check(_subject != nil);
    check([_subject collectionView] == red);
    check([_subject cellProvider] == blue);
    [_subject setSupplementaryViewProvider:green];
    [_subject setReorderingHandlers:red];
    [_subject setSectionSnapshotHandlers:blue];
    check([_subject supplementaryViewProvider] == green);
    check([_subject reorderingHandlers] == red);
    check([_subject sectionSnapshotHandlers] == blue);
    [_subject applySnapshot:green animatingDifferences:YES];
    check([_subject snapshot] == green);
    [_subject applySnapshot:red toSection:blue
        animatingDifferences:NO completion:nil];
    check([_subject snapshotForSection:blue] == red);
    check([_subject snapshotForSection:green] == nil);
    check([_subject indexForSectionIdentifier:blue] ==
        9223372036854775807LL);
    check([_subject indexPathForItemIdentifier:blue] == nil);
    check([_subject itemIdentifierForIndexPath:blue] == nil);
    check([_subject sectionIdentifierForIndex:0] == nil);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    UIColor *red = [UIColor redColor];
    UIColor *blue = [UIColor blueColor];
    UIColor *green = [UIColor greenColor];
    check([[UICollectionViewDiffableDataSource alloc]
        initWithCollectionView:nil cellProvider:blue] == nil);
    check([[UICollectionViewDiffableDataSource alloc]
        initWithCollectionView:red cellProvider:nil] == nil);
    [_subject applySnapshot:nil animatingDifferences:YES];
    [_subject applySnapshot:red toSection:nil
        animatingDifferences:NO];
    [_subject applySnapshotUsingReloadData:nil];
    check([_subject snapshot] == green);
    check([_subject snapshotForSection:blue] == red);
    check([_subject snapshotForSection:nil] == nil);
    check([[_subject description]
        containsString:@"UICollectionViewDiffableDataSource"]);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateDiffableDataSourceAppDelegate : NSObject {
    UIWindow *_window;
    GateDiffableDataSourceViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateDiffableDataSourceAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateDiffableDataSourceViewController alloc] init];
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
                [GateDiffableDataSourceAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
