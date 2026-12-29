// App-gate fixture:
// avassetwriterinput edges.
// Values held real; nothing
// shown, run or faked.
// Labels plus swatch
// (red/green/blue).
#import "GuestUIKit.h"
#import "GuestAVFoundation.h"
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
    AVAssetWriterInput *_subject;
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
    [title setText:@"AVAssetWriterInput"];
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
    _subject = [[AVAssetWriterInput alloc] initWithMediaType:(id)11];
    check(_subject != nil);
    check([_subject mediaType] == (id)11);
    check([_subject outputSettings] == nil);
    check([_subject sourceFormatHint] == nil);
    check([_subject languageCode] == nil);
    check([_subject metadata] == nil);
    check([_subject transform] == nil);
    check([_subject expectsMediaDataInRealTime] == NO);
    check([_subject marksOutputTrackAsEnabled] == NO);
    check([_subject readyForMoreMediaData] == NO);
    check([_subject finished] == NO);
    check([_subject mediaTimeScale] == 0);
    check(doubleEq([_subject preferredVolume], 0));
    [_stateLabel setText:gateLabel(@"AVAssetWriterInput Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setOutputSettings:(id)21];
    check([_subject outputSettings] == (id)21);
    [_subject setSourceFormatHint:(id)31];
    check([_subject sourceFormatHint] == (id)31);
    [_subject setLanguageCode:(id)41];
    check([_subject languageCode] == (id)41);
    [_subject setMetadata:(id)51];
    check([_subject metadata] == (id)51);
    [_subject setTransform:(id)61];
    check([_subject transform] == (id)61);
    [_subject setExpectsMediaDataInRealTime:YES];
    check([_subject expectsMediaDataInRealTime] == YES);
    [_subject setMarksOutputTrackAsEnabled:YES];
    check([_subject marksOutputTrackAsEnabled] == YES);
    [_subject setReadyForMoreMediaData:YES];
    check([_subject readyForMoreMediaData] == YES);
    [_subject setFinished:YES];
    check([_subject finished] == YES);
    [_subject setMediaTimeScale:12];
    check([_subject mediaTimeScale] == 12);
    [_subject setPreferredVolume:121];
    check(doubleEq([_subject preferredVolume], 121));
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    [_subject setOutputSettings:nil];
    check([_subject outputSettings] == nil);
    [_subject setSourceFormatHint:nil];
    check([_subject sourceFormatHint] == nil);
    [_subject setLanguageCode:nil];
    check([_subject languageCode] == nil);
    [_subject setMetadata:nil];
    check([_subject metadata] == nil);
    [_subject setTransform:nil];
    check([_subject transform] == nil);
    [_subject setExpectsMediaDataInRealTime:NO];
    check([_subject expectsMediaDataInRealTime] == NO);
    [_subject setMarksOutputTrackAsEnabled:NO];
    check([_subject marksOutputTrackAsEnabled] == NO);
    [_subject setReadyForMoreMediaData:NO];
    check([_subject readyForMoreMediaData] == NO);
    [_subject setFinished:NO];
    check([_subject finished] == NO);
    [_subject setMediaTimeScale:0];
    check([_subject mediaTimeScale] == 0);
    [_subject setPreferredVolume:0];
    check(doubleEq([_subject preferredVolume], 0));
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
