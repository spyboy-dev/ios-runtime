// App-gate fixture:
// avspeechsynthesisprovidervoice edges.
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
    AVSpeechSynthesisProviderVoice *_subject;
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
    [title setText:@"AVSpeechSynthesisProviderVoice"];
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
    _subject = [[AVSpeechSynthesisProviderVoice alloc] init];
    check(_subject != nil);
    check([_subject name] == nil);
    check([_subject identifier] == nil);
    check([_subject primaryLanguages] == nil);
    check([_subject supportedLanguages] == nil);
    check([_subject age] == 0);
    check([_subject gender] == 0);
    check([_subject version] == nil);
    check([_subject voiceSize] == 0);
    [_stateLabel setText:gateLabel(@"AVSpeechSynthesisProviderVoice Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setName:(id)11];
    check([_subject name] == (id)11);
    [_subject setIdentifier:(id)21];
    check([_subject identifier] == (id)21);
    [_subject setPrimaryLanguages:(id)31];
    check([_subject primaryLanguages] == (id)31);
    [_subject setSupportedLanguages:(id)41];
    check([_subject supportedLanguages] == (id)41);
    [_subject setAge:2];
    check([_subject age] == 2);
    [_subject setGender:1];
    check([_subject gender] == 1);
    [_subject setVersion:(id)51];
    check([_subject version] == (id)51);
    [_subject setVoiceSize:3];
    check([_subject voiceSize] == 3);
    [_subject updateSpeechVoices];
    check([_subject updateCount] == 1);
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    AVSpeechSynthesisProviderVoice *fresh = [[AVSpeechSynthesisProviderVoice alloc]
        initWithName:(id)61 identifier:(id)71 primaryLanguages:(id)81 supportedLanguages:(id)91];
    check(fresh != nil);
    check([fresh name] == (id)61);
    check([fresh identifier] == (id)71);
    check([fresh primaryLanguages] == (id)81);
    check([fresh supportedLanguages] == (id)91);
    AVSpeechSynthesisProviderVoice *coded = [[AVSpeechSynthesisProviderVoice alloc] initWithCoder:nil];
    check(coded != nil);
    check([coded name] == nil);
    [fresh setName:nil];
    check([fresh name] == nil);
    [fresh setIdentifier:nil];
    check([fresh identifier] == nil);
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
