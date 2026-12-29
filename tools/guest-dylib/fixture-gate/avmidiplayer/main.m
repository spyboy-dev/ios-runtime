// App-gate fixture:
// avmidiplayer edges.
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
    AVMIDIPlayer *_subject;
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
    [title setText:@"AVMIDIPlayer"];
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
    _subject = [[AVMIDIPlayer alloc] init];
    check(_subject != nil);
    check([_subject contentsURL] == nil);
    check([_subject data] == nil);
    check([_subject soundBankURL] == nil);
    check(doubleEq([_subject duration], 0));
    check(doubleEq([_subject rate], 1.0));
    check(doubleEq([_subject currentPosition], 0));
    check([_subject playing] == NO);
    check([_subject isPlaying] == NO);
    [_stateLabel setText:gateLabel(@"AVMIDIPlayer Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setContentsURL:(id)11];
    check([_subject contentsURL] == (id)11);
    [_subject setData:(id)21];
    check([_subject data] == (id)21);
    [_subject setSoundBankURL:(id)31];
    check([_subject soundBankURL] == (id)31);
    [_subject setDuration:60.0];
    check(doubleEq([_subject duration], 60.0));
    [_subject setRate:1.5];
    check(doubleEq([_subject rate], 1.5));
    [_subject setCurrentPosition:12.5];
    check(doubleEq([_subject currentPosition], 12.5));
    [_subject prepareToPlay];
    check([_subject prepared] == YES);
    [_subject play:(id)41];
    check([_subject playing] == YES);
    check([_subject isPlaying] == YES);
    check([_subject completionHandler] == (id)41);
    [_subject stop];
    check([_subject playing] == NO);
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    AVMIDIPlayer *fresh = [[AVMIDIPlayer alloc] initWithContentsOfURL:(id)11 soundBankURL:(id)31 error:(id *)0];
    check(fresh != nil);
    check([fresh contentsURL] == (id)11);
    check([fresh soundBankURL] == (id)31);
    check(doubleEq([fresh rate], 1.0));
    AVMIDIPlayer *fromData = [[AVMIDIPlayer alloc] initWithData:(id)21 soundBankURL:nil error:(id *)0];
    check(fromData != nil);
    check([fromData data] == (id)21);
    AVMIDIPlayer *coded = [[AVMIDIPlayer alloc] initWithCoder:nil];
    check(coded != nil);
    [fresh setContentsURL:nil];
    check([fresh contentsURL] == nil);
    [fresh stop];
    check([fresh isPlaying] == NO);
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
