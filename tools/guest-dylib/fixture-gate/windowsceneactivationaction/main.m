// App-gate fixture:
// windowsceneactivationaction edges.
// Values held real; nothing
// shown, run or faked.
// Labels plus swatch
// (red/green/blue).
#import "GuestUIKit.h"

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
    UIWindowSceneActivationAction *_subject;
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
    [title setText:@"WindowSceneActivationAction"];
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
    _subject = [[UIWindowSceneActivationAction alloc] init];
    check(_subject != nil);
    check([_subject title] == nil);
    check([_subject image] == nil);
    check([_subject identifier] == nil);
    check([_subject handler] == nil);
    check([_subject alternateAction] == nil);
    check([_subject configurationProvider] == nil);
    check([[_subject description] length] > 0);
    [_stateLabel setText:gateLabel(@"WindowSceneActivationAction Ready")];
}

- (void)runTapped:(UIButton *)sender {
    id image = [[NSObject alloc] init];
    id handler = [[NSObject alloc] init];
    id action = [UIWindowSceneActivationAction
        actionWithTitle:@"Open" image:image
        identifier:@"open.id" handler:handler];
    check(action != nil && action != _subject);
    check([[action title] isEqualToString:@"Open"]);
    check([action image] == image);
    check([[action identifier] isEqualToString:@"open.id"]);
    check([action handler] == handler);
    check([action alternateAction] == nil);
    id plain = [UIWindowSceneActivationAction
        actionWithHandler:handler];
    check(plain != nil && plain != action);
    check([plain handler] == handler);
    check([plain title] == nil);
    [_subject setTitle:@"Main"];
    check([[_subject title] isEqualToString:@"Main"]);
    [_subject setImage:image];
    check([_subject image] == image);
    [_subject setIdentifier:@"main.id"];
    check([[_subject identifier] isEqualToString:@"main.id"]);
    [_subject setHandler:handler];
    check([_subject handler] == handler);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    id alternate = [UIWindowSceneActivationAction
        actionWithTitle:@"Alt" image:nil
        identifier:@"alt.id" handler:nil];
    id provider = [[NSObject alloc] init];
    id action = [UIWindowSceneActivationAction
        actionWithIdentifier:@"scene.id"
        alternateAction:alternate
        configurationProvider:provider];
    check(action != nil);
    check([[action identifier] isEqualToString:@"scene.id"]);
    check([action alternateAction] == alternate);
    check([action configurationProvider] == provider);
    check([action title] == nil);
    [_subject setAlternateAction:alternate];
    check([_subject alternateAction] == alternate);
    [_subject setConfigurationProvider:provider];
    check([_subject configurationProvider] == provider);
    [_subject setTitle:nil];
    check([_subject title] == nil);
    id fresh = [[UIWindowSceneActivationAction alloc]
        initWithCoder:nil];
    check(fresh != nil && fresh != _subject);
    check([fresh title] == nil);
    check([[fresh description] length] > 0);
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
