// Scene fixture: the real-app shape that placeholdered on
// device. The app delegate creates no window and implements
// no configuration callback; Info.plist's
// UIApplicationSceneManifest names GateSceneDelegate, whose
// willConnect builds the window around a root controller.
#import "GuestUIKit.h"

@class UIApplication;
@class UIScene;
@class UISceneSession;
@class UISceneConnectionOptions;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateSceneRootViewController : UIViewController
@end

@implementation GateSceneRootViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    UILabel *label = [[UILabel alloc] initWithFrame:CGRectMake(20, 120, 350, 40)];
    [label setText:@"Scene Window"];
    [label setFont:[UIFont boldSystemFontOfSize:24]];
    [label setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:label];
}
@end

@interface GateSceneDelegate : NSObject {
    UIWindow *_window;
}
- (UIWindow *)window;
- (void)scene:(UIScene *)scene
    willConnectToSession:(UISceneSession *)session
                 options:(UISceneConnectionOptions *)options;
@end

@implementation GateSceneDelegate
- (UIWindow *)window { return _window; }
- (void)scene:(UIScene *)scene
    willConnectToSession:(UISceneSession *)session
                 options:(UISceneConnectionOptions *)options {
    check(scene != nil);
    check(session != nil);
    _window = [[UIWindow alloc] initWithWindowScene:(UIWindowScene *)scene];
    GateSceneRootViewController *root =
        [[GateSceneRootViewController alloc] init];
    [_window setRootViewController:root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    check([_window rootViewController] == root);
}
@end

@interface GateSceneAppDelegate : NSObject
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateSceneAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    // No window, no configuration callback: manifest only.
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateSceneAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
