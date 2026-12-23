// App-gate fixture: NSFilePromiseProvider edges.
// The promised file type is listed and answers hasItem,
// delegate and userInfo round-trip, and representations
// registered normally still load in this process. Loading
// the promised type answers NSItemProviderErrorDomain
// item-unavailable (-1000): fulfilling it needs the
// delegate's writePromiseToURL:completionHandler:, whose
// completion block this bridge cannot mint, and no file
// is faked. Labels plus swatch pixels (red ready, green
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

@interface GatePromiseDelegate : NSObject
@end
@implementation GatePromiseDelegate
- (NSString *)filePromiseProvider:(id)provider
                  fileNameForType:(NSString *)fileType {
    return @"promised.txt";
}
- (void)filePromiseProvider:(id)provider
          writePromiseToURL:(NSURL *)url
          completionHandler:(void (^)(id error))handler {
    handler(nil);
}
@end

@interface GateFilePromiseViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSFilePromiseProvider *_provider;
    GatePromiseDelegate *_delegate;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateFilePromiseViewController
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
    [title setText:@"NSFilePromiseProvider"];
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

    _delegate = [[GatePromiseDelegate alloc] init];
    _provider = [[NSFilePromiseProvider alloc]
        initWithFileType:@"public.plain-text"
                delegate:_delegate];
    check([_provider isKindOfClass:
        [NSFilePromiseProvider class]]);
    check([_provider isKindOfClass:[NSItemProvider class]]);
    check([_provider isKindOfClass:[NSObject class]]);
    check([[_provider fileType]
        isEqualToString:@"public.plain-text"]);
    check([_provider delegate] == _delegate);
    check([[_provider registeredTypeIdentifiers] count] == 1);
    check([[[_provider registeredTypeIdentifiers]
        objectAtIndex:0] isEqualToString:@"public.plain-text"]);
    check([_provider
        hasItemConformingToTypeIdentifier:@"public.text"]);
    check([_provider
        hasItemConformingToTypeIdentifier:@"public.data"]);
    check(![_provider
        hasItemConformingToTypeIdentifier:@"public.image"]);
    check(![_provider canLoadObjectOfClass:[NSString class]]);
    check([_provider userInfo] == nil);
    [_provider setUserInfo:[NSDictionary
        dictionaryWithObject:@"v" forKey:@"k"]];
    check([[[_provider userInfo] objectForKey:@"k"]
        isEqualToString:@"v"]);

    [_stateLabel setText:gateLabel(@"Promise Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // The promised load answers item-unavailable: the
    // delegate completion block cannot be minted here.
    g_flag = NO;
    g_item = nil;
    g_error = nil;
    id progress = [_provider
        loadFileRepresentationForTypeIdentifier:
            @"public.plain-text"
        completionHandler:^(NSURL *url, BOOL openInPlace,
                            id error) {
            g_flag = YES;
            g_item = url;
            g_error = error;
        }];
    check(progress != nil);
    check(g_flag);
    check(g_item == nil);
    check([[g_error domain]
        isEqualToString:@"NSItemProviderErrorDomain"]);
    check([g_error code] == -1000);

    // A representation registered normally on the same
    // provider still loads in this process.
    [_provider registerObject:@"plain note"
        visibility:NSItemProviderRepresentationVisibilityAll];
    check([_provider canLoadObjectOfClass:[NSString class]]);
    g_flag = NO;
    g_item = nil;
    g_error = nil;
    [_provider loadObjectOfClass:[NSString class]
        completionHandler:^(id object, id error) {
            g_flag = YES;
            g_item = object;
            g_error = error;
        }];
    check(g_flag);
    check(g_error == nil);
    check([g_item isEqualToString:@"plain note"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Delegate and userInfo clear on nil.
    [_provider setDelegate:nil];
    check([_provider delegate] == nil);
    [_provider setDelegate:_delegate];
    check([_provider delegate] == _delegate);
    [_provider setUserInfo:nil];
    check([_provider userInfo] == nil);

    // A second provider promises its own type only.
    NSFilePromiseProvider *other =
        [[NSFilePromiseProvider alloc]
            initWithFileType:@"public.png" delegate:_delegate];
    check([[other registeredTypeIdentifiers] count] == 1);
    check([other
        hasItemConformingToTypeIdentifier:@"public.image"]);
    check(![other
        hasItemConformingToTypeIdentifier:@"public.text"]);
    g_flag = NO;
    g_item = nil;
    g_error = nil;
    [other loadDataRepresentationForTypeIdentifier:@"public.png"
        completionHandler:^(NSData *data, id error) {
            g_flag = YES;
            g_item = data;
            g_error = error;
        }];
    check(g_flag);
    check(g_item == nil);
    check([g_error code] == -1000);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateFilePromiseAppDelegate : NSObject {
    UIWindow *_window;
    GateFilePromiseViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateFilePromiseAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateFilePromiseViewController alloc] init];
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
                [GateFilePromiseAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
