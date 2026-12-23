// App-gate fixture: NSFileVersion edges.
// URL, resolved, discardable and removed
// state held as real values in-process;
// no version store, so other versions
// list empty and persistent identifiers
// answer nil. Invalid values raise in
// the foundation unit test; the guest
// reaches valid values only. Labels plus
// swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
@interface NSURL : NSObject
+ (NSURL *)fileURLWithPath:(NSString *)path;
@end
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

@interface GateFileVersionViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSFileVersion *_version;
    NSFileVersion *_current;
    NSURL *_url;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateFileVersionViewController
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
    [title setText:@"FileVersion"];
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

    // Plain init holds no item, unresolved,
    // not discardable, not removed, no
    // persistent identifier, no conflict.
    _version = [[NSFileVersion alloc] init];
    check(_version != nil);
    check([_version isKindOfClass:
        [NSFileVersion class]]);
    check([_version URL] == nil);
    check(![_version isResolved]);
    check(![_version isDiscardable]);
    check(![_version isConflict]);
    check([_version persistentIdentifier] == nil);
    check([_version modificationDate] == nil);
    check([_version localizedNameOfSavingComputer]
        == nil);
    check([[_version description]
        containsString:@"NSFileVersion"]);
    check([[_version description]
        containsString:@"url: none"]);
    check([[_version description]
        containsString:@"removed: false"]);

    [_stateLabel setText:gateLabel(@"FileVersion Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Current version holds the real item
    // URL, resolved, named from its path.
    _url = [NSURL fileURLWithPath:@"/tmp/doc.txt"];
    check(_url != nil);
    _current = [NSFileVersion
        currentVersionOfItemAtURL:_url];
    check(_current != nil);
    check([_current URL] == _url);
    check([_current isResolved]);
    check([[_current localizedName]
        isEqualToString:@"doc.txt"]);
    // Resolved and discardable are real
    // held values.
    [_current setResolved:NO];
    [_current setDiscardable:YES];
    check(![_current isResolved]);
    check([_current isDiscardable]);
    check([_version isEqual:_version]);
    check(![_version isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // No version store: other and conflict
    // versions empty, persistent lookup
    // nil, remove-other answers true.
    check([[NSFileVersion
        otherVersionsOfItemAtURL:_url] count] == 0);
    check([[NSFileVersion
        unresolvedConflictVersionsOfItemAtURL:_url]
        count] == 0);
    check([NSFileVersion versionOfItemAtURL:_url
        forPersistentIdentifier:@"pid-1"] == nil);
    check([NSFileVersion
        removeOtherVersionsOfItemAtURL:_url
        error:(NSError **)0]);
    // Remove marks removed, idempotently.
    check([_current removeAndReturnError:(NSError **)0]);
    check([_current removeAndReturnError:(NSError **)0]);
    check([[_current description]
        containsString:@"removed: true"]);
    // A second version is not equal and
    // hashes differently.
    check(![_version isEqual:_current]);
    check([_version hash] != [_current hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateFileVersionAppDelegate : NSObject {
    UIWindow *_window;
    GateFileVersionViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateFileVersionAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateFileVersionViewController alloc] init];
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
                [GateFileVersionAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
