// App-gate fixture: NSInvocationOperation. The shape
// apps use: initWithTarget:selector:object: running on
// a queue with -result as the return value,
// initWithInvocation: keeping the exact invocation and
// its setArgument: value, cancelled operations never
// invoking, -main invoking once. Host checks exact
// labels plus swatch pixels (red ready, green run,
// blue edges). Every value is fixed.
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

@interface GateWorker : NSObject {
    NSInteger _calls;
    NSString *_last;
}
- (NSString *)echo:(NSString *)value;
- (void)note:(NSString *)value;
- (NSInteger)calls;
- (NSString *)last;
@end

@implementation GateWorker
- (NSString *)echo:(NSString *)value {
    _calls++;
    _last = value;
    return [@"echo:" stringByAppendingString:value];
}
- (void)note:(NSString *)value {
    _calls++;
    _last = value;
}
- (NSInteger)calls { return _calls; }
- (NSString *)last { return _last; }
@end

@interface GateInvOpViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateInvOpViewController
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
    [title setText:@"NSInvocationOperation"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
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

    // A fresh operation is ready, unfinished, and its
    // result is nil until it runs; the invocation
    // carries target, selector, and retained arguments.
    GateWorker *worker = [[GateWorker alloc] init];
    NSInvocationOperation *op = [[NSInvocationOperation alloc]
        initWithTarget:worker selector:@selector(echo:)
        object:@"ready"];
    check(op != nil);
    check([op isReady] == YES);
    check([op isFinished] == NO);
    check([op isCancelled] == NO);
    check([op result] == nil);
    NSInvocation *invocation = [op invocation];
    check(invocation != nil);
    check([invocation target] == worker);
    check([invocation selector] == @selector(echo:));
    check([invocation argumentsRetained] == YES);
    check([worker calls] == 0);

    [_stateLabel setText:gateLabel(@"InvOp Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // initWithTarget: on a queue: the worker receives
    // the object argument and -result is its return.
    GateWorker *worker = [[GateWorker alloc] init];
    NSInvocationOperation *op = [[NSInvocationOperation alloc]
        initWithTarget:worker selector:@selector(echo:)
        object:@"queued"];
    NSOperationQueue *queue = [[NSOperationQueue alloc] init];
    [queue addOperation:op];
    check([worker calls] == 1);
    check([[worker last] isEqualToString:@"queued"]);
    check([op isFinished] == YES);
    check([[op result] isEqualToString:@"echo:queued"]);
    check([queue operationCount] == 0);

    // initWithInvocation: keeps the exact invocation;
    // the setArgument: value reaches the target and
    // the return value lands in -result.
    GateWorker *worker2 = [[GateWorker alloc] init];
    NSMethodSignature *signature = [NSMethodSignature
        signatureWithObjCTypes:"@@:@"];
    check(signature != nil);
    check([signature numberOfArguments] == 3);
    NSInvocation *invocation = [NSInvocation
        invocationWithMethodSignature:signature];
    [invocation setTarget:worker2];
    [invocation setSelector:@selector(echo:)];
    id argument = @"inv-arg";
    [invocation setArgument:&argument atIndex:2];
    NSInvocationOperation *invOp = [[NSInvocationOperation alloc]
        initWithInvocation:invocation];
    check([invOp invocation] == invocation);
    check([invocation argumentsRetained] == YES);
    check([invOp result] == nil);
    [queue addOperation:invOp];
    check([worker2 calls] == 1);
    check([[worker2 last] isEqualToString:@"inv-arg"]);
    check([[invOp result] isEqualToString:@"echo:inv-arg"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // A cancelled operation finishes without invoking.
    GateWorker *worker = [[GateWorker alloc] init];
    NSInvocationOperation *cancelled =
        [[NSInvocationOperation alloc]
            initWithTarget:worker selector:@selector(note:)
            object:@"never"];
    [cancelled cancel];
    check([cancelled isCancelled] == YES);
    NSOperationQueue *queue = [[NSOperationQueue alloc] init];
    [queue addOperation:cancelled];
    check([cancelled isFinished] == YES);
    check([worker calls] == 0);

    // -main invokes once; -start after it does not
    // invoke again. Dependencies gate an invocation
    // operation like any other operation.
    NSInvocationOperation *mainOp = [[NSInvocationOperation alloc]
        initWithTarget:worker selector:@selector(echo:)
        object:@"main"];
    [mainOp main];
    check([worker calls] == 1);
    check([[mainOp result] isEqualToString:@"echo:main"]);
    [mainOp start];
    check([worker calls] == 1);
    check([mainOp isFinished] == YES);

    GateWorker *worker2 = [[GateWorker alloc] init];
    NSInvocationOperation *dependent =
        [[NSInvocationOperation alloc]
            initWithTarget:worker2 selector:@selector(echo:)
            object:@"dep"];
    NSBlockOperation *gate =
        [NSBlockOperation blockOperationWithBlock:^{}];
    [dependent addDependency:gate];
    check([dependent isReady] == NO);
    [queue setSuspended:YES];
    [queue addOperation:dependent];
    [queue addOperation:gate];
    check([worker2 calls] == 0);
    [queue setSuspended:NO];
    check([worker2 calls] == 1);
    check([[dependent result] isEqualToString:@"echo:dep"]);

    // Nil object argument is delivered as nil.
    GateWorker *worker3 = [[GateWorker alloc] init];
    NSInvocationOperation *nilOp = [[NSInvocationOperation alloc]
        initWithTarget:worker3 selector:@selector(note:)
        object:nil];
    [nilOp start];
    check([worker3 calls] == 1);
    check([worker3 last] == nil);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateInvOpAppDelegate : NSObject {
    UIWindow *_window;
    GateInvOpViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateInvOpAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateInvOpViewController alloc] init];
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
                [GateInvOpAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
