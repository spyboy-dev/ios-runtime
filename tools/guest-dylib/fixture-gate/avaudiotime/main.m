// App-gate fixture:
// avaudiotime edges.
// Values held real; nothing
// shown, run or faked.
// Labels plus swatch
// (red/green/blue).
#import "GuestUIKit.h"
#import "GuestAVFAudio.h"
@interface NSDateComponents : NSObject
- (void)setHour:(NSInteger)hour;
- (NSInteger)hour;
- (void)setMinute:(NSInteger)minute;
- (NSInteger)minute;
@end


@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSSet : NSObject
+ (NSSet *)setWithObjects:(id)firstObject, ...;
- (NSUInteger)count;
- (BOOL)containsObject:(id)object;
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
    AVAudioTime *_subject;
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
    [title setText:@"AVAudioTime"];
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
    _subject = [[AVAudioTime alloc] init];
    check(_subject != nil);
    check([_subject hostTime] == 0);
    check([_subject sampleTime] == 0);
    check(doubleEq([_subject sampleRate], 0));
    check([_subject isHostTimeValid] == NO);
    check([_subject hostTimeValid] == NO);
    check([_subject isSampleTimeValid] == NO);
    check([_subject sampleTimeValid] == NO);
    [_stateLabel setText:gateLabel(@"AVAudioTime Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setHostTime:1100000000ULL];
    [_subject setSampleTime:48000];
    [_subject setSampleRate:48000];
    check([_subject hostTime] == 1100000000ULL);
    check([_subject sampleTime] == 48000);
    check(doubleEq([_subject sampleRate], 48000));
    check([_subject isHostTimeValid] == YES);
    check([_subject isSampleTimeValid] == YES);
    AVAudioTime *byHost = [AVAudioTime timeWithHostTime:2000000000ULL];
    check([byHost hostTime] == 2000000000ULL);
    check([byHost isSampleTimeValid] == NO);
    AVAudioTime *bySample = [AVAudioTime timeWithSampleTime:96000 atRate:48000];
    check([bySample sampleTime] == 96000);
    check([bySample isHostTimeValid] == NO);
    AVAudioTime *both = [[AVAudioTime alloc] initWithHostTime:3000000000ULL sampleTime:144000 atRate:48000];
    check([both hostTime] == 3000000000ULL);
    check([both sampleTime] == 144000);
    AVAudioTime *extra = [both extrapolateTimeFromAnchor:_subject];
    check([extra hostTime] == 3000000000ULL);
    check([AVAudioTime hostTimeForSeconds:2] == 2000000000ULL);
    check(doubleEq([AVAudioTime secondsForHostTime:2000000000ULL], 2));
    check([_subject audioTimeStamp] == _subject);
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    AVAudioTime *fresh =
        [[AVAudioTime alloc] init];
    check(fresh != nil);
    check([fresh hostTime] == 0);
    AVAudioTime *coded =
        [[AVAudioTime alloc] initWithCoder:nil];
    check(coded != nil);
    AVAudioTime *zeroHost = [[AVAudioTime alloc] initWithHostTime:0];
    check([zeroHost isHostTimeValid] == YES);
    check([zeroHost isSampleTimeValid] == NO);
    [fresh setHostTime:5];
    check([fresh hostTime] == 5);
    [fresh setHostTimeValid:NO];
    check([fresh isHostTimeValid] == NO);
    check([AVAudioTime hostTimeForSeconds:-1] == 0);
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
