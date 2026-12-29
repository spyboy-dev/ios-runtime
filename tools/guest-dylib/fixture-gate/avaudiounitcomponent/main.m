// App-gate fixture:
// avaudiounitcomponent edges.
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
    AVAudioUnitComponent *_subject;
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
    [title setText:@"AVAudioUnitComponent"];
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
    _subject = [[AVAudioUnitComponent alloc] init];
    check(_subject != nil);
    check([_subject name] == nil);
    check([_subject manufacturerName] == nil);
    check([_subject version] == 0);
    check([_subject hasCustomView] == NO);
    check([_subject isSandboxSafe] == NO);
    check([_subject audioComponentDescription].componentType == 0);
    [_stateLabel setText:gateLabel(@"AVAudioUnitComponent Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setName:(id)11];
    check([_subject name] == (id)11);
    [_subject setManufacturerName:(id)21];
    check([_subject manufacturerName] == (id)21);
    [_subject setTypeName:(id)31];
    check([_subject typeName] == (id)31);
    [_subject setLocalizedTypeName:(id)41];
    check([_subject localizedTypeName] == (id)41);
    [_subject setVersion:66051];
    check([_subject version] == 66051);
    [_subject setVersionString:(id)51];
    check([_subject versionString] == (id)51);
    [_subject setComponentURL:(id)61];
    check([_subject componentURL] == (id)61);
    [_subject setIconURL:(id)71];
    check([_subject iconURL] == (id)71);
    [_subject setIcon:(id)81];
    check([_subject icon] == (id)81);
    [_subject setAllTagNames:(id)91];
    check([_subject allTagNames] == (id)91);
    [_subject setUserTagNames:(id)101];
    check([_subject userTagNames] == (id)101);
    [_subject setAvailableArchitectures:(id)111];
    check([_subject availableArchitectures] == (id)111);
    [_subject setConfigurationDictionary:(id)121];
    check([_subject configurationDictionary] == (id)121);
    [_subject setAudioComponent:(id)131];
    check([_subject audioComponent] == (id)131);
    [_subject setHasCustomView:YES];
    check([_subject hasCustomView] == YES);
    [_subject setHasMIDIInput:YES];
    check([_subject hasMIDIInput] == YES);
    [_subject setHasMIDIOutput:YES];
    check([_subject hasMIDIOutput] == YES);
    [_subject setSandboxSafe:YES];
    check([_subject sandboxSafe] == YES);
    check([_subject isSandboxSafe] == YES);
    [_subject setPassesAUVal:YES];
    check([_subject passesAUVal] == YES);
    GuestAudioComponentDescription desc = {1, 2, 3, 4, 5};
    [_subject setAudioComponentDescription:desc];
    check([_subject audioComponentDescription].componentType == 1);
    check([_subject audioComponentDescription].componentFlagsMask == 5);
    check([_subject supportsNumberInputChannels:2 outputChannels:2] == YES);
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    AVAudioUnitComponent *fresh = [[AVAudioUnitComponent alloc] init];
    check(fresh != nil);
    check([fresh name] == nil);
    AVAudioUnitComponent *coded = [[AVAudioUnitComponent alloc] initWithCoder:nil];
    check(coded != nil);
    check([fresh supportsNumberInputChannels:-1 outputChannels:2] == NO);
    check([fresh supportsNumberInputChannels:2 outputChannels:99] == NO);
    [fresh setName:(id)11];
    check([fresh name] == (id)11);
    [fresh setName:nil];
    check([fresh name] == nil);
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
