// App-gate fixture: NSFileProviderService edges.
// A named service handle in this guest process only:
// name round-trips and equality is by name, but asking
// for the file-provider connection answers a nil
// connection plus NSFileProviderErrorDomain
// server-unreachable (-1003) because no file-provider
// daemon or extension host exists here and none is
// faked. Labels plus swatch pixels (red ready, green
// run, blue edges). Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_fail_lines[8];
static BOOL g_flag;
static id g_item;
static id g_error;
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

@interface GateFileServiceViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSFileProviderService *_service;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateFileServiceViewController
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
    [title setText:@"NSFileProviderService"];
    [title setFont:[UIFont boldSystemFontOfSize:24]];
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

    _service = [[NSFileProviderService alloc]
        initWithName:@"com.example.service"];
    check([_service isKindOfClass:[NSFileProviderService class]]);
    check([_service isKindOfClass:[NSObject class]]);
    check([[_service name]
        isEqualToString:@"com.example.service"]);
    NSFileProviderService *again = [[NSFileProviderService alloc]
        initWithName:@"com.example.service"];
    check([_service isEqual:again]);
    check([_service hash] == [again hash]);
    NSFileProviderService *other = [[NSFileProviderService alloc]
        initWithName:@"com.example.other"];
    check(![_service isEqual:other]);
    NSFileProviderService *bare =
        [[NSFileProviderService alloc] init];
    check([bare name] == nil);

    [_stateLabel setText:gateLabel(@"Service Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // No daemon or extension host here: the connection
    // request answers nil plus server-unreachable.
    g_flag = NO;
    g_item = nil;
    g_error = nil;
    [_service getFileProviderConnectionWithCompletionHandler:
        ^(id connection, id error) {
            g_flag = YES;
            g_item = connection;
            g_error = error;
        }];
    check(g_flag);
    check(g_item == nil);
    check([[g_error domain]
        isEqualToString:@"NSFileProviderErrorDomain"]);
    check([g_error code] == -1003);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Copy keeps the name and stays equal; a second
    // connection request answers the same honest error.
    NSFileProviderService *copy = [_service copy];
    check([[copy name] isEqualToString:@"com.example.service"]);
    check([_service isEqual:copy]);
    g_flag = NO;
    g_item = nil;
    g_error = nil;
    [copy getFileProviderConnectionWithCompletionHandler:
        ^(id connection, id error) {
            g_flag = YES;
            g_item = connection;
            g_error = error;
        }];
    check(g_flag);
    check(g_item == nil);
    check([g_error code] == -1003);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateFileServiceAppDelegate : NSObject {
    UIWindow *_window;
    GateFileServiceViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateFileServiceAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateFileServiceViewController alloc] init];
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
                [GateFileServiceAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
