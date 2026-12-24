// App-gate fixture: NSScriptCoercionHandler
// edges. Registered coercers held as real
// values in-process; built-in NSString,
// NSNumber, NSURL and NSArray coercions
// run for real and a registered
// host-readable coercer is dispatched its
// selector. A guest coercer is held opaque
// and the value returns unchanged. No
// Apple Event is sent. Invalid values
// raise in the foundation unit test; the
// guest reaches valid values only. Labels
// plus swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSNumberFormatter : NSObject
- (NSString *)stringFromNumber:(NSNumber *)number;
@end

@interface NSURL : NSObject
- (NSString *)absoluteString;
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

@interface GateScriptCoercionHandlerViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSScriptCoercionHandler *_handler;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateScriptCoercionHandlerViewController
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
    [title setText:@"ScriptCoercionHandler"];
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

    // Shared handler is one singleton; plain
    // init holds no coercers; built-in
    // NSString to NSNumber parses for real.
    NSScriptCoercionHandler *shared =
        [NSScriptCoercionHandler sharedCoercionHandler];
    check(shared != nil);
    check(shared ==
        [NSScriptCoercionHandler sharedCoercionHandler]);
    _handler = [[NSScriptCoercionHandler alloc] init];
    check(_handler != nil && _handler != shared);
    check([_handler isKindOfClass:
        [NSScriptCoercionHandler class]]);
    check([[_handler description] containsString:
        @"coercers: 0"]);
    id num = [_handler coerceValue:@"42"
        toClass:[NSNumber class]];
    check([num intValue] == 42);
    NSString *text = @"hello";
    check([_handler coerceValue:text
        toClass:[NSString class]] == text);
    check([_handler coerceValue:nil
        toClass:[NSString class]] == nil);

    [_stateLabel setText:
        gateLabel(@"ScriptCoercionHandler Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Registered host coercer dispatched for
    // real; built-in NSURL and NSArray
    // coercions; guest coercer opaque.
    NSNumberFormatter *formatter =
        [[NSNumberFormatter alloc] init];
    [_handler registerCoercer:formatter
        selector:@selector(stringFromNumber:)
        toConvertFromClass:[NSNumber class]
        toClass:[NSURL class]];
    NSNumber *seven = [NSNumber numberWithInt:7];
    id rendered = [_handler coerceValue:seven
        toClass:[NSURL class]];
    check([rendered isEqualToString:@"7"]);
    id url = [_handler coerceValue:
        @"https://example.com/x" toClass:[NSURL class]];
    check([url isKindOfClass:[NSURL class]]);
    id back = [_handler coerceValue:url
        toClass:[NSString class]];
    check([back isEqualToString:
        @"https://example.com/x"]);
    id wrapped = [_handler coerceValue:@"solo"
        toClass:[NSArray class]];
    check([wrapped count] == 1);
    NSObject *guestCoercer = [[NSObject alloc] init];
    [_handler registerCoercer:guestCoercer
        selector:@selector(coerceDate:)
        toConvertFromClass:[NSDate class]
        toClass:[NSString class]];
    NSDate *date = [NSDate date];
    check([_handler coerceValue:date
        toClass:[NSString class]] == date);
    check([[_handler description] containsString:
        @"coercers: 2"]);
    check([_handler isEqual:_handler]);
    check(![_handler isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Re-init clears registrations; identity
    // equality and hash.
    NSScriptCoercionHandler *other =
        [[NSScriptCoercionHandler alloc] init];
    check(other != nil && other != _handler);
    [_handler init];
    check([[_handler description] containsString:
        @"coercers: 0"]);
    NSNumber *seven = [NSNumber numberWithInt:7];
    check([_handler coerceValue:seven
        toClass:[NSURL class]] == seven);
    check(![_handler isEqual:other]);
    check([_handler hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateScriptCoercionHandlerAppDelegate : NSObject {
    UIWindow *_window;
    GateScriptCoercionHandlerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateScriptCoercionHandlerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateScriptCoercionHandlerViewController alloc] init];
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
                [GateScriptCoercionHandlerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
