// App-gate fixture:
// UIAccessibilityLocationDescriptor edges.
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



@interface GateLocationDescriptorViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIAccessibilityLocationDescriptor *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateLocationDescriptorViewController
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
    [title setText:@"LocationDescriptor"];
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

    // Plain init: no name, no
    // attributed name, zero
    // point, no view.
    _subject = [[UIAccessibilityLocationDescriptor alloc] init];
    check(_subject != nil);
    check([_subject name] == nil);
    check([_subject attributedName] == nil);
    check(doubleEq([_subject point].x, 0));
    check(doubleEq([_subject point].y, 0));
    check([_subject view] == nil);


    [_stateLabel setText:
        gateLabel(@"LocationDescriptor Ready")];
}

- (void)runTapped:(UIButton *)sender {

    // Name, point and view held
    // exactly; attributed name
    // and name-plus-view too.
    UIView *host = [[UIView alloc]
        initWithFrame:CGRectMake(0, 0, 10, 10)];
    UIAccessibilityLocationDescriptor *descriptor =
        [[UIAccessibilityLocationDescriptor alloc]
            initWithName:@"Checkout"
                   point:CGPointMake(12.5, 40)
                  inView:host];
    check(descriptor != nil);
    check([[descriptor name]
        isEqualToString:@"Checkout"]);
    check(doubleEq([descriptor point].x, 12.5));
    check(doubleEq([descriptor point].y, 40));
    check([descriptor view] == host);
    check([descriptor attributedName] == nil);
    id attributed = [[NSObject alloc] init];
    UIAccessibilityLocationDescriptor *attr =
        [[UIAccessibilityLocationDescriptor alloc]
            initWithAttributedName:attributed
                             point:CGPointMake(1, 2)
                            inView:nil];
    check(attr != nil);
    check([attr attributedName] == attributed);
    check([attr view] == nil);
    UIAccessibilityLocationDescriptor *named =
        [[UIAccessibilityLocationDescriptor alloc]
            initWithName:@"Header" view:host];
    check(named != nil);
    check([[named name]
        isEqualToString:@"Header"]);
    check([named view] == host);
    check(doubleEq([named point].x, 0));
    check([_subject name] == nil);


    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {

    // Nil name refused, old
    // values stay; description
    // names the class.
    UIAccessibilityLocationDescriptor *bad =
        [[UIAccessibilityLocationDescriptor alloc]
            initWithName:nil
                   point:CGPointMake(9, 9)
                  inView:nil];
    check(bad == nil);
    UIAccessibilityLocationDescriptor *badAttr =
        [[UIAccessibilityLocationDescriptor alloc]
            initWithAttributedName:nil
                             point:CGPointMake(9, 9)
                            inView:nil];
    check(badAttr == nil);
    check([_subject name] == nil);
    check([[_subject description]
        containsString:@"UIAccessibilityLocationDescriptor"]);


    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateLocationDescriptorAppDelegate : NSObject {
    UIWindow *_window;
    GateLocationDescriptorViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateLocationDescriptorAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateLocationDescriptorViewController alloc] init];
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
                [GateLocationDescriptorAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
