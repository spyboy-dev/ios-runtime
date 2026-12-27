// App-gate fixture:
// tableviewrowaction edges.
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



@interface GateViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UITableViewRowAction *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateViewController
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
    [title setText:@"TableViewRowAction"];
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
    _subject = [[UITableViewRowAction alloc] init];
    check(_subject != nil);
    check([_subject style] == 0);
    check([_subject title] == nil);
    check([_subject backgroundColor] == nil);
    check([_subject backgroundEffect] == nil);
    check([_subject description] != nil);
    [_stateLabel setText:gateLabel(@"TableViewRowAction Ready")];
}

- (void)runTapped:(UIButton *)sender {
    id handler = [NSArray arrayWithObject:@"handler"];
    id color = [NSArray arrayWithObject:@"color"];
    id effect = [NSArray arrayWithObject:@"effect"];
    [_subject initWithStyle:1 title:@"Delete" handler:handler];
    check([_subject style] == 1);
    check([[_subject title] isEqual:@"Delete"]);
    [_subject setTitle:@"Remove"];
    check([[_subject title] isEqual:@"Remove"]);
    [_subject setBackgroundColor:color];
    check([_subject backgroundColor] == color);
    [_subject setBackgroundEffect:effect];
    check([_subject backgroundEffect] == effect);
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    check([_subject isEqual:_subject]);
    check(![_subject isEqual:nil]);
    check(![_subject respondsToSelector:@selector(setStyle:)]);
    id handler = [NSArray arrayWithObject:@"handler"];
    check([[UITableViewRowAction alloc]
        initWithStyle:3 title:@"X" handler:handler] == nil);
    check([[UITableViewRowAction alloc]
        initWithStyle:-1 title:@"X" handler:handler] == nil);
    check([[UITableViewRowAction alloc]
        initWithStyle:2 title:@"X" handler:nil] == nil);
    check([UITableViewRowAction
        rowActionWithStyle:3 title:@"X" handler:handler] == nil);
    UITableViewRowAction *made = [UITableViewRowAction
        rowActionWithStyle:2 title:@"More" handler:handler];
    check(made != nil);
    check([made style] == 2);
    check([[made title] isEqual:@"More"]);
    check([_subject style] == 1);
    [_subject setBackgroundColor:nil];
    check([_subject backgroundColor] == nil);
    [_subject setBackgroundEffect:nil];
    check([_subject backgroundEffect] == nil);
    [_subject init];
    check([_subject style] == 0);
    check([_subject title] == nil);
    UITableViewRowAction *fresh =
        [[UITableViewRowAction alloc] initWithCoder:nil];
    check(fresh != nil);
    check([fresh backgroundColor] == nil);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}

@end

@interface GateAppDelegate : NSObject {
    UIWindow *_window;
    GateViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateViewController alloc] init];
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
                [GateAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
