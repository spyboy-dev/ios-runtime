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
    UISceneOpenURLOptions *_subject;
    id _note;
    id _attr;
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
    [title setText:@"OpenURLOptions"];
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
    _note = @"annotation";
    _attr = @"attribution";
    _subject = [[UISceneOpenURLOptions alloc] init];
    check(_subject != nil);
    check([_subject sourceApplication] == nil);
    check([_subject annotation] == nil);
    check([_subject openInPlace] == NO);
    check([_subject eventAttribution] == nil);
    [_subject setSourceApplication:@"com.example.sender"];
    check([[_subject sourceApplication]
        isEqualToString:@"com.example.sender"]);
    [_subject setSourceApplication:@""];
    check([[_subject sourceApplication]
        isEqualToString:@"com.example.sender"]);
    [_subject setAnnotation:_note];
    check([_subject annotation] == _note);
    [_subject setOpenInPlace:YES];
    check([_subject openInPlace] == YES);
    [_subject setEventAttribution:_attr];
    check([_subject eventAttribution] == _attr);
    check([_subject description] != nil);
    [_stateLabel setText:gateLabel(@"OpenURLOptions Ready")];
}

- (void)runTapped:(UIButton *)sender {
    UISceneOpenURLOptions *copy = [_subject copy];
    check(copy != nil && copy != _subject);
    check([[copy sourceApplication]
        isEqualToString:@"com.example.sender"]);
    check([copy annotation] == _note);
    check([copy openInPlace] == YES);
    check([copy eventAttribution] == _attr);
    [_subject setSourceApplication:@"com.example.other"];
    check([[_subject sourceApplication]
        isEqualToString:@"com.example.other"]);
    check([[copy sourceApplication]
        isEqualToString:@"com.example.sender"]);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    check([_subject isEqual:_subject]);
    check(![_subject isEqual:nil]);
    [_subject init];
    check([_subject sourceApplication] == nil);
    check([_subject annotation] == nil);
    check([_subject openInPlace] == NO);
    check([_subject eventAttribution] == nil);
    UISceneOpenURLOptions *fresh =
        [[UISceneOpenURLOptions alloc]
            initWithCoder:nil];
    check(fresh != nil);
    check([fresh sourceApplication] == nil);
    check([fresh openInPlace] == NO);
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
