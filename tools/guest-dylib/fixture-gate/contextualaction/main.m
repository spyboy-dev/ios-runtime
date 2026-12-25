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



@interface GateViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIContextualAction *_subject;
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
    [title setText:@"SwipeAction"];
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
    _subject = [[UIContextualAction alloc]
        initWithStyle:1 title:@"Delete"
        handler:^(id action, id view, id done) { }];
    check(_subject != nil);
    check([_subject style] == 1);
    check([[_subject title] isEqualToString:@"Delete"]);
    check([_subject handler] != nil);
    check([_subject image] == nil);
    check([_subject backgroundColor] == nil);
    [_stateLabel setText:gateLabel(@"SwipeAction Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setTitle:@"Remove"];
    check([[_subject title] isEqualToString:@"Remove"]);
    id image = [UIImage systemImageNamed:@"trash"];
    [_subject setImage:image];
    check([_subject image] == image);
    [_subject setBackgroundColor:[UIColor redColor]];
    check([_subject backgroundColor] != nil);
    id made = [UIContextualAction
        contextualActionWithStyle:0 title:@"Archive"
        handler:^(id action, id view, id done) { }];
    check(made != nil);
    check([made style] == 0);
    check([[made title] isEqualToString:@"Archive"]);
    check([made handler] != nil);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    id bad = [UIContextualAction
        contextualActionWithStyle:5 title:@"X"
        handler:^(id action, id view, id done) { }];
    check(bad == nil);
    [_subject initWithStyle:2 title:@"X"
        handler:^(id action, id view, id done) { }];
    check([_subject style] == 1);
    check([[_subject title] isEqualToString:@"Remove"]);
    [_subject setTitle:[NSNumber numberWithInt:3]];
    check([[_subject title] isEqualToString:@"Remove"]);
    [_subject setImage:@"trash"];
    check([_subject image] != nil);
    [_subject setBackgroundColor:@"red"];
    check([_subject backgroundColor] != nil);
    check([_subject isEqual:_subject]);
    [_subject setTitle:nil];
    check([_subject title] == nil);
    [_subject setImage:nil];
    check([_subject image] == nil);
    [_subject setBackgroundColor:nil];
    check([_subject backgroundColor] == nil);
    [_subject init];
    check([_subject style] == 0);
    check([_subject handler] == nil);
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
