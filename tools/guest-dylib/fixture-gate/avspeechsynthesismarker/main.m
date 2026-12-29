// App-gate fixture:
// avspeechsynthesismarker edges.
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
    AVSpeechSynthesisMarker *_subject;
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
    [title setText:@"AVSpeechSynthesisMarker"];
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
    _subject = [[AVSpeechSynthesisMarker alloc] init];
    check(_subject != nil);
    check([_subject mark] == 0);
    check([_subject textRange].location == 0);
    check([_subject textRange].length == 0);
    check([_subject byteSampleOffset] == 0);
    check([_subject bookmarkName] == nil);
    check([_subject phoneme] == nil);
    [_stateLabel setText:gateLabel(@"AVSpeechSynthesisMarker Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setMark:1];
    check([_subject mark] == 1);
    [_subject setTextRange:NSMakeRange(2, 5)];
    check([_subject textRange].location == 2);
    check([_subject textRange].length == 5);
    [_subject setByteSampleOffset:4096];
    check([_subject byteSampleOffset] == 4096);
    [_subject setBookmarkName:(id)11];
    check([_subject bookmarkName] == (id)11);
    [_subject setPhoneme:(id)21];
    check([_subject phoneme] == (id)21);
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    AVSpeechSynthesisMarker *word = [[AVSpeechSynthesisMarker alloc]
        initWithWordRange:NSMakeRange(0, 4) atByteSampleOffset:128];
    check(word != nil);
    check([word mark] == 0);
    check([word textRange].length == 4);
    check([word byteSampleOffset] == 128);
    AVSpeechSynthesisMarker *sentence = [[AVSpeechSynthesisMarker alloc]
        initWithSentenceRange:NSMakeRange(0, 9) atByteSampleOffset:256];
    check([sentence mark] == 1);
    AVSpeechSynthesisMarker *paragraph = [[AVSpeechSynthesisMarker alloc]
        initWithParagraphRange:NSMakeRange(0, 20) atByteSampleOffset:512];
    check([paragraph mark] == 2);
    AVSpeechSynthesisMarker *bookmark = [[AVSpeechSynthesisMarker alloc]
        initWithBookmarkName:(id)31 atByteSampleOffset:768];
    check([bookmark mark] == 3);
    check([bookmark bookmarkName] == (id)31);
    check([bookmark byteSampleOffset] == 768);
    AVSpeechSynthesisMarker *phoneme = [[AVSpeechSynthesisMarker alloc]
        initWithPhonemeString:(id)41 atByteSampleOffset:1024];
    check([phoneme mark] == 4);
    check([phoneme phoneme] == (id)41);
    AVSpeechSynthesisMarker *typed = [[AVSpeechSynthesisMarker alloc]
        initWithMarkerType:2 forTextRange:NSMakeRange(6, 3)
        atByteSampleOffset:2048];
    check([typed mark] == 2);
    check([typed textRange].location == 6);
    check([typed textRange].length == 3);
    AVSpeechSynthesisMarker *coded = [[AVSpeechSynthesisMarker alloc] initWithCoder:nil];
    check(coded != nil);
    [word setBookmarkName:nil];
    check([word bookmarkName] == nil);
    [word setByteSampleOffset:0];
    check([word byteSampleOffset] == 0);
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
