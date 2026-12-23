// App-gate fixture: NSException edges. Name, reason
// and userInfo held as real values; raise is not
// called here because an uncaught raise ends the
// guest call on the host (proven in the foundation
// unit test instead). Call stacks answer empty, not
// fabricated. Labels plus swatch pixels (red ready,
// green run, blue edges). Fixed values.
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

@interface GateExceptionViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSException *_range;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateExceptionViewController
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
    [title setText:@"NSException"];
    [title setFont:[UIFont boldSystemFontOfSize:24]];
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

    NSDictionary *info = [NSDictionary
        dictionaryWithObject:[NSNumber numberWithInt:7]
        forKey:@"index"];
    _range = [NSException
        exceptionWithName:@"NSRangeException"
        reason:@"index 7 out of bounds" userInfo:info];
    check(_range != nil);
    check([_range isKindOfClass:[NSException class]]);
    check([_range isKindOfClass:[NSObject class]]);
    check([[_range name]
        isEqualToString:@"NSRangeException"]);
    check([[_range reason]
        isEqualToString:@"index 7 out of bounds"]);
    check([[[_range userInfo] objectForKey:@"index"]
        intValue] == 7);

    [_stateLabel setText:gateLabel(@"Exception Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // initWithName: holds the same real values.
    NSException *made = [[NSException alloc]
        initWithName:@"NSInvalidArgumentException"
        reason:@"bad row" userInfo:nil];
    check([[made name]
        isEqualToString:@"NSInvalidArgumentException"]);
    check([[made reason] isEqualToString:@"bad row"]);
    check([made userInfo] == nil);
    check(![made isEqual:_range]);
    // No guest stack captured: empty, not fabricated.
    check([[_range callStackReturnAddresses] count] == 0);
    check([[_range callStackSymbols] count] == 0);
    check([[_range description]
        containsString:@"NSRangeException"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Copy and equality by held values.
    NSException *copy = [_range copy];
    check([copy isEqual:_range]);
    check([copy hash] == [_range hash]);
    check([[copy name] isEqualToString:@"NSRangeException"]);
    check([[[copy userInfo] objectForKey:@"index"]
        intValue] == 7);
    // Plain init: empty name, nil reason and userInfo.
    NSException *plain = [[NSException alloc] init];
    check([[plain name] isEqualToString:@""]);
    check([plain reason] == nil);
    check([plain userInfo] == nil);
    check(![plain isEqual:_range]);
    // Nil reason and userInfo through the factory.
    NSException *bare = [NSException
        exceptionWithName:@"NSGenericException"
        reason:nil userInfo:nil];
    check([[bare name] isEqualToString:@"NSGenericException"]);
    check([bare reason] == nil);
    check([bare userInfo] == nil);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateExceptionAppDelegate : NSObject {
    UIWindow *_window;
    GateExceptionViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateExceptionAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateExceptionViewController alloc] init];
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
                [GateExceptionAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
