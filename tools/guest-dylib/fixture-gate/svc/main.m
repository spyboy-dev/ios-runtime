// App-gate fixture: direct Darwin svc. Statically linked
// code issuing svc #0x80 directly (no libSystem import
// boundary): getpid, write, an unknown number (carry +
// ENOSYS), and the mach thread_self trap. The runtime traps
// these (iDroid ikernel shape) and answers from the HLE
// subset; main returns 42 only if every check passes.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);
extern int getpid(void);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

// One direct svc: number in x16, args x0-x2, result x0,
// carry out in *carry (Darwin error convention).
static long direct_svc(long number, long a0, long a1, long a2, long *carry) {
    register long x16 __asm__("x16") = number;
    register long x0 __asm__("x0") = a0;
    register long x1 __asm__("x1") = a1;
    register long x2 __asm__("x2") = a2;
    long c;
    __asm__ volatile(
        "svc #0x80\n\t"
        "cset %[c], cs"
        : "+r"(x0), [c] "=r"(c)
        : "r"(x16), "r"(x1), "r"(x2)
        : "memory");
    *carry = c;
    return x0;
}

@interface GateSvcViewController : UIViewController {
    UILabel *_statusLabel;
}
@end

@implementation GateSvcViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Direct svc"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _statusLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 300, 350, 30)];
    [_statusLabel setText:@"svc-running"];
    [_statusLabel setFont:[UIFont systemFontOfSize:16]];
    [_statusLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_statusLabel];

    long carry = -1;
    long pid = direct_svc(20, 0, 0, 0, &carry); // getpid
    check(pid > 0);
    check(pid == getpid());
    check(carry == 0);

    const char *msg = "svc-write-ok\n";
    long written = direct_svc(4, 1, (long)msg, 13, &carry); // write
    check(written == 13);
    check(carry == 0);

    long bad = direct_svc(9999, 0, 0, 0, &carry); // unknown
    check(bad == 78); // ENOSYS
    check(carry == 1);

    long self_port = direct_svc(-27, 0, 0, 0, &carry); // thread_self
    check(self_port != 0);

    [_statusLabel setText:(g_failures == 0 ? @"svc-ok" : @"svc-failed")];
}
@end

@interface GateSvcAppDelegate : NSObject {
    UIWindow *_window;
    GateSvcViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateSvcAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateSvcViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateSvcAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
