// App-gate fixture: NSHost edges. Current host and
// loopback aliases, name and address resolution with
// inet_aton and IPv6 canonical forms, unknown and
// invalid answers nil, an address-only host with no
// names, isEqualToHost: sharing a name or address, and
// the host cache identity across flush and disable.
// Labels plus swatch pixels (red ready, green run, blue
// edges). Fixed values.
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

static BOOL gateContains(NSArray *list, NSString *value) {
    for (NSUInteger i = 0; i < [list count]; i++) {
        if ([[list objectAtIndex:i] isEqualToString:value]) {
            return YES;
        }
    }
    return NO;
}

@interface GateHostViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateHostViewController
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
    [title setText:@"NSHost"];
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

    // Current host: localhost on both loopbacks, the
    // guest hostname as an alias name.
    [NSHost setHostCacheEnabled:YES];
    [NSHost flushHostCache];
    NSHost *current = [NSHost currentHost];
    check(current != nil);
    check([current isKindOfClass:[NSHost class]]);
    check([current isKindOfClass:[NSObject class]]);
    check([[current name] isEqualToString:@"localhost"]);
    check([[current names] count] == 2);
    check(gateContains([current names], @"localhost"));
    check(gateContains([current names], @"iphone"));
    check([[current address] isEqualToString:@"127.0.0.1"]);
    check([[current addresses] count] == 2);
    check(gateContains([current addresses], @"127.0.0.1"));
    check(gateContains([current addresses], @"::1"));
    check([[current localizedName]
        isEqualToString:@"localhost"]);

    // Name and address lookups answer the cached current
    // host: case and a trailing dot do not matter, the
    // iphone alias and inet_aton short forms resolve.
    check([NSHost hostWithName:@"localhost"] == current);
    check([NSHost hostWithName:@"LOCALHOST."] == current);
    check([NSHost hostWithName:@"iphone"] == current);
    check([NSHost hostWithName:@"127.0.0.1"] == current);
    check([NSHost hostWithName:@"127.1"] == current);
    check([NSHost hostWithAddress:@"127.0.0.1"] == current);
    check([NSHost hostWithAddress:@"::1"] == current);
    check([NSHost hostWithAddress:@"127.0.0.2"] == current);
    check([current isEqualToHost:[NSHost currentHost]]);

    [_stateLabel setText:gateLabel(@"Host Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Unknown and invalid answers are nil.
    check([NSHost hostWithName:@"gate-unknown.invalid"]
        == nil);
    check([NSHost hostWithName:@"bad name!"] == nil);
    check([NSHost hostWithName:@""] == nil);
    check([NSHost hostWithName:@"999.1.1.1"] == nil);
    check([NSHost hostWithAddress:@"999.1.1.1"] == nil);
    check([NSHost hostWithAddress:@"example.com"] == nil);
    check([NSHost hostWithAddress:@""] == nil);

    // A valid address with no local name: no names, the
    // address kept, localizedName nil.
    NSHost *remote = [NSHost hostWithAddress:@"192.0.2.10"];
    check(remote != nil);
    check([remote name] == nil);
    check([[remote names] count] == 0);
    check([[remote address] isEqualToString:@"192.0.2.10"]);
    check([[remote addresses] count] == 1);
    check([remote localizedName] == nil);
    check([remote isEqualToHost:
        [NSHost hostWithAddress:@"192.0.2.10"]]);
    check(![remote isEqualToHost:[NSHost currentHost]]);
    check(![remote isEqualToHost:nil]);
    check(![[NSHost currentHost] isEqualToHost:remote]);

    // Canonical forms: IPv6 compression, a dropped zone,
    // octal and hex inet_aton parts.
    NSHost *v6 = [NSHost hostWithAddress:
        @"2001:0db8:0000:0000:0000:0000:0000:0001"];
    check([[v6 address] isEqualToString:@"2001:db8::1"]);
    NSHost *zoned = [NSHost hostWithAddress:@"fe80::1%en0"];
    check([[zoned address] isEqualToString:@"fe80::1"]);
    NSHost *octal = [NSHost hostWithAddress:
        @"0300.0250.0002.0012"];
    check([[octal address] isEqualToString:@"192.168.2.10"]);
    NSHost *hex = [NSHost hostWithAddress:@"0xc000020a"];
    check([[hex address] isEqualToString:@"192.0.2.10"]);
    check([hex isEqualToHost:remote]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Cache on by default: identity holds until a flush,
    // then a fresh but equal host answers.
    check([NSHost isHostCacheEnabled]);
    NSHost *before = [NSHost currentHost];
    check([NSHost hostWithName:@"localhost"] == before);
    [NSHost flushHostCache];
    NSHost *after = [NSHost currentHost];
    check(after != before);
    check([after isEqualToHost:before]);
    check([after isEqual:before]);
    check([after hash] == [before hash]);
    check([NSHost hostWithAddress:@"::1"] == after);

    // Cache off: fresh instances, still equal. Back on:
    // identity holds again.
    [NSHost setHostCacheEnabled:NO];
    check(![NSHost isHostCacheEnabled]);
    NSHost *one = [NSHost hostWithName:@"localhost"];
    NSHost *two = [NSHost hostWithName:@"localhost"];
    check(one != two);
    check([one isEqualToHost:two]);
    [NSHost setHostCacheEnabled:YES];
    check([NSHost isHostCacheEnabled]);
    check([NSHost hostWithName:@"localhost"] ==
        [NSHost currentHost]);

    // Plain alloc/init is the current host.
    NSHost *plain = [[NSHost alloc] init];
    check([[plain name] isEqualToString:@"localhost"]);
    check([plain isEqualToHost:[NSHost currentHost]]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateHostAppDelegate : NSObject {
    UIWindow *_window;
    GateHostViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateHostAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateHostViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateHostAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
