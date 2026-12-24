// App-gate fixture:
// NSUserUnixTask edges.
// scriptURL, standard handles
// and execute arguments held as
// real values in-process; no user
// script task service here, so
// execute records only and runs
// nothing. Invalid values raise
// in the foundation unit test;
// the guest reaches valid values
// only. Labels plus swatch
// (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)fileURLWithPath:(NSString *)path;
- (NSString *)path;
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


@interface GateUserUnixTaskViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSUserUnixTask *_task;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateUserUnixTaskViewController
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
    [title setText:@"UserUnixTask"];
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

    // Plain init: scriptURL nil.
    _task = [[NSUserUnixTask alloc] init];
    check(_task != nil);
    check([_task scriptURL] == nil);
    check([_task standardInput] == nil);
    check([_task standardOutput] == nil);
    check([_task standardError] == nil);

    [_stateLabel setText:
        gateLabel(@"UserUnixTask Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Designated init holds the
    // URL and handles; execute
    // with arguments records only.
    NSURL *url = [NSURL fileURLWithPath:
        @"/Scripts/hello.sh"];
    [_task initWithURL:url];
    check([_task scriptURL] != nil);
    check([[[_task scriptURL] path]
        containsString:@"hello.sh"]);
    [_task setStandardInput:
        [NSFileHandle fileHandleWithStandardInput]];
    [_task setStandardOutput:
        [NSFileHandle fileHandleWithStandardOutput]];
    check([_task standardInput] != nil);
    check([_task standardOutput] != nil);
    check([_task standardError] == nil);
    check([[_task description]
        containsString:@"executes: 0"]);
    [_task executeWithArguments:
        [NSArray arrayWithObject:@"--flag"]
        completionHandler:nil];
    check([[_task description]
        containsString:@"executes: 1"]);
    check([[_task description]
        containsString:@"arguments: 1"]);
    check([[_task description]
        containsString:@"standardInput: set"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil handle clears, re-init
    // clears URL and handles,
    // designated init again,
    // identity.
    [_task setStandardInput:nil];
    check([_task standardInput] == nil);
    [_task init];
    check([_task scriptURL] == nil);
    check([_task standardOutput] == nil);
    NSURL *url = [NSURL fileURLWithPath:
        @"/Scripts/again.sh"];
    [_task initWithURL:url];
    check([[[_task scriptURL] path]
        containsString:@"again.sh"]);
    [_task executeWithArguments:nil
        completionHandler:nil];
    check([[_task description]
        containsString:@"executes: 1"]);
    check([[_task description]
        containsString:@"arguments: none"]);
    check([_task isEqual:_task]);
    check([[_task description] length] > 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateUserUnixTaskAppDelegate : NSObject {
    UIWindow *_window;
    GateUserUnixTaskViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateUserUnixTaskAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateUserUnixTaskViewController alloc] init];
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
                [GateUserUnixTaskAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
