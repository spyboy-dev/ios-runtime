// App-gate fixture: NSMachPort edges.
// Mach port name, validity, delegate and
// scheduled modes held as real values
// in-process; no kernel port minted and
// no transport, so send delivers nothing.
// Invalid values raise in the foundation
// unit test; the guest reaches valid
// values only. Labels plus swatch.
#import "GuestUIKit.h"

@class UIApplication;
@interface NSDate (GateMachPort)
+ (NSDate *)dateWithTimeIntervalSinceNow:(double)seconds;
@end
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

@interface GateMachPortViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSMachPort *_port;
    NSMachPort *_made;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateMachPortViewController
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
    [title setText:@"MachPort"];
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

    // Plain init: valid, no mach name held,
    // no delegate, zero reserved space.
    _port = [[NSMachPort alloc] init];
    check(_port != nil);
    check([_port isKindOfClass:[NSMachPort class]]);
    check([_port isValid]);
    check([_port machPort] == 0);
    check([_port delegate] == nil);
    check([_port reservedSpaceLength] == 0);
    check([[_port description]
        containsString:@"NSMachPort"]);
    check([[_port description]
        containsString:@"machPort: 0"]);

    [_stateLabel setText:gateLabel(@"MachPort Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // initWithMachPort holds the real name;
    // factory with options holds its name.
    [_port initWithMachPort:12345];
    check([_port machPort] == 12345);
    check([_port isValid]);
    _made = [NSMachPort portWithMachPort:777
        options:3];
    check(_made != nil);
    check(_made != _port);
    check([_made machPort] == 777);
    check([_made isValid]);
    check([[_made description]
        containsString:@"machPort: 777"]);
    check([_port isEqual:_port]);
    check(![_port isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Null name holds invalid; invalidate
    // is idempotent and keeps the name.
    NSMachPort *nullPort =
        [NSMachPort portWithMachPort:0];
    check(nullPort != nil);
    check(![nullPort isValid]);
    check([nullPort machPort] == 0);
    [_made invalidate];
    [_made invalidate];
    check(![_made isValid]);
    check([_made machPort] == 777);
    // No transport: send delivers nothing.
    check(![_port sendBeforeDate:
        [NSDate dateWithTimeIntervalSinceNow:60]
        msgid:1 components:[NSArray array]
        from:_port reserved:0]);
    // A second port is not equal and
    // hashes differently.
    check(![_port isEqual:_made]);
    check([_port hash] != [_made hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateMachPortAppDelegate : NSObject {
    UIWindow *_window;
    GateMachPortViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateMachPortAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateMachPortViewController alloc] init];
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
                [GateMachPortAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
