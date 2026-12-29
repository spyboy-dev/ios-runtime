// App-gate fixture:
// avmusictrack edges.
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
    AVMusicTrack *_subject;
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
    [title setText:@"AVMusicTrack"];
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
    _subject = [[AVMusicTrack alloc] init];
    check(_subject != nil);
    check([_subject destinationAudioUnit] == nil);
    check([_subject destinationMIDIEndpoint] == 0);
    check(doubleEq([_subject lengthInBeats], 0));
    check(doubleEq([_subject lengthInSeconds], 0));
    check(doubleEq([_subject loopRange].start, 0));
    check(doubleEq([_subject loopRange].length, 0));
    check([_subject loopingEnabled] == NO);
    check([_subject isLoopingEnabled] == NO);
    check([_subject muted] == NO);
    check([_subject isMuted] == NO);
    check([_subject soloed] == NO);
    check([_subject isSoloed] == NO);
    check([_subject numberOfLoops] == 0);
    check(doubleEq([_subject offsetTime], 0));
    check([_subject timeResolution] == 0);
    check([_subject usesAutomatedParameters] == NO);
    check([_subject eventCount] == 0);
    [_stateLabel setText:gateLabel(@"AVMusicTrack Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setDestinationAudioUnit:(id)21];
    check([_subject destinationAudioUnit] == (id)21);
    [_subject setDestinationMIDIEndpoint:31];
    check([_subject destinationMIDIEndpoint] == 31);
    [_subject setLengthInBeats:16.0];
    check(doubleEq([_subject lengthInBeats], 16.0));
    [_subject setLengthInSeconds:8.0];
    check(doubleEq([_subject lengthInSeconds], 8.0));
    GuestBeatRange range; range.start = 4.0; range.length = 2.0;
    [_subject setLoopRange:range];
    check(doubleEq([_subject loopRange].start, 4.0));
    check(doubleEq([_subject loopRange].length, 2.0));
    [_subject setLoopingEnabled:YES];
    check([_subject loopingEnabled] == YES);
    check([_subject isLoopingEnabled] == YES);
    [_subject setMuted:YES];
    check([_subject muted] == YES);
    check([_subject isMuted] == YES);
    [_subject setSoloed:YES];
    check([_subject soloed] == YES);
    check([_subject isSoloed] == YES);
    [_subject setNumberOfLoops:3];
    check([_subject numberOfLoops] == 3);
    [_subject setOffsetTime:0.5];
    check(doubleEq([_subject offsetTime], 0.5));
    [_subject setTimeResolution:480];
    check([_subject timeResolution] == 480);
    [_subject setUsesAutomatedParameters:YES];
    check([_subject usesAutomatedParameters] == YES);
    [_subject addEvent:(id)41 atBeat:1.5];
    check([_subject eventCount] == 1);
    check([_subject lastEvent] == (id)41);
    check(doubleEq([_subject lastEventBeat], 1.5));
    [_subject addEvent:(id)51 at:2.5];
    check([_subject eventCount] == 2);
    check([_subject lastEvent] == (id)51);
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    AVMusicTrack *fresh = [[AVMusicTrack alloc] init];
    check(fresh != nil);
    check([fresh eventCount] == 0);
    AVMusicTrack *coded = [[AVMusicTrack alloc] initWithCoder:nil];
    check(coded != nil);
    [_subject clearEventsInRange:[_subject loopRange]];
    check([_subject eventCount] == 0);
    check([_subject lastEvent] == nil);
    [_subject setMuted:NO];
    check([_subject muted] == NO);
    [_subject setDestinationAudioUnit:nil];
    check([_subject destinationAudioUnit] == nil);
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
