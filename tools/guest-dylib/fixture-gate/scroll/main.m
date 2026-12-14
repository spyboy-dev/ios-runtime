// App-gate fixture: Scroll. Scroll view with image views
// and labels down a tall content area; programmatic
// scroll to the bottom and back.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateScrollViewController : UIViewController {
    UIScrollView *_scroll;
    UILabel *_offsetLabel;
}
- (void)scrollDown:(UIButton *)sender;
@end

@implementation GateScrollViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Gallery"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _scroll = [[UIScrollView alloc] initWithFrame:CGRectMake(0, 110, 390, 500)];
    [_scroll setContentSize:CGSizeMake(390, 1600)];
    [_scroll setShowsVerticalScrollIndicator:YES];
    [view addSubview:_scroll];

    NSInteger i;
    for (i = 0; i < 10; i++) {
        CGFloat y = 10 + i * 160;
        UIView *card = [[UIView alloc] initWithFrame:CGRectMake(20, y, 350, 140)];
        CGFloat hue = (CGFloat)i / 10.0;
        [card setBackgroundColor:[UIColor colorWithRed:hue
                                                 green:1.0 - hue
                                                  blue:0.6
                                                 alpha:1.0]];
        [_scroll addSubview:card];

        UILabel *label = [[UILabel alloc] initWithFrame:CGRectMake(20, y + 50, 350, 36)];
        [label setText:[NSString stringWithFormat:@"Item %ld", (long)i]];
        [label setFont:[UIFont boldSystemFontOfSize:22]];
        [label setTextAlignment:NSTextAlignmentCenter];
        [label setTextColor:[UIColor whiteColor]];
        [_scroll addSubview:label];
    }

    UIButton *down = [UIButton buttonWithType:UIButtonTypeSystem];
    [down setFrame:CGRectMake(95, 630, 200, 50)];
    [down setTitle:@"Scroll Down" forState:UIControlStateNormal];
    [down setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [down setBackgroundColor:[UIColor systemBlueColor]];
    [down addTarget:self action:@selector(scrollDown:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:down];

    _offsetLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 700, 350, 30)];
    [_offsetLabel setText:@"Offset: 0"];
    [_offsetLabel setFont:[UIFont systemFontOfSize:16]];
    [_offsetLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_offsetLabel];

    check([_scroll contentSize].height == 1600);
}
- (void)scrollDown:(UIButton *)sender {
    [_scroll setContentOffset:CGPointMake(0, 1100) animated:YES];
    CGPoint offset = [_scroll contentOffset];
    check(offset.y == 1100);
    [_offsetLabel setText:[NSString stringWithFormat:@"Offset: %ld", (long)offset.y]];
}
@end

@interface GateScrollAppDelegate : NSObject {
    UIWindow *_window;
    GateScrollViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateScrollAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateScrollViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateScrollAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
