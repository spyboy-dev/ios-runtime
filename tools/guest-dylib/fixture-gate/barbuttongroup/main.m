// App-gate fixture:
// UIBarButtonItemGroup edges.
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



@interface GateBarButtonGroupViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIBarButtonItemGroup *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateBarButtonGroupViewController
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
    [title setText:@"BarButtonGroup"];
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

    // Plain init: no items, no
    // representative, not hidden,
    // not always available.
    _subject = [[UIBarButtonItemGroup alloc] init];
    check(_subject != nil);
    check([[_subject barButtonItems] count] == 0);
    check([_subject representativeItem] == nil);
    check(![_subject isHidden]);
    check(![_subject alwaysAvailable]);
    check([_subject menuRepresentation] == nil);
    check(![_subject isDisplayingRepresentativeItem]);


    [_stateLabel setText:
        gateLabel(@"BarButtonGroup Ready")];
}

- (void)runTapped:(UIButton *)sender {

    // Items, representative, flags
    // and menu held exactly;
    // setters move them.
    UIBarButtonItem *a = [[UIBarButtonItem alloc]
        initWithTitle:@"A" style:0 target:nil action:(SEL)0];
    UIBarButtonItem *b = [[UIBarButtonItem alloc]
        initWithTitle:@"B" style:0 target:nil action:(SEL)0];
    NSArray *items = [NSArray arrayWithObjects:a, b, nil];
    UIBarButtonItemGroup *grp =
        [[UIBarButtonItemGroup alloc]
            initWithBarButtonItems:items
                representativeItem:a];
    check(grp != nil);
    check([[grp barButtonItems] count] == 2);
    check([[grp barButtonItems] objectAtIndex:1] == b);
    check([grp representativeItem] == a);
    [grp setHidden:YES];
    [grp setAlwaysAvailable:YES];
    check([grp isHidden]);
    check([grp alwaysAvailable]);
    id menu = [[NSObject alloc] init];
    [grp setMenuRepresentation:menu];
    check([grp menuRepresentation] == menu);
    [grp setBarButtonItems:[NSArray arrayWithObject:b]];
    check([[grp barButtonItems] count] == 1);
    check([[_subject barButtonItems] count] == 0);


    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {

    // Nil items refused, old values
    // stay; description names class.
    UIBarButtonItemGroup *bad =
        [[UIBarButtonItemGroup alloc]
            initWithBarButtonItems:nil
                representativeItem:nil];
    check(bad == nil);
    [_subject setBarButtonItems:nil];
    check([[_subject barButtonItems] count] == 0);
    check(![_subject isDisplayingRepresentativeItem]);
    check([[_subject description]
        containsString:@"UIBarButtonItemGroup"]);


    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateBarButtonGroupAppDelegate : NSObject {
    UIWindow *_window;
    GateBarButtonGroupViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateBarButtonGroupAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateBarButtonGroupViewController alloc] init];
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
                [GateBarButtonGroupAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
