// App-gate fixture: NSProgress. The tree shape apps
// use: implicit children under becomeCurrent, discrete
// progress opting out, explicit children with pending
// counts, fraction rolling up, cancel/pause/resume
// propagating to children with handlers firing once,
// file/throughput properties synced with userInfo keys,
// performAsCurrent running its block as current. Host
// checks exact labels plus swatch pixels (red ready,
// green tree, blue edges). Every value is fixed.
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

static NSInteger g_parent_cancels = 0;
static NSInteger g_child_cancels = 0;
static NSInteger g_pauses = 0;
static NSInteger g_resumes = 0;
static BOOL g_saw_current = NO;

static BOOL closeTo(double a, double b) {
    double d = a - b;
    return d < 0.000001 && d > -0.000001;
}

@interface GateProgressViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)treeTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateProgressViewController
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
    [title setText:@"NSProgress"];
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

    [self buttonWithTitle:@"Tree" x:60
        action:@selector(treeTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    // Defaults: indeterminate, cancellable, not pausable.
    NSProgress *fresh = [[NSProgress alloc] init];
    check([fresh totalUnitCount] == -1);
    check([fresh completedUnitCount] == 0);
    check([fresh isIndeterminate] == YES);
    check([fresh indeterminate] == YES);
    check([fresh isCancellable] == YES);
    check([fresh cancellable] == YES);
    check([fresh isPausable] == NO);
    check([fresh pausable] == NO);
    check([fresh isCancelled] == NO);
    check([fresh isPaused] == NO);
    check([fresh isFinished] == NO);
    check([fresh isOld] == NO);
    check([fresh old] == NO);
    check(closeTo([fresh fractionCompleted], 0.0));
    check([NSProgress currentProgress] == nil);
    check([fresh kind] == nil);
    check([fresh throughput] == nil);
    check([fresh estimatedTimeRemaining] == nil);
    check([fresh fileURL] == nil);
    check([fresh fileOperationKind] == nil);
    check([fresh fileTotalCount] == -1);

    // Fraction clamps at both ends; finished at total.
    NSProgress *leaf =
        [NSProgress progressWithTotalUnitCount:10];
    check([leaf isIndeterminate] == NO);
    [leaf setCompletedUnitCount:5];
    check(closeTo([leaf fractionCompleted], 0.5));
    check([leaf isFinished] == NO);
    [leaf setCompletedUnitCount:25];
    check(closeTo([leaf fractionCompleted], 1.0));
    check([leaf isFinished] == YES);
    check([leaf finished] == YES);
    [leaf setCompletedUnitCount:-3];
    check(closeTo([leaf fractionCompleted], 0.0));
    [leaf setTotalUnitCount:-1];
    check([leaf isIndeterminate] == YES);
    check([leaf isFinished] == NO);

    [_stateLabel setText:gateLabel(@"Progress Ready")];
}

- (void)treeTapped:(UIButton *)sender {
    // Implicit child contributes its pending count;
    // discrete progress never attaches.
    NSProgress *parent =
        [NSProgress discreteProgressWithTotalUnitCount:100];
    [parent becomeCurrentWithPendingUnitCount:40];
    check([NSProgress currentProgress] == parent);
    NSProgress *implicit =
        [NSProgress progressWithTotalUnitCount:10];
    NSProgress *discrete =
        [NSProgress discreteProgressWithTotalUnitCount:10];
    [parent resignCurrent];
    check([NSProgress currentProgress] == nil);
    [implicit setCompletedUnitCount:5];
    check(closeTo([parent fractionCompleted], 0.2));
    [discrete setCompletedUnitCount:10];
    check(closeTo([parent fractionCompleted], 0.2));

    // Explicit child; re-adding updates, not doubles.
    NSProgress *explicit = [NSProgress
        progressWithTotalUnitCount:60
        parent:parent pendingUnitCount:60];
    [explicit setCompletedUnitCount:30];
    check(closeTo([parent fractionCompleted], 0.5));
    [parent addChild:explicit withPendingUnitCount:60];
    check(closeTo([parent fractionCompleted], 0.5));
    check([parent completedUnitCount] == 0);

    // Finished children add their pending counts.
    [implicit setCompletedUnitCount:10];
    [explicit setCompletedUnitCount:60];
    check(closeTo([parent fractionCompleted], 1.0));
    check([parent completedUnitCount] == 100);
    check([parent isFinished] == YES);

    // initWithParent:userInfo: under a current parent
    // takes the pending count; userInfo round-trips.
    NSProgress *root =
        [NSProgress discreteProgressWithTotalUnitCount:10];
    [root becomeCurrentWithPendingUnitCount:10];
    NSDictionary *info = [NSDictionary
        dictionaryWithObject:@"job" forKey:@"name"];
    NSProgress *child = [[NSProgress alloc]
        initWithParent:nil userInfo:info];
    [root resignCurrent];
    check([[[child userInfo] objectForKey:@"name"]
        isEqualToString:@"job"]);
    [child setTotalUnitCount:4];
    [child setCompletedUnitCount:2];
    check(closeTo([root fractionCompleted], 0.5));

    // Nested becomeCurrent restores the previous one.
    NSProgress *outer =
        [NSProgress discreteProgressWithTotalUnitCount:1];
    NSProgress *inner =
        [NSProgress discreteProgressWithTotalUnitCount:1];
    [outer becomeCurrentWithPendingUnitCount:1];
    [inner becomeCurrentWithPendingUnitCount:1];
    check([NSProgress currentProgress] == inner);
    [inner resignCurrent];
    check([NSProgress currentProgress] == outer);
    [outer resignCurrent];
    check([NSProgress currentProgress] == nil);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Tree Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Cancel propagates to children; handlers fire once.
    NSProgress *parent =
        [NSProgress discreteProgressWithTotalUnitCount:10];
    NSProgress *child = [NSProgress
        progressWithTotalUnitCount:5
        parent:parent pendingUnitCount:10];
    g_parent_cancels = 0;
    g_child_cancels = 0;
    [parent setCancellationHandler:^{ g_parent_cancels++; }];
    [child setCancellationHandler:^{ g_child_cancels++; }];
    [parent cancel];
    check([parent isCancelled] == YES);
    check([parent cancelled] == YES);
    check([child isCancelled] == YES);
    check(g_parent_cancels == 1);
    check(g_child_cancels == 1);
    [parent cancel];
    check(g_parent_cancels == 1);
    check(g_child_cancels == 1);

    // Pause and resume propagate the same way.
    NSProgress *pauser =
        [NSProgress discreteProgressWithTotalUnitCount:10];
    NSProgress *pausedChild = [NSProgress
        progressWithTotalUnitCount:5
        parent:pauser pendingUnitCount:10];
    g_pauses = 0;
    g_resumes = 0;
    [pauser setPausable:YES];
    check([pauser isPausable] == YES);
    [pauser setPausingHandler:^{ g_pauses++; }];
    [pauser setResumingHandler:^{ g_resumes++; }];
    [pauser pause];
    check([pauser isPaused] == YES);
    check([pauser paused] == YES);
    check([pausedChild isPaused] == YES);
    check(g_pauses == 1);
    [pauser pause];
    check(g_pauses == 1);
    [pauser resume];
    check([pauser isPaused] == NO);
    check([pausedChild isPaused] == NO);
    check(g_resumes == 1);
    [pauser resume];
    check(g_resumes == 1);

    // File and throughput properties sync with userInfo.
    NSProgress *file =
        [NSProgress discreteProgressWithTotalUnitCount:100];
    [file setKind:@"NSProgressKindFile"];
    check([[file kind] isEqualToString:@"NSProgressKindFile"]);
    [file setFileTotalCount:8];
    [file setFileCompletedCount:3];
    check([[[file userInfo]
        objectForKey:@"NSProgressFileTotalCountKey"]
        integerValue] == 8);
    check([[[file userInfo]
        objectForKey:@"NSProgressFileCompletedCountKey"]
        integerValue] == 3);
    [file setUserInfoObject:[NSNumber numberWithInteger:9]
        forKey:@"NSProgressFileTotalCountKey"];
    check([file fileTotalCount] == 9);
    [file setFileOperationKind:
        @"NSProgressFileOperationKindDownloading"];
    check([[file fileOperationKind] isEqualToString:
        @"NSProgressFileOperationKindDownloading"]);
    check([[[file userInfo]
        objectForKey:@"NSProgressFileOperationKindKey"]
        isEqualToString:
        @"NSProgressFileOperationKindDownloading"]);
    [file setThroughput:[NSNumber numberWithInteger:2048]];
    check([[file throughput] integerValue] == 2048);
    check([[[file userInfo]
        objectForKey:@"NSProgressThroughputKey"]
        integerValue] == 2048);
    [file setThroughput:nil];
    check([file throughput] == nil);
    [file setEstimatedTimeRemaining:
        [NSNumber numberWithDouble:2.5]];
    check(closeTo([[file estimatedTimeRemaining]
        doubleValue], 2.5));
    [file setEstimatedTimeRemaining:nil];
    check([file estimatedTimeRemaining] == nil);
    [file setUserInfoObject:@"note" forKey:@"custom"];
    check([[[file userInfo] objectForKey:@"custom"]
        isEqualToString:@"note"]);
    [file setUserInfoObject:nil forKey:@"custom"];
    check([[file userInfo] objectForKey:@"custom"] == nil);

    // Descriptions: custom wins, nil restores default.
    [file setCompletedUnitCount:50];
    [file setLocalizedDescription:@"Copying"];
    check([[file localizedDescription]
        isEqualToString:@"Copying"]);
    [file setLocalizedAdditionalDescription:@"3 of 8 files"];
    check([[file localizedAdditionalDescription]
        isEqualToString:@"3 of 8 files"]);
    [file setLocalizedDescription:nil];
    check([[file localizedDescription]
        isEqualToString:@"50% completed"]);

    // Void flag and subscriber token round-trip.
    check([file isVoid] == NO);
    [file setVoid:YES];
    check([file void] == YES);
    id token = [NSProgress
        addSubscriberForFileURL:nil
        withPublishingHandler:^(NSProgress *published) {}];
    check(token != nil);
    [NSProgress removeSubscriber:token];
    [file publish];
    [file unpublish];

    // performAsCurrent runs the block as current; the
    // implicit child created inside rolls up, and the
    // receiver resigns afterwards.
    NSProgress *performer =
        [NSProgress discreteProgressWithTotalUnitCount:10];
    g_saw_current = NO;
    [performer performAsCurrentWithPendingUnitCount:10
        usingBlock:^{
            g_saw_current =
                [NSProgress currentProgress] == performer;
            NSProgress *inside =
                [NSProgress progressWithTotalUnitCount:2];
            [inside setCompletedUnitCount:1];
        }];
    check(g_saw_current == YES);
    check(closeTo([performer fractionCompleted], 0.5));
    check([NSProgress currentProgress] == nil);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateProgressAppDelegate : NSObject {
    UIWindow *_window;
    GateProgressViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateProgressAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateProgressViewController alloc] init];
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
                [GateProgressAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
