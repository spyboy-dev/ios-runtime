// App-gate fixture: arm64e ISA on a host without
// FEAT_PAuth/FEAT_LRCPC (Snapdragon 720G, qemu cortex-a53).
// Executes pacia/autia/braa/xpaci and ldapr/ldapur inline;
// the runtime rewrites them to plain forms at load time
// (iDroid ikernel shape). On a PAuth host they execute
// natively and the same checks pass. Main returns 42 only
// if every check passes.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

static long answer(void) { return 42; }
static volatile long g_cell = 1234;
static volatile long g_pair[2] = {7, 99};

// pacia + autia + braa through a signed function pointer.
static long call_signed(void) {
    register long (*fn)(void) __asm__("x16") = answer;
    register long disc __asm__("x17") = 0x1234;
    long out;
    __asm__ volatile(
        "mov x19, x30\n\t"
        "pacia x16, x17\n\t"
        "blraa x16, x17\n\t"
        "mov x30, x19\n\t"
        "mov %[out], x0"
        : [out] "=r"(out)
        : "r"(fn), "r"(disc)
        : "x0", "x19", "memory");
    return out;
}

// xpaci strips a signed pointer back to the plain value.
static long strip_signed(void) {
    register long v __asm__("x16") = (long)&g_cell;
    register long disc __asm__("x17") = 0x5678;
    long out;
    __asm__ volatile(
        "pacia x16, x17\n\t"
        "autia x16, x17\n\t"
        "pacia x16, x17\n\t"
        "xpaci x16\n\t"
        "mov %[out], x16"
        : [out] "=r"(out)
        : "r"(v), "r"(disc)
        : "memory");
    return out;
}

// ldapr (RCpc acquire) and ldapur (RCpc acquire+offset).
static long rcpc_loads(void) {
    register volatile long *p __asm__("x16") = &g_cell;
    register volatile long *q __asm__("x17") = g_pair;
    long a, b;
    // .inst: the arm64e target has no +lrcpc3 for ldapur.
    // ldapr x8, [x16]; ldapur x9, [x17, #8]
    __asm__ volatile(
        ".inst 0xf8bfc208\n\t"
        ".inst 0xd9408229\n\t"
        "mov %[a], x8\n\t"
        "mov %[b], x9"
        : [a] "=r"(a), [b] "=r"(b)
        : "r"(p), "r"(q)
        : "x8", "x9", "memory");
    return a + b;
}

@interface GateArm64eViewController : UIViewController {
    UILabel *_statusLabel;
}
@end

@implementation GateArm64eViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"arm64e ISA"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _statusLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 300, 350, 30)];
    [_statusLabel setText:@"arm64e-ok"];
    [_statusLabel setFont:[UIFont systemFontOfSize:16]];
    [_statusLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_statusLabel];

    __asm__ volatile("paciasp\n\tautiasp" ::: "memory");
    check(call_signed() == 42);
    check(strip_signed() == (long)&g_cell);
    check(rcpc_loads() == 1234 + 99);

    if (g_failures != 0) [_statusLabel setText:@"arm64e-failed"];
}
@end

@interface GateArm64eAppDelegate : NSObject {
    UIWindow *_window;
    GateArm64eViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateArm64eAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateArm64eViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateArm64eAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
