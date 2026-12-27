// App-gate fixture:
// targeteddragpreview edges.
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
    UITargetedDragPreview *_subject;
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
    [title setText:@"TargetedDragPreview"];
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
    _subject = [[UITargetedDragPreview alloc] init];
    check(_subject != nil);
    check([_subject view] == nil);
    check([_subject parameters] == nil);
    check([_subject target] == nil);
    check([_subject url] == nil);
    check([_subject title] == nil);
    check([_subject description] != nil);
    [_stateLabel setText:gateLabel(@"TargetedDragPreview Ready")];
}

- (void)runTapped:(UIButton *)sender {
    id target = [NSArray arrayWithObject:@"target"];
    [_subject initWithForURL:@"https://example.com"
        title:@"Link" target:target];
    check([[_subject url] isEqual:@"https://example.com"]);
    check([[_subject title] isEqual:@"Link"]);
    check([_subject target] == target);
    id target2 = [NSArray arrayWithObject:@"target2"];
    UITargetedDragPreview *copy =
        [_subject retargetedPreviewWith:target2];
    check(copy != nil);
    check(copy != _subject);
    check([[copy url] isEqual:@"https://example.com"]);
    check([[copy title] isEqual:@"Link"]);
    check([copy target] == target2);
    check([_subject target] == target);
    UITargetedDragPreview *made = [UITargetedDragPreview
        previewForURL:@"https://example.org"
        title:@"Org" target:target];
    check(made != nil);
    check([[made title] isEqual:@"Org"]);
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    check([_subject isEqual:_subject]);
    check(![_subject isEqual:nil]);
    check(![_subject respondsToSelector:@selector(setView:)]);
    check(![_subject respondsToSelector:@selector(setTarget:)]);
    check(![_subject respondsToSelector:@selector(setUrl:)]);
    check(![_subject respondsToSelector:@selector(setTitle:)]);
    id target = [NSArray arrayWithObject:@"target"];
    check([[UITargetedDragPreview alloc]
        initWithForURL:nil target:target] == nil);
    check([[UITargetedDragPreview alloc]
        initWithFor:@"https://example.com"
        target:nil] == nil);
    check([UITargetedDragPreview previewForURL:nil
        target:target] == nil);
    check([[_subject url] isEqual:@"https://example.com"]);
    check([_subject target] != nil);
    id view = [[UIView alloc]
        initWithFrame:CGRectMake(0, 0, 60, 40)];
    id params = [NSArray arrayWithObject:@"params"];
    [_subject initWithView:view parameters:params
        target:target];
    check([_subject view] == view);
    check([_subject parameters] == params);
    check([_subject url] == nil);
    check(doubleEq([_subject size].width, 60));
    [_subject init];
    check([_subject view] == nil);
    check([_subject target] == nil);
    UITargetedDragPreview *fresh =
        [[UITargetedDragPreview alloc] initWithCoder:nil];
    check(fresh != nil);
    check([fresh url] == nil);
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
