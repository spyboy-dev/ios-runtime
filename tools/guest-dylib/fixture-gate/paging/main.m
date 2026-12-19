// App-gate fixture: Paging. The UIScrollView shape real
// onboarding/gallery apps build: a pagingEnabled horizontal
// scroll view with three full-width pages (red, green,
// blue) whose delegate derives the current page from
// scrollViewDidScroll: and counts
// scrollViewDidEndScrollingAnimation: after animated
// page turns, plus a zoom scroll view whose delegate
// supplies viewForZoomingInScrollView:, counts
// scrollViewDidZoom:, and can veto zooming by returning
// nil. Zoom toggles 1x -> 2x via setZoomScale: and back
// via zoomToRect:animated: on the full content rect.
// Guest side checks defaults, getters, offset/zoom
// clamping, contentInset clamp bounds,
// scrollRectToVisible:, and sender identity in every
// delegate callback; the host checks the exact label
// plus page/zoom pixels.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
#define check(condition) do { \
    if (!(condition)) { \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

@interface GatePagingViewController : UIViewController {
    UIScrollView *_paging;
    UIScrollView *_zoom;
    UIView *_zoomContent;
    UILabel *_stateLabel;
    UIButton *_nextButton;
    UIButton *_prevButton;
    UIButton *_zoomButton;
    UIButton *_vetoButton;
    NSInteger _didScroll;
    NSInteger _endAnim;
    NSInteger _didZoom;
    BOOL _veto;
}
- (void)nextTapped:(UIButton *)sender;
- (void)prevTapped:(UIButton *)sender;
- (void)zoomTapped:(UIButton *)sender;
- (void)vetoTapped:(UIButton *)sender;
- (void)updateLabel;
@end

@implementation GatePagingViewController
- (void)updateLabel {
    NSInteger page = (NSInteger)([_paging contentOffset].x / 350.0 + 0.5);
    [_stateLabel setText:[NSString stringWithFormat:
        @"Page: %ld Zoom: %.1f D:%ld E:%ld Z:%ld V:%ld F:%ld@%ld",
        (long)page, [_zoom zoomScale], (long)_didScroll,
        (long)_endAnim, (long)_didZoom, _veto ? 1L : 0L,
        (long)g_failures, (long)g_first_fail]];
}
- (UIButton *)buttonWithTitle:(NSString *)title x:(double)x
                       action:(SEL)action inView:(UIView *)view {
    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(x, 550, 80, 50)];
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

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Paging"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _paging = [[UIScrollView alloc] initWithFrame:CGRectMake(20, 110, 350, 200)];
    check(![_paging isPagingEnabled]);
    check([_paging isScrollEnabled]);
    check([_paging bounces]);
    check(![_paging alwaysBounceVertical]);
    check(![_paging alwaysBounceHorizontal]);
    check([_paging showsVerticalScrollIndicator]);
    check([_paging showsHorizontalScrollIndicator]);
    check([_paging decelerationRate] > 0.997 &&
          [_paging decelerationRate] < 0.999);
    check([_paging minimumZoomScale] == 1);
    check([_paging maximumZoomScale] == 1);
    check([_paging zoomScale] == 1);
    check([_paging bouncesZoom]);
    check([_paging delaysContentTouches]);
    check([_paging canCancelContentTouches]);
    check(![_paging isDirectionalLockEnabled]);
    check([_paging scrollsToTop]);
    check(![_paging isDragging]);
    check(![_paging isTracking]);
    check(![_paging isDecelerating]);
    check(![_paging isZooming]);
    check([_paging contentOffset].x == 0 &&
          [_paging contentOffset].y == 0);
    check([_paging contentInset].top == 0 &&
          [_paging contentInset].left == 0 &&
          [_paging contentInset].bottom == 0 &&
          [_paging contentInset].right == 0);
    [_paging setPagingEnabled:YES];
    check([_paging isPagingEnabled]);
    [_paging setShowsHorizontalScrollIndicator:NO];
    check(![_paging showsHorizontalScrollIndicator]);
    [_paging setContentSize:CGSizeMake(1050, 200)];
    check([_paging contentSize].width == 1050 &&
          [_paging contentSize].height == 200);
    NSArray *colors = [NSArray arrayWithObjects:
        [UIColor redColor], [UIColor greenColor],
        [UIColor blueColor], nil];
    for (NSUInteger i = 0; i < 3; i++) {
        UIView *page = [[UIView alloc]
            initWithFrame:CGRectMake(i * 350, 0, 350, 200)];
        [page setBackgroundColor:[colors objectAtIndex:i]];
        [_paging addSubview:page];
        check([page superview] == _paging);
    }
    check([[_paging subviews] count] == 3);
    [_paging setDelegate:self];
    check([_paging delegate] == self);
    [view addSubview:_paging];

    _zoom = [[UIScrollView alloc] initWithFrame:CGRectMake(20, 330, 350, 200)];
    [_zoom setMinimumZoomScale:0.5];
    [_zoom setMaximumZoomScale:3];
    check([_zoom minimumZoomScale] == 0.5);
    check([_zoom maximumZoomScale] == 3);
    [_zoom setContentSize:CGSizeMake(350, 200)];
    _zoomContent = [[UIView alloc] initWithFrame:CGRectMake(0, 0, 350, 200)];
    [_zoomContent setBackgroundColor:[UIColor whiteColor]];
    UIView *red = [[UIView alloc] initWithFrame:CGRectMake(0, 0, 100, 100)];
    [red setBackgroundColor:[UIColor redColor]];
    [_zoomContent addSubview:red];
    [_zoom addSubview:_zoomContent];
    check([_zoomContent superview] == _zoom);
    [_zoom setDelegate:self];
    check([_zoom delegate] == self);
    check([self viewForZoomingInScrollView:_zoom] == _zoomContent);
    check([self viewForZoomingInScrollView:_paging] == nil);
    [view addSubview:_zoom];

    _nextButton = [self buttonWithTitle:@"Next" x:20
        action:@selector(nextTapped:) inView:view];
    _prevButton = [self buttonWithTitle:@"Prev" x:110
        action:@selector(prevTapped:) inView:view];
    _zoomButton = [self buttonWithTitle:@"Zoom" x:200
        action:@selector(zoomTapped:) inView:view];
    _vetoButton = [self buttonWithTitle:@"Veto" x:290
        action:@selector(vetoTapped:) inView:view];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 620, 350, 30)];
    [_stateLabel setFont:[UIFont systemFontOfSize:16]];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];
    [self updateLabel];
}
- (void)nextTapped:(UIButton *)sender {
    check(sender == _nextButton);
    CGFloat x = [_paging contentOffset].x + 350;
    [_paging setContentOffset:CGPointMake(x, 0) animated:YES];
    check([_paging contentOffset].x == x);
    [self updateLabel];
}
- (void)prevTapped:(UIButton *)sender {
    check(sender == _prevButton);
    CGFloat x = [_paging contentOffset].x - 350;
    [_paging setContentOffset:CGPointMake(x, 0) animated:YES];
    check([_paging contentOffset].x == x);
    // Clamping, inset bounds, scrollRectToVisible:, and
    // zoom-range clamping on a scratch scroll view with
    // no delegate, so the counted callbacks stay exact.
    UIScrollView *scratch = [[UIScrollView alloc]
        initWithFrame:CGRectMake(0, 0, 100, 100)];
    [scratch setContentSize:CGSizeMake(300, 300)];
    [scratch setContentOffset:CGPointMake(999, 999)];
    check([scratch contentOffset].x == 200 &&
          [scratch contentOffset].y == 200);
    [scratch setContentOffset:CGPointMake(-50, -50)];
    check([scratch contentOffset].x == 0 &&
          [scratch contentOffset].y == 0);
    [scratch setContentInset:UIEdgeInsetsMake(10, 20, 30, 40)];
    check([scratch contentInset].top == 10 &&
          [scratch contentInset].left == 20 &&
          [scratch contentInset].bottom == 30 &&
          [scratch contentInset].right == 40);
    [scratch setContentOffset:CGPointMake(-999, -999)];
    check([scratch contentOffset].x == -20 &&
          [scratch contentOffset].y == -10);
    [scratch setContentOffset:CGPointMake(999, 999)];
    check([scratch contentOffset].x == 240 &&
          [scratch contentOffset].y == 230);
    [scratch setContentInset:UIEdgeInsetsMake(0, 0, 0, 0)];
    [scratch setContentOffset:CGPointMake(0, 0)];
    [scratch scrollRectToVisible:CGRectMake(250, 250, 50, 50)
                        animated:NO];
    check([scratch contentOffset].x == 200 &&
          [scratch contentOffset].y == 200);
    [scratch scrollRectToVisible:CGRectMake(0, 0, 50, 50)
                        animated:NO];
    check([scratch contentOffset].x == 0 &&
          [scratch contentOffset].y == 0);
    [scratch setMinimumZoomScale:0.5];
    [scratch setMaximumZoomScale:3];
    [scratch setZoomScale:10];
    check([scratch zoomScale] == 3);
    [scratch setZoomScale:0.1];
    check([scratch zoomScale] == 0.5);
    [self updateLabel];
}
- (void)zoomTapped:(UIButton *)sender {
    check(sender == _zoomButton);
    if (_veto) {
        [_zoom setZoomScale:3 animated:NO];
        check([_zoom zoomScale] == 2);
    } else if ([_zoom zoomScale] == 1) {
        [_zoom setZoomScale:2 animated:NO];
        check([_zoom zoomScale] == 2);
    } else {
        [_zoom zoomToRect:CGRectMake(0, 0, 350, 200) animated:NO];
        check([_zoom zoomScale] == 1);
        check([_zoom contentOffset].x == 0 &&
              [_zoom contentOffset].y == 0);
    }
    [self updateLabel];
}
- (void)vetoTapped:(UIButton *)sender {
    check(sender == _vetoButton);
    _veto = !_veto;
    [self updateLabel];
}
// --- UIScrollViewDelegate ---
- (void)scrollViewDidScroll:(UIScrollView *)scrollView {
    check(scrollView == _paging || scrollView == _zoom);
    if (scrollView == _paging) {
        _didScroll++;
    }
    [self updateLabel];
}
- (void)scrollViewDidEndScrollingAnimation:(UIScrollView *)scrollView {
    check(scrollView == _paging);
    _endAnim++;
    [self updateLabel];
}
- (UIView *)viewForZoomingInScrollView:(UIScrollView *)scrollView {
    if (scrollView != _zoom || _veto) {
        return nil;
    }
    return _zoomContent;
}
- (void)scrollViewDidZoom:(UIScrollView *)scrollView {
    check(scrollView == _zoom);
    _didZoom++;
    [self updateLabel];
}
@end

@interface GatePagingAppDelegate : NSObject {
    UIWindow *_window;
    GatePagingViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GatePagingAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GatePagingViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GatePagingAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
