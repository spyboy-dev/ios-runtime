// App-gate fixture:
// NSMessagePort edges.
// Validity, delegate and scheduled run-loop
// modes held as real values in-process; no
// port transport, so a send delivers nothing
// and answers NO. Invalid values raise in
// the foundation unit test; the guest reaches
// valid values only.
// Labels plus swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
@interface NSRunLoop : NSObject
+ (NSRunLoop *)currentRunLoop;
@end
@interface NSDate (GateMessagePort)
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

@interface GateMessagePortViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSMessagePort *_port;
    NSMessagePort *_other;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateMessagePortViewController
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
    [title setText:@"MessagePort"];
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

    // Plain init holds a valid port with no
    // delegate and no scheduled modes.
    _port = [[NSMessagePort alloc] init];
    check(_port != nil);
    check([_port isKindOfClass:[NSMessagePort class]]);
    check([_port isValid]);
    check([_port delegate] == nil);
    check([_port reservedSpaceLength] == 0);
    check([[_port description]
        containsString:@"NSMessagePort"]);
    check([[_port description]
        containsString:@"valid: true"]);
    check([[_port description]
        containsString:@"delegate: none"]);
    check([[_port description]
        containsString:@"scheduledModes: 0"]);

    [_stateLabel setText:gateLabel(@"MessagePort Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Delegate is a real held value, nil clears.
    [_port setDelegate:self];
    check([_port delegate] == self);
    check([[_port description]
        containsString:@"delegate: set"]);
    // Scheduled modes are real and deduplicated.
    NSRunLoop *runLoop = [NSRunLoop currentRunLoop];
    check(runLoop != nil);
    [_port scheduleInRunLoop:runLoop
        forMode:@"NSDefaultRunLoopMode"];
    [_port scheduleInRunLoop:runLoop
        forMode:@"NSDefaultRunLoopMode"];
    check([[_port description]
        containsString:@"scheduledModes: 1"]);
    [_port removeFromRunLoop:runLoop
        forMode:@"NSDefaultRunLoopMode"];
    check([[_port description]
        containsString:@"scheduledModes: 0"]);
    [_port setDelegate:nil];
    check([_port delegate] == nil);
    check([_port isEqual:_port]);
    check(![_port isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Factory holds a fresh valid port.
    _other = [NSMessagePort port];
    check(_other != nil);
    check(_other != _port);
    check([_other isValid]);
    // No transport: a valid send delivers nothing.
    NSDate *date = [NSDate
        dateWithTimeIntervalSinceNow:60];
    NSArray *components = [NSArray array];
    check(![_port sendBeforeDate:date msgid:7
        components:components from:_other reserved:0]);
    // Invalidate is real and idempotent.
    [_port invalidate];
    [_port invalidate];
    check(![_port isValid]);
    check([[_port description]
        containsString:@"valid: false"]);
    // A second port is not equal and
    // hashes differently.
    check(![_port isEqual:_other]);
    check([_port hash] != [_other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateMessagePortAppDelegate : NSObject {
    UIWindow *_window;
    GateMessagePortViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateMessagePortAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateMessagePortViewController alloc] init];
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
                [GateMessagePortAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
