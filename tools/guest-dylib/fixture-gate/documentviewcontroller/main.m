// App-gate fixture:
// handlers edges.
// Values held real; nothing
// shown, run or faked.
// Labels plus swatch
// (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);
@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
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
    UIDocumentViewController *_subject;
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
    [title setText:@"DocumentVC"];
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
    id doc = [NSDictionary dictionaryWithObject:@"a.pdf"
        forKey:@"name"];
    _subject = [[UIDocumentViewController alloc]
        initWithDocument:doc];
    check(_subject != nil);
    check([_subject document] == doc);
    check([_subject primaryAction] == nil);
    check([_subject backgroundAccessoryView] == nil);
    check([_subject browserViewController] == nil);
    check([_subject undoRedoItemGroup] == nil);
    [_stateLabel setText:gateLabel(@"DocumentVC Ready")];
}

- (void)runTapped:(UIButton *)sender {
    id opts = [NSDictionary dictionaryWithObject:@"open"
        forKey:@"mode"];
    [_subject setLaunchOptions:opts];
    check([_subject launchOptions] == opts);
    id primary = [NSArray arrayWithObject:@"edit"];
    [_subject setPrimaryAction:primary];
    check([_subject primaryAction] == primary);
    id secondary = [NSArray arrayWithObject:@"share"];
    [_subject setSecondaryAction:secondary];
    check([_subject secondaryAction] == secondary);
    UIView *bg = [[UIView alloc]
        initWithFrame:CGRectMake(0, 0, 10, 10)];
    [_subject setBackgroundAccessoryView:bg];
    check([_subject backgroundAccessoryView] == bg);
    UIView *fg = [[UIView alloc]
        initWithFrame:CGRectMake(0, 0, 10, 10)];
    [_subject setForegroundAccessoryView:fg];
    check([_subject foregroundAccessoryView] == fg);
    id browser = [[UIViewController alloc] init];
    [_subject setBrowserViewController:browser];
    check([_subject browserViewController] == browser);
    [_subject setDocumentTargetView:fg];
    check([_subject documentTargetView] == fg);
    id undo = [NSArray arrayWithObject:@"undo"];
    [_subject setUndoRedoItemGroup:undo];
    check([_subject undoRedoItemGroup] == undo);
    [_subject setTitle:@"Doc"];
    check([[_subject title] isEqual:@"Doc"]);
    check([_subject createDocumentActionWithIntent:opts]
        == nil);
    [_subject openDocumentCompletionHandler:primary];
    [_subject documentDidOpen];
    [_subject navigationItemDidUpdate];
    check([[_subject description] length] > 0);
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    [_subject setPrimaryAction:@"edit"];
    check([_subject primaryAction] != nil);
    [_subject setBackgroundAccessoryView:
        [NSNumber numberWithInt:3]];
    check([_subject backgroundAccessoryView] != nil);
    [_subject setTitle:(NSString *)
        [NSNumber numberWithInt:2]];
    check([[_subject title] isEqual:@"Doc"]);
    id bad = [[UIDocumentViewController alloc]
        initWithDocument:nil];
    check(bad == nil);
    id bad2 = [[UIDocumentViewController alloc]
        initWithDocument:@"a.pdf"];
    check(bad2 == nil);
    check([_subject isEqual:_subject]);
    [_subject setPrimaryAction:nil];
    check([_subject primaryAction] == nil);
    [_subject setTitle:nil];
    check([_subject title] == nil);
    [_subject init];
    check([_subject document] == nil);
    check([_subject undoRedoItemGroup] == nil);
    check([_subject launchOptions] == nil);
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
