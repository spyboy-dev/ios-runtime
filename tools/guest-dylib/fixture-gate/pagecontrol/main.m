// App-gate fixture: Page control. A UIPageControl with
// five pages starting on page 1. Taps left of the current
// dot decrement, taps right of it increment, clamped at
// both ends; valueChanged fires only when the page
// actually changes. Programmatic sets clamp and stay
// silent.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GatePageControlViewController : UIViewController {
    UIPageControl *_pageControl;
    UILabel *_pageLabel;
    NSInteger _events;
}
- (void)pageChanged:(UIPageControl *)sender;
@end

@implementation GatePageControlViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Page Control"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _pageControl = [[UIPageControl alloc] initWithFrame:CGRectMake(20, 170, 300, 44)];
    [_pageControl setNumberOfPages:5];
    [_pageControl setPageIndicatorTintColor:[UIColor grayColor]];
    [_pageControl setCurrentPageIndicatorTintColor:[UIColor blackColor]];
    [_pageControl addTarget:self action:@selector(pageChanged:)
        forControlEvents:UIControlEventValueChanged];
    [view addSubview:_pageControl];

    _pageLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 240, 350, 30)];
    [_pageLabel setText:@"Page: 1 Events: 0"];
    [_pageLabel setFont:[UIFont systemFontOfSize:16]];
    [_pageLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_pageLabel];

    // Programmatic sets round-trip, clamp, and stay
    // silent: no valueChanged may fire for any of them.
    check([_pageControl numberOfPages] == 5);
    [_pageControl setCurrentPage:99];
    check([_pageControl currentPage] == 4);
    [_pageControl setCurrentPage:-3];
    check([_pageControl currentPage] == 0);
    [_pageControl setCurrentPage:1];
    check([_pageControl currentPage] == 1);
    check(_events == 0);
    CGSize fit = [_pageControl sizeForNumberOfPages:5];
    check(fit.width == 80 && fit.height == 7);
}
- (void)pageChanged:(UIPageControl *)sender {
    check(sender == _pageControl);
    NSInteger page = [sender currentPage];
    check(page >= 0 && page < 5);
    check(page == [_pageControl currentPage]);
    _events++;
    [_pageLabel setText:[NSString stringWithFormat:@"Page: %ld Events: %ld",
                                                    (long)page,
                                                    (long)_events]];
}
@end

@interface GatePageControlAppDelegate : NSObject {
    UIWindow *_window;
    GatePageControlViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GatePageControlAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GatePageControlViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GatePageControlAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
