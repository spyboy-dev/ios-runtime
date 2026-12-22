// App-gate fixture: NSUbiquitousKeyValueStore edges.
// Local sandbox persistence only, no iCloud sync exists
// here: defaultStore identity, typed setter/getter
// round-trips, coercion, copies, nil removal, first
// synchronize InitialSync notification, quota violation
// notification for an over-long key, and
// dictionaryRepresentation. Labels plus swatch pixels
// (red ready, green run, blue edges). Fixed values.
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

@interface GateKVRecorder : NSObject {
@public
    NSInteger _notes;
    NSInteger _lastReason;
    NSInteger _lastChanged;
    id _lastObject;
}
@end

@implementation GateKVRecorder
- (void)kvChanged:(NSNotification *)note {
    _notes++;
    _lastObject = [note object];
    NSDictionary *info = [note userInfo];
    _lastReason = [[info objectForKey:
        NSUbiquitousKeyValueStoreChangeReasonKey]
        integerValue];
    _lastChanged = [[info objectForKey:
        NSUbiquitousKeyValueStoreChangedKeysKey] count];
}
@end

@interface GateKVStoreViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    GateKVRecorder *_recorder;
    NSUbiquitousKeyValueStore *_store;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateKVStoreViewController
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
    [title setText:@"NSUbiquitousKeyValueStore"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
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

    _recorder = [[GateKVRecorder alloc] init];
    [[NSNotificationCenter defaultCenter]
        addObserver:_recorder selector:@selector(kvChanged:)
        name:NSUbiquitousKeyValueStoreDidChangeExternallyNotification
        object:nil];

    // defaultStore identity and class.
    _store = [NSUbiquitousKeyValueStore defaultStore];
    check(_store != nil);
    check(_store ==
        [NSUbiquitousKeyValueStore defaultStore]);
    check([_store isKindOfClass:
        [NSUbiquitousKeyValueStore class]]);
    check([_store isKindOfClass:[NSObject class]]);

    // Typed round-trips.
    [_store setString:@"hello" forKey:@"gate-greeting"];
    check([[_store stringForKey:@"gate-greeting"]
        isEqualToString:@"hello"]);
    [_store setBool:YES forKey:@"gate-flag"];
    check([_store boolForKey:@"gate-flag"]);
    [_store setLongLong:-42 forKey:@"gate-count"];
    check([_store longLongForKey:@"gate-count"] == -42);
    [_store setDouble:2.5 forKey:@"gate-ratio"];
    check([_store doubleForKey:@"gate-ratio"] == 2.5);
    [_store setArray:[NSArray arrayWithObjects:
        @"a", @"b", nil] forKey:@"gate-list"];
    check([[_store arrayForKey:@"gate-list"] count] == 2);
    check([[[_store arrayForKey:@"gate-list"]
        objectAtIndex:1] isEqualToString:@"b"]);
    [_store setDictionary:[NSDictionary
        dictionaryWithObjectsAndKeys:
            @"x", @"inner", nil] forKey:@"gate-map"];
    check([[[_store dictionaryForKey:@"gate-map"]
        objectForKey:@"inner"] isEqualToString:@"x"]);
    unsigned char raw[3] = {1, 2, 3};
    [_store setData:[NSData dataWithBytes:raw length:3]
        forKey:@"gate-blob"];
    check([[_store dataForKey:@"gate-blob"] length] == 3);
    [_store setObject:[NSNumber numberWithInteger:7]
        forKey:@"gate-num"];
    check([[_store objectForKey:@"gate-num"]
        integerValue] == 7);

    // Missing keys answer nil / NO / 0.
    [_store removeObjectForKey:@"gate-absent"];
    check([_store objectForKey:@"gate-absent"] == nil);
    check(![_store boolForKey:@"gate-absent"]);
    check([_store longLongForKey:@"gate-absent"] == 0);
    check([_store doubleForKey:@"gate-absent"] == 0);

    [_stateLabel setText:gateLabel(@"KV Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Coercion: number string form, string parsing,
    // exact-type getters answer nil.
    check([[_store stringForKey:@"gate-num"]
        isEqualToString:@"7"]);
    [_store setString:@"12.5" forKey:@"gate-textnum"];
    check([_store doubleForKey:@"gate-textnum"] == 12.5);
    check([_store longLongForKey:@"gate-textnum"] == 12);
    [_store setString:@"yes" forKey:@"gate-textbool"];
    check([_store boolForKey:@"gate-textbool"]);
    check([_store arrayForKey:@"gate-textbool"] == nil);
    check([_store dataForKey:@"gate-textbool"] == nil);
    check([_store dictionaryForKey:@"gate-textbool"] == nil);

    // dictionaryRepresentation is a copy of the store.
    NSDictionary *rep = [_store dictionaryRepresentation];
    check([rep count] >= 10);
    check([[rep objectForKey:@"gate-greeting"]
        isEqualToString:@"hello"]);
    check([[rep objectForKey:@"gate-count"]
        integerValue] == -42);

    // First synchronize posts InitialSyncChange with
    // every key; the second posts nothing.
    NSInteger notes = _recorder->_notes;
    check([_store synchronize]);
    check(_recorder->_notes == notes + 1);
    check(_recorder->_lastReason ==
        NSUbiquitousKeyValueStoreInitialSyncChange);
    check(_recorder->_lastChanged >= 10);
    check(_recorder->_lastObject == _store);
    check([_store synchronize]);
    check(_recorder->_notes == notes + 1);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil value removes; removeObjectForKey: removes.
    [_store setString:nil forKey:@"gate-greeting"];
    check([_store objectForKey:@"gate-greeting"] == nil);
    [_store removeObjectForKey:@"gate-flag"];
    check([_store objectForKey:@"gate-flag"] == nil);
    [_store removeObjectForKey:@"gate-flag"];

    // A 65-byte key breaks the 64-byte quota: nothing is
    // stored and the quota notification fires.
    NSString *longKey =
        @"kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk"
        @"kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk";
    check([longKey length] == 65);
    NSInteger notes = _recorder->_notes;
    [_store setString:@"nope" forKey:longKey];
    check([_store objectForKey:longKey] == nil);
    check(_recorder->_notes == notes + 1);
    check(_recorder->_lastReason ==
        NSUbiquitousKeyValueStoreQuotaViolationChange);
    check(_recorder->_lastChanged == 1);

    // Surviving values are untouched.
    check([_store longLongForKey:@"gate-count"] == -42);
    check([[_store dataForKey:@"gate-blob"] length] == 3);
    check([_store synchronize]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateKVStoreAppDelegate : NSObject {
    UIWindow *_window;
    GateKVStoreViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateKVStoreAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateKVStoreViewController alloc] init];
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
                [GateKVStoreAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
