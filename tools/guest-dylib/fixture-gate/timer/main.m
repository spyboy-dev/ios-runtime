// App-gate fixture: Timer. The NSTimer/NSRunLoop shape
// nearly every real utility app uses for clocks, polling,
// and debounce: scheduled repeating target/selector timer
// with userInfo, tolerance, and fireDate; one-shot timer
// fired manually (invalid afterwards, second fire a no-op);
// block timer; unscheduled timer that stays silent until
// added with addTimer:forMode:, then a repeating timer
// whose fire date is a day in the past fires exactly once
// when the run loop runs (missed repeats coalesce, they do
// not burst) and reschedules into the future. Tick fires
// the repeating timer by hand, Stop invalidates it and
// proves a later fire is a no-op. Host side checks the
// exact label plus swatch pixels (red fresh, green after
// Tick, blue after Stop). No wall-clock waiting: every
// firing is driven explicitly, so counts are exact.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSDate (GateTimer)
+ (NSDate *)dateWithTimeIntervalSinceNow:(NSTimeInterval)interval;
- (NSTimeInterval)timeIntervalSinceDate:(NSDate *)date;
@end

@interface NSTimer : NSObject
+ (NSTimer *)timerWithTimeInterval:(NSTimeInterval)interval
                            target:(id)target
                          selector:(SEL)selector
                          userInfo:(id)userInfo
                           repeats:(BOOL)repeats;
+ (NSTimer *)scheduledTimerWithTimeInterval:(NSTimeInterval)interval
                                     target:(id)target
                                   selector:(SEL)selector
                                   userInfo:(id)userInfo
                                    repeats:(BOOL)repeats;
+ (NSTimer *)scheduledTimerWithTimeInterval:(NSTimeInterval)interval
                                    repeats:(BOOL)repeats
                                      block:(void (^)(NSTimer *timer))block;
+ (NSTimer *)timerWithFireDate:(NSDate *)date
                      interval:(NSTimeInterval)interval
                        target:(id)target
                      selector:(SEL)selector
                      userInfo:(id)userInfo
                       repeats:(BOOL)repeats;
- (void)fire;
- (void)invalidate;
- (BOOL)isValid;
- (NSDate *)fireDate;
- (void)setFireDate:(NSDate *)date;
- (NSTimeInterval)timeInterval;
- (id)userInfo;
- (NSTimeInterval)tolerance;
- (void)setTolerance:(NSTimeInterval)tolerance;
@end

@interface NSRunLoop : NSObject
+ (NSRunLoop *)mainRunLoop;
+ (NSRunLoop *)currentRunLoop;
- (void)addTimer:(NSTimer *)timer forMode:(NSString *)mode;
- (void)runUntilDate:(NSDate *)date;
- (NSDate *)limitDateForMode:(NSString *)mode;
@end

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_blocks = 0;
#define check(condition) do { \
    if (!(condition)) { \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

@interface GateTimerViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_tickButton;
    UIButton *_stopButton;
    NSTimer *_ticker;
    NSInteger _ticks;
    NSInteger _once;
    NSInteger _late;
}
- (void)tickFired:(NSTimer *)timer;
- (void)onceFired:(NSTimer *)timer;
- (void)lateFired:(NSTimer *)timer;
- (void)tickTapped:(UIButton *)sender;
- (void)stopTapped:(UIButton *)sender;
- (void)updateLabel;
@end

