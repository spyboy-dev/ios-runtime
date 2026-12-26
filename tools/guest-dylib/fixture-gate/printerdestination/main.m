// App-gate fixture:
// handlers edges.
// Values held real; nothing
// shown, run or faked.
// Labels plus swatch
// (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);
@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
@end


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
    UIPrinterDestination *_subject;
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
    [title setText:@"PrinterDestination"];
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
    _subject = [[UIPrinterDestination alloc] init];
    check(_subject != nil);
    check([_subject url] == nil);
    check([[_subject displayName] length] == 0);
    check([_subject txtRecord] == nil);
    NSURL *url = [NSURL URLWithString:
        @"ipp://dest-printer.local:631/ipp/print"];
    check(url != nil);
    _subject = [[UIPrinterDestination alloc] initWithURL:url];
    check(_subject != nil);
    check([_subject url] == url);
    check([_subject URL] == url);
    check([[_subject displayName]
        isEqualToString:@"dest-printer.local"]);
    check([[UIPrinterDestination alloc] initWithURL:nil] == nil);
    [_stateLabel setText:gateLabel(@"PrinterDestination Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setDisplayName:@"Office Printer"];
    check([[_subject displayName]
        isEqualToString:@"Office Printer"]);
    [_subject setDisplayName:nil];
    check([[_subject displayName]
        isEqualToString:@"dest-printer.local"]);
    [_subject setTxtRecord:@"txt-data"];
    check([[_subject txtRecord] isEqual:@"txt-data"]);
    [_subject setTxtRecord:nil];
    check([_subject txtRecord] == nil);
    NSURL *other = [NSURL URLWithString:
        @"ipp://other.local/ipp"];
    [_subject setURL:other];
    check([_subject url] == other);
    check([[_subject displayName]
        isEqualToString:@"other.local"]);
    [_subject setURL:nil];
    check([_subject url] == other);
    UIPrinterDestination *copy = [_subject copy];
    check(copy != nil && copy != _subject);
    check([copy url] == [_subject url]);
    check([[copy displayName]
        isEqualToString:@"other.local"]);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    check([_subject isEqual:_subject]);
    check(![_subject isEqual:nil]);
    [_subject init];
    check([_subject url] == nil);
    check([[_subject displayName] length] == 0);
    UIPrinterDestination *fresh =
        [[UIPrinterDestination alloc] initWithCoder:nil];
    check(fresh != nil);
    check([fresh url] == nil);
    check([fresh txtRecord] == nil);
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
