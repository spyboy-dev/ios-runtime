// App-gate fixture:
// searchtextfield edges.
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



@interface GateViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UISearchTextField *_subject;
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
    [title setText:@"SearchTextField"];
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
    _subject = [[UISearchTextField alloc] init];
    check(_subject != nil);
    check([[_subject tokens] count] == 0);
    check([_subject searchSuggestions] == nil);
    check([_subject tokenBackgroundColor] == nil);
    check([_subject allowsCopyingTokens] == YES);
    check([_subject allowsDeletingTokens] == YES);
    check([_subject textualRange] == nil);
    check([_subject description] != nil);
    [_stateLabel setText:gateLabel(@"SearchTextField Ready")];
}

- (void)runTapped:(UIButton *)sender {
    id icon = [UIImage systemImageNamed:@"magnifyingglass"];
    UISearchToken *tok1 = [UISearchToken
        tokenWithIcon:icon text:@"Cats"];
    UISearchToken *tok2 = [[UISearchToken alloc]
        initWithIcon:nil text:@"Dogs"];
    [_subject insertToken:tok1 atIndex:0];
    [_subject insertToken:tok2 atIndex:0];
    check([[_subject tokens] count] == 2);
    check([[_subject tokens] objectAtIndex:0] == tok2);
    check([[_subject tokensInRange:nil] count] == 2);
    check([_subject positionOfTokenAtIndex:0] == nil);
    [_subject removeTokenAtIndex:0];
    check([[_subject tokens] count] == 1);
    check([[_subject tokens] objectAtIndex:0] == tok1);
    [_subject setSearchSuggestions:
        [NSArray arrayWithObject:tok2]];
    check([[_subject searchSuggestions] count] == 1);
    [_subject setTokenBackgroundColor:[UIColor blueColor]];
    check([_subject tokenBackgroundColor] != nil);
    [_subject setAllowsCopyingTokens:NO];
    [_subject setAllowsDeletingTokens:NO];
    check([_subject allowsCopyingTokens] == NO);
    check([_subject allowsDeletingTokens] == NO);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    check([_subject isEqual:_subject]);
    check(![_subject isEqual:nil]);
    [_subject insertToken:nil atIndex:0];
    check([[_subject tokens] count] == 1);
    [_subject removeTokenAtIndex:9];
    check([[_subject tokens] count] == 1);
    [_subject setTokens:nil];
    check([[_subject tokens] count] == 0);
    [_subject init];
    check([[_subject tokens] count] == 0);
    check([_subject allowsCopyingTokens] == YES);
    check([_subject allowsDeletingTokens] == YES);
    UISearchTextField *fresh = [[UISearchTextField alloc]
        initWithCoder:nil];
    check(fresh != nil);
    check([fresh allowsCopyingTokens] == YES);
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
