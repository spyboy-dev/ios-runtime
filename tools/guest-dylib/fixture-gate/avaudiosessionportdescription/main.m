// App-gate fixture:
// avaudiosessionportdescription edges.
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
    AVAudioSessionPortDescription *_subject;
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
    [title setText:@"AVAudioSessionPortDescription"];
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
    _subject = [[AVAudioSessionPortDescription alloc] init];
    check(_subject != nil);
    check([_subject UID] == nil);
    check([_subject uid] == nil);
    check([_subject bluetoothMicrophoneExtension] == nil);
    check([_subject channels] == nil);
    check([_subject dataSources] == nil);
    check([_subject hasHardwareVoiceCallProcessing] == NO);
    check([_subject isSpatialAudioEnabled] == NO);
    check([_subject spatialAudioEnabled] == NO);
    check([_subject portName] == nil);
    check([_subject portType] == nil);
    check([_subject preferredDataSource] == nil);
    check([_subject selectedDataSource] == nil);
    [_stateLabel setText:gateLabel(@"AVAudioSessionPortDescription Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setUID:_subject];
    [_subject setBluetoothMicrophoneExtension:_subject];
    [_subject setChannels:_subject];
    [_subject setDataSources:_subject];
    [_subject setHasHardwareVoiceCallProcessing:YES];
    [_subject setSpatialAudioEnabled:YES];
    [_subject setPortName:_subject];
    [_subject setPortType:_subject];
    check([_subject setPreferredDataSource:_subject error:(id *)0]);
    [_subject setSelectedDataSource:_subject];
    check([_subject UID] == _subject);
    check([_subject uid] == _subject);
    check([_subject bluetoothMicrophoneExtension] == _subject);
    check([_subject channels] == _subject);
    check([_subject dataSources] == _subject);
    check([_subject hasHardwareVoiceCallProcessing] == YES);
    check([_subject isSpatialAudioEnabled] == YES);
    check([_subject spatialAudioEnabled] == YES);
    check([_subject portName] == _subject);
    check([_subject portType] == _subject);
    check([_subject preferredDataSource] == _subject);
    check([_subject selectedDataSource] == _subject);
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    AVAudioSessionPortDescription *fresh =
        [[AVAudioSessionPortDescription alloc] init];
    check(fresh != nil);
    check([fresh portName] == nil);
    AVAudioSessionPortDescription *coded =
        [[AVAudioSessionPortDescription alloc] initWithCoder:nil];
    check(coded != nil);
    check([fresh setPreferredDataSource:nil error:(id *)0]);
    check([fresh preferredDataSource] == nil);
    [fresh setChannels:fresh];
    check([fresh channels] == fresh);
    [fresh setUID:nil];
    check([fresh UID] == nil);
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
