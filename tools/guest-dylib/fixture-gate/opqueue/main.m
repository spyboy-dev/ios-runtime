// App-gate fixture: NSOperationQueue. The shape apps
// use: suspended queues holding work, queuePriority
// ordering, barriers, dependencies, cancellation
// finishing without blocks while completion runs,
// currentQueue inside operation blocks, mainQueue
// serial, progress counting added/finished. Host
// checks exact labels plus swatch pixels (red ready,
// green queue, blue edges). Every value is fixed.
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

static NSMutableArray *g_order = nil;
static NSOperationQueue *g_saw_queue = nil;

@interface GateOpQueueViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)queueTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateOpQueueViewController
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
    [title setText:@"NSOperationQueue"];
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

    [self buttonWithTitle:@"Queue" x:60
        action:@selector(queueTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    g_order = [[NSMutableArray alloc] init];

    // Defaults: unlimited concurrency, not suspended,
    // no current queue outside an operation.
    NSOperationQueue *queue = [[NSOperationQueue alloc] init];
    check([queue maxConcurrentOperationCount] == -1);
    check([queue isSuspended] == NO);
    check([queue suspended] == NO);
    check([queue operationCount] == 0);
    check([[queue operations] count] == 0);
    check([NSOperationQueue currentQueue] == nil);
    NSOperationQueue *main = [NSOperationQueue mainQueue];
    check(main != nil);
    check(main == [NSOperationQueue mainQueue]);
    check([main maxConcurrentOperationCount] == 1);
    check([[main name] isEqualToString:
        @"NSOperationQueue Main Queue"]);

    // Operation defaults and property round-trips.
    NSBlockOperation *op =
        [NSBlockOperation blockOperationWithBlock:^{}];
    check([op isReady] == YES);
    check([op ready] == YES);
    check([op isCancelled] == NO);
    check([op isExecuting] == NO);
    check([op isFinished] == NO);
    check([op isConcurrent] == NO);
    check([op isAsynchronous] == NO);
    check([op queuePriority] == 0);
    check([[op dependencies] count] == 0);
    check([[op executionBlocks] count] == 1);
    [op setName:@"gate-op"];
    check([[op name] isEqualToString:@"gate-op"]);
    [op setQueuePriority:4];
    check([op queuePriority] == 4);
    [queue setName:@"gate-queue"];
    check([[queue name] isEqualToString:@"gate-queue"]);
    [queue setName:nil];
    check([queue name] == nil);

    [_stateLabel setText:gateLabel(@"OpQueue Ready")];
}

- (void)queueTapped:(UIButton *)sender {
    // Suspended queue holds; priority orders the drain;
    // the barrier runs after every earlier operation and
    // the operation after it waits for the barrier.
    NSOperationQueue *queue = [[NSOperationQueue alloc] init];
    [queue setSuspended:YES];
    check([queue isSuspended] == YES);
    NSBlockOperation *low =
        [NSBlockOperation blockOperationWithBlock:^{
            [g_order addObject:@"low"];
        }];
    [low setQueuePriority:-8];
    NSBlockOperation *high =
        [NSBlockOperation blockOperationWithBlock:^{
            [g_order addObject:@"high"];
            g_saw_queue = [NSOperationQueue currentQueue];
        }];
    [high setQueuePriority:8];
    NSBlockOperation *normal =
        [NSBlockOperation blockOperationWithBlock:^{
            [g_order addObject:@"normal"];
        }];
    [queue addOperation:low];
    [queue addOperation:high];
    [queue addOperation:normal];
    [queue addOperation:low];
    [queue addBarrierBlock:^{
        [g_order addObject:@"barrier"];
    }];
    NSBlockOperation *after =
        [NSBlockOperation blockOperationWithBlock:^{
            [g_order addObject:@"after"];
        }];
    [after setQueuePriority:8];
    [queue addOperation:after];
    check([queue operationCount] == 5);
    check([[queue operations] count] == 5);
    check([g_order count] == 0);
    [queue setSuspended:NO];
    check([g_order count] == 5);
    check([[g_order objectAtIndex:0] isEqualToString:@"high"]);
    check([[g_order objectAtIndex:1] isEqualToString:@"normal"]);
    check([[g_order objectAtIndex:2] isEqualToString:@"low"]);
    check([[g_order objectAtIndex:3] isEqualToString:@"barrier"]);
    check([[g_order objectAtIndex:4] isEqualToString:@"after"]);
    check(g_saw_queue == queue);
    check([NSOperationQueue currentQueue] == nil);
    check([queue operationCount] == 0);
    check([[queue operations] count] == 0);
    check([high isFinished] == YES);
    check([high finished] == YES);
    check([high isReady] == NO);
    // Cancelling a finished operation does nothing.
    [high cancel];
    check([high isCancelled] == NO);
    // Progress counted lifetime added and finished.
    NSProgress *progress = [queue progress];
    check([progress totalUnitCount] == 5);
    check([progress completedUnitCount] == 5);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Queue Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    [g_order removeAllObjects];

    // Dependencies gate readiness and run first even at
    // lower priority; self-dependency is ignored.
    NSOperationQueue *queue = [[NSOperationQueue alloc] init];
    [queue setQualityOfService:25];
    [queue setSuspended:YES];
    NSBlockOperation *dep =
        [NSBlockOperation blockOperationWithBlock:^{
            [g_order addObject:@"dep"];
        }];
    NSBlockOperation *dependent =
        [NSBlockOperation blockOperationWithBlock:^{
            [g_order addObject:@"dependent"];
        }];
    [dependent setQueuePriority:8];
    [dependent addDependency:dep];
    [dependent addDependency:dependent];
    check([[dependent dependencies] count] == 1);
    check([dependent isReady] == NO);
    // Cancelled operation finishes without its blocks;
    // its completion block still runs.
    NSBlockOperation *cancelled =
        [NSBlockOperation blockOperationWithBlock:^{
            [g_order addObject:@"never"];
        }];
    [cancelled setCompletionBlock:^{
        [g_order addObject:@"completion"];
    }];
    [cancelled cancel];
    check([cancelled isCancelled] == YES);
    check([cancelled cancelled] == YES);
    [queue addOperations:[NSArray arrayWithObjects:
        dependent, dep, cancelled, nil]
        waitUntilFinished:NO];
    check([dep qualityOfService] == 25);
    [queue setSuspended:NO];
    [queue waitUntilAllOperationsAreFinished];
    check([g_order count] == 3);
    check([[g_order objectAtIndex:0] isEqualToString:@"dep"]);
    check([[g_order objectAtIndex:1] isEqualToString:@"dependent"]);
    check([[g_order objectAtIndex:2] isEqualToString:@"completion"]);
    check([cancelled isFinished] == YES);

    // Zero concurrency holds operations until raised.
    NSOperationQueue *held = [[NSOperationQueue alloc] init];
    [held setMaxConcurrentOperationCount:0];
    NSBlockOperation *heldOp =
        [NSBlockOperation blockOperationWithBlock:^{
            [g_order addObject:@"held"];
        }];
    [held addOperation:heldOp];
    check([heldOp isFinished] == NO);
    check([held operationCount] == 1);
    [held setMaxConcurrentOperationCount:-1];
    check([heldOp isFinished] == YES);
    check([[g_order lastObject] isEqualToString:@"held"]);

    // cancelAll on a suspended queue leaves operations
    // unfinished until unsuspended, then they finish
    // without running blocks.
    NSOperationQueue *frozen = [[NSOperationQueue alloc] init];
    [frozen setSuspended:YES];
    NSBlockOperation *frozenOp =
        [NSBlockOperation blockOperationWithBlock:^{
            [g_order addObject:@"frozen-never"];
        }];
    [frozen addOperation:frozenOp];
    [frozen cancelAllOperations];
    check([frozenOp isCancelled] == YES);
    check([frozenOp isFinished] == NO);
    [frozen setSuspended:NO];
    check([frozenOp isFinished] == YES);
    check(![[g_order lastObject]
        isEqualToString:@"frozen-never"]);

    // threadPriority clamps; execution blocks added
    // after finishing are dropped.
    NSBlockOperation *solo =
        [NSBlockOperation blockOperationWithBlock:^{}];
    [solo setThreadPriority:2.5];
    check([solo threadPriority] == 1.0);
    [solo setThreadPriority:-1.0];
    check([solo threadPriority] == 0.0);
    [solo start];
    check([solo isFinished] == YES);
    [solo addExecutionBlock:^{}];
    check([[solo executionBlocks] count] == 1);
    [solo waitUntilFinished];

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateOpQueueAppDelegate : NSObject {
    UIWindow *_window;
    GateOpQueueViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateOpQueueAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateOpQueueViewController alloc] init];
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
                [GateOpQueueAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
