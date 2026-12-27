// App-gate fixture:
// textdragpreviewrenderer edges.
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
    UITextDragPreviewRenderer *_subject;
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
    [title setText:@"DragRenderer"];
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
    _subject = [[UITextDragPreviewRenderer alloc] init];
    check(_subject != nil);
    check([_subject layoutManager] == nil);
    check([_subject image] == nil);
    check(doubleEq([_subject firstLineRect].size.width, 0));
    check([_subject description] != nil);
    [_stateLabel setText:gateLabel(@"DragRenderer Ready")];
}

- (void)runTapped:(UIButton *)sender {
    id manager = [NSArray arrayWithObject:@"manager"];
    [_subject initWithLayoutManager:manager
        range:NSMakeRange(2, 5) unifyRects:YES];
    check([_subject layoutManager] == manager);
    CGRect first = CGRectMake(1, 2, 30, 10);
    CGRect body = CGRectMake(1, 2, 30, 40);
    CGRect last = CGRectMake(1, 32, 20, 10);
    CGPoint origin = CGPointMake(4, 6);
    [_subject adjustFirstLineRect:&first bodyRect:&body
        lastLineRect:&last textOrigin:&origin];
    check(doubleEq([_subject firstLineRect].size.width, 30));
    check(doubleEq([_subject bodyRect].size.height, 40));
    check(doubleEq([_subject lastLineRect].origin.y, 32));
    check([_subject image] == nil);
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    check([_subject isEqual:_subject]);
    check(![_subject isEqual:nil]);
    check(![_subject respondsToSelector:
        @selector(setLayoutManager:)]);
    check(![_subject respondsToSelector:
        @selector(setImage:)]);
    check(![_subject respondsToSelector:
        @selector(isBlinking)]);
    check([[UITextDragPreviewRenderer alloc]
        initWithLayoutManager:nil
        range:NSMakeRange(0, 1)] == nil);
    check([_subject layoutManager] != nil);
    CGRect bad = CGRectMake(0, 0, -1, 10);
    CGRect ok = CGRectMake(0, 0, 1, 1);
    CGPoint origin = CGPointMake(0, 0);
    [_subject adjustFirstLineRect:&bad bodyRect:&ok
        lastLineRect:&ok textOrigin:&origin];
    check(doubleEq([_subject firstLineRect].size.width, 30));
    [_subject init];
    check([_subject layoutManager] == nil);
    UITextDragPreviewRenderer *fresh =
        [[UITextDragPreviewRenderer alloc]
            initWithCoder:nil];
    check(fresh != nil);
    check([fresh layoutManager] == nil);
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
