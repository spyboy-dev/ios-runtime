// App-gate fixture:
// suggestion item edges.
// Values held real; nothing
// shown, run or faked.
// Labels plus swatch
// (red/green/blue).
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

static BOOL doubleEq(double a, double b) {
    double d = a - b;
    if (d < 0) d = -d;
    return d < 0.001;
}




@interface NSAttributedString : NSObject
- (id)initWithString:(NSString *)string;
- (NSString *)string;
@end

@interface GateViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UISearchSuggestionItem *_subject;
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
    [title setText:@"SearchSuggestionItem"];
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
    id icon = [UIImage systemImageNamed:@"magnifyingglass"];
    _subject = [[UISearchSuggestionItem alloc]
        initWithLocalizedSuggestion:@"Cats"
               localizedDescription:@"Animals"
                          iconImage:icon];
    check(_subject != nil);
    check([[_subject localizedSuggestion]
        isEqualToString:@"Cats"]);
    check([[_subject localizedDescription]
        isEqualToString:@"Animals"]);
    check([_subject iconImage] == icon);
    check([_subject localizedAttributedSuggestion] == nil);
    check([_subject representedObject] == nil);
    check([_subject description] != nil);
    [_stateLabel setText:gateLabel(@"SearchSuggestionItem Ready")];
}

- (void)runTapped:(UIButton *)sender {
    [_subject setRepresentedObject:self];
    check([_subject representedObject] == self);
    NSAttributedString *attributed =
        [[NSAttributedString alloc] initWithString:@"Dogs"];
    UISearchSuggestionItem *other =
        [[UISearchSuggestionItem alloc]
            initWithLocalizedAttributedSuggestion:attributed
                             localizedDescription:@"Pets"];
    check(other != nil && other != _subject);
    check([other localizedAttributedSuggestion] == attributed);
    check([[other localizedSuggestion]
        isEqualToString:@"Dogs"]);
    check([[other localizedDescription]
        isEqualToString:@"Pets"]);
    check([other iconImage] == nil);
    id made = [UISearchSuggestionItem
        suggestionWithLocalizedSuggestion:@"Birds"
                        descriptionString:@"Sky"];
    check(made != nil && made != _subject);
    check([[made localizedSuggestion]
        isEqualToString:@"Birds"]);
    check([[made localizedDescription]
        isEqualToString:@"Sky"]);
    check([[_subject localizedSuggestion]
        isEqualToString:@"Cats"]);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    check([_subject isEqual:_subject]);
    check(![_subject isEqual:nil]);
    [_subject setRepresentedObject:nil];
    check([_subject representedObject] == nil);
    [_subject init];
    check([_subject localizedSuggestion] == nil);
    check([_subject localizedDescription] == nil);
    check([_subject iconImage] == nil);
    UISearchSuggestionItem *fresh =
        [[UISearchSuggestionItem alloc]
            initWithCoder:nil];
    check(fresh != nil);
    check([fresh localizedSuggestion] == nil);
    check([fresh representedObject] == nil);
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