@implementation GateTimerViewController
- (void)updateLabel {
    [_stateLabel setText:[NSString stringWithFormat:
        @"Ticks:%ld Once:%ld Blocks:%ld Late:%ld Valid:%d F:%ld@%ld",
        (long)_ticks, (long)_once, (long)g_blocks, (long)_late,
        [_ticker isValid] ? 1 : 0,
        (long)g_failures, (long)g_first_fail]];
}
- (void)tickFired:(NSTimer *)timer {
    check(timer == _ticker);
    check([[timer userInfo] isEqualToString:@"tick"]);
    _ticks++;
}
- (void)onceFired:(NSTimer *)timer {
    check([timer userInfo] == nil);
    _once++;
}
- (void)lateFired:(NSTimer *)timer {
    check([timer userInfo] == nil);
    _late++;
}
- (UIButton *)buttonWithTitle:(NSString *)title x:(double)x
                       action:(SEL)action inView:(UIView *)view {
    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(x, 550, 80, 50)];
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

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Timer"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _swatch = [[UIView alloc] initWithFrame:CGRectMake(20, 180, 350, 120)];
    [_swatch setBackgroundColor:[UIColor redColor]];
    [view addSubview:_swatch];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 330, 350, 40)];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];

    // Scheduled repeating timer: valid, carries userInfo,
    // fire date one interval out, tolerance round-trips.
    _ticker = [NSTimer scheduledTimerWithTimeInterval:60
                                               target:self
                                             selector:@selector(tickFired:)
                                             userInfo:@"tick"
                                              repeats:YES];
    check(_ticker != nil);
    check([_ticker isValid] == YES);
    check([_ticker timeInterval] == 60);
    check([[_ticker userInfo] isEqualToString:@"tick"]);
    check([_ticker tolerance] == 0);
    [_ticker setTolerance:0.5];
    check([_ticker tolerance] == 0.5);
    NSTimeInterval untilFire =
        [[_ticker fireDate] timeIntervalSinceDate:[NSDate date]];
    check(untilFire > 55 && untilFire <= 60);
    [_ticker setFireDate:[NSDate dateWithTimeIntervalSinceNow:120]];
    untilFire = [[_ticker fireDate] timeIntervalSinceDate:[NSDate date]];
    check(untilFire > 115 && untilFire <= 120);

    // One-shot unscheduled timer fired by hand: fires once,
    // invalid afterwards, a second fire does nothing.
    NSTimer *once = [NSTimer timerWithTimeInterval:30
                                            target:self
                                          selector:@selector(onceFired:)
                                          userInfo:nil
                                           repeats:NO];
    check(once != nil);
    check([once isValid] == YES);
    [once fire];
    check(_once == 1);
    check([once isValid] == NO);
    [once fire];
    check(_once == 1);

    // Block timer, also one-shot.
    NSTimer *blockTimer =
        [NSTimer scheduledTimerWithTimeInterval:3600
                                        repeats:NO
                                          block:^(NSTimer *timer) {
                                              check(timer != nil);
                                              g_blocks++;
                                          }];
    check(blockTimer != nil);
    check([blockTimer isValid] == YES);
    [blockTimer fire];
    check(g_blocks == 1);
    check([blockTimer isValid] == NO);
    [blockTimer fire];
    check(g_blocks == 1);

    // Unscheduled repeating timer with a fire date a day in
    // the past: silent while unscheduled, then exactly one
    // coalesced firing once added to the run loop and the
    // loop runs, rescheduled into the future.
    NSRunLoop *runLoop = [NSRunLoop mainRunLoop];
    check(runLoop != nil);
    check(runLoop == [NSRunLoop currentRunLoop]);
    NSTimer *late = [NSTimer
        timerWithFireDate:[NSDate dateWithTimeIntervalSinceNow:-86400]
                 interval:5
                   target:self
                 selector:@selector(lateFired:)
                 userInfo:nil
                  repeats:YES];
    check(late != nil);
    check([late isValid] == YES);
    check([late timeInterval] == 5);
    [runLoop runUntilDate:[NSDate date]];
    check(_late == 0);
    [runLoop addTimer:late forMode:@"kCFRunLoopDefaultMode"];
    [runLoop runUntilDate:[NSDate date]];
    check(_late == 1);
    check([late isValid] == YES);
    check([[late fireDate] timeIntervalSinceDate:[NSDate date]] > 0);
    NSDate *limit = [runLoop limitDateForMode:@"kCFRunLoopDefaultMode"];
    check(limit != nil);
    check([limit timeIntervalSinceDate:[NSDate date]] > 0);
    [late invalidate];
    check([late isValid] == NO);
    [runLoop runUntilDate:[NSDate dateWithTimeIntervalSinceNow:10]];
    check(_late == 1);
    check(_ticks == 0);

    _tickButton = [self buttonWithTitle:@"Tick" x:110
                                 action:@selector(tickTapped:) inView:view];
    _stopButton = [self buttonWithTitle:@"Stop" x:200
                                 action:@selector(stopTapped:) inView:view];
    [self updateLabel];
}
- (void)tickTapped:(UIButton *)sender {
    check(sender == _tickButton);
    [_ticker fire];
    check([_ticker isValid] == YES);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [self updateLabel];
}
- (void)stopTapped:(UIButton *)sender {
    check(sender == _stopButton);
    NSInteger ticksBefore = _ticks;
    [_ticker invalidate];
    check([_ticker isValid] == NO);
    [_ticker fire];
    check(_ticks == ticksBefore);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [self updateLabel];
}
@end

@interface GateTimerAppDelegate : NSObject {
    UIWindow *_window;
    GateTimerViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateTimerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateTimerViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateTimerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
