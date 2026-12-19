// App-gate fixture: Gesture. UIGestureRecognizer, the
// touch surface every real app attaches to its views. A
// card takes single tap (deferred behind double tap via
// requireGestureRecognizerToFail) and double tap (toggles
// the card blue/green); a pad takes pan translation; a
// strip takes swipe right/left. Toggle disables and
// re-enables the tap recognizers; Detach/Attach remove
// and re-add the pan recognizer. Guest side checks
// subclass defaults through initWithTarget:action: (taps
// required, press duration, swipe direction, pinch scale),
// attach/detach/reparent identity, failure-requirement
// queries, name/delegate round-trips, add/removeTarget,
// and sender/state in every handler; the host checks the
// exact labels plus the card pixel.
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

@interface GateGestureViewController : UIViewController {
    UIView *_card;
    UIView *_panPad;
    UIView *_swipeStrip;
    UITapGestureRecognizer *_single;
    UITapGestureRecognizer *_doubleTap;
    UIPanGestureRecognizer *_pan;
    UILabel *_tapsLabel;
    UILabel *_panLabel;
    UILabel *_swipeLabel;
    UILabel *_stateLabel;
    NSInteger _singleCount;
    NSInteger _doubleCount;
    NSInteger _extraCount;
    BOOL _zoomed;
}
- (void)singleFired:(UITapGestureRecognizer *)recognizer;
- (void)doubleFired:(UITapGestureRecognizer *)recognizer;
- (void)extraFired:(UITapGestureRecognizer *)recognizer;
- (void)panFired:(UIPanGestureRecognizer *)recognizer;
- (void)swipeRight:(UISwipeGestureRecognizer *)recognizer;
- (void)swipeLeft:(UISwipeGestureRecognizer *)recognizer;
- (void)toggleTapped:(UIButton *)sender;
- (void)detachTapped:(UIButton *)sender;
- (void)attachTapped:(UIButton *)sender;
- (void)updateLabels;
@end

@implementation GateGestureViewController
- (void)updateLabels {
    [_tapsLabel setText:[NSString stringWithFormat:
        @"Taps S:%ld D:%ld", (long)_singleCount, (long)_doubleCount]];
    [_stateLabel setText:[NSString stringWithFormat:
        @"Gesture F:%ld@%ld On:%ld PanOn:%ld",
        (long)g_failures, (long)g_first_fail,
        (long)([_single isEnabled] ? 1 : 0),
        (long)([_pan view] == _panPad ? 1 : 0)]];
}
- (UIButton *)buttonWithTitle:(NSString *)title x:(double)x
                       action:(SEL)action inView:(UIView *)view {
    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(x, 620, 100, 50)];
    [button setTitle:title forState:UIControlStateNormal];
    [button addTarget:self action:action
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:button];
    return button;
}
- (UILabel *)labelAtY:(double)y inView:(UIView *)view {
    UILabel *label = [[UILabel alloc]
        initWithFrame:CGRectMake(20, y, 350, 30)];
    [label setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:label];
    return label;
}
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 50, 350, 40)];
    [title setText:@"Gesture"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _card = [[UIView alloc] initWithFrame:CGRectMake(20, 110, 350, 170)];
    [_card setBackgroundColor:[UIColor blueColor]];
    [view addSubview:_card];
    _tapsLabel = [self labelAtY:290 inView:view];

    _panPad = [[UIView alloc] initWithFrame:CGRectMake(20, 330, 350, 110)];
    [_panPad setBackgroundColor:[UIColor colorWithRed:0.95 green:0.9
                                                 blue:1 alpha:1]];
    [view addSubview:_panPad];
    _panLabel = [self labelAtY:450 inView:view];
    [_panLabel setText:@"Pan: 0,0"];

    _swipeStrip = [[UIView alloc] initWithFrame:CGRectMake(20, 490, 350, 70)];
    [_swipeStrip setBackgroundColor:[UIColor colorWithRed:0.85 green:1
                                                      blue:0.95 alpha:1]];
    [view addSubview:_swipeStrip];
    _swipeLabel = [self labelAtY:570 inView:view];
    [_swipeLabel setText:@"Swipe: none"];
    _stateLabel = [self labelAtY:690 inView:view];

    // Subclass defaults arrive through initWithTarget:action:.
    _single = [[UITapGestureRecognizer alloc]
        initWithTarget:self action:@selector(singleFired:)];
    check([_single numberOfTapsRequired] == 1);
    check([_single numberOfTouchesRequired] == 1);
    check([_single isEnabled]);
    check([_single state] == UIGestureRecognizerStatePossible);
    check([_single view] == nil);
    check([_single cancelsTouchesInView]);
    check(![_single delaysTouchesBegan]);
    check([_single delaysTouchesEnded]);
    check([_single name] == nil);
    check([_single delegate] == nil);
    check([_single numberOfTouches] == 0);
    [_single setName:@"card-single"];
    check([[_single name] isEqualToString:@"card-single"]);
    [_single setDelegate:self];
    check([_single delegate] == self);
    [_single setDelegate:nil];
    check([_single delegate] == nil);

    _doubleTap = [[UITapGestureRecognizer alloc]
        initWithTarget:self action:@selector(doubleFired:)];
    [_doubleTap setNumberOfTapsRequired:2];
    check([_doubleTap numberOfTapsRequired] == 2);
    [_single requireGestureRecognizerToFail:_doubleTap];
    check([_single shouldRequireFailureOfGestureRecognizer:_doubleTap]);
    check([_doubleTap shouldBeRequiredToFailByGestureRecognizer:_single]);
    check(![_doubleTap shouldRequireFailureOfGestureRecognizer:_single]);
    check([_single canPreventGestureRecognizer:_doubleTap]);
    check([_single canBePreventedByGestureRecognizer:_doubleTap]);

    // An extra target added then removed must never fire.
    [_doubleTap addTarget:self action:@selector(extraFired:)];
    [_doubleTap removeTarget:self action:@selector(extraFired:)];

    [_card addGestureRecognizer:_single];
    [_card addGestureRecognizer:_doubleTap];
    check([_single view] == _card);
    check([[_card gestureRecognizers] count] == 2);
    check([[_card gestureRecognizers] containsObject:_single]);
    // Adding the same recognizer again does not duplicate it.
    [_card addGestureRecognizer:_single];
    check([[_card gestureRecognizers] count] == 2);
    // Adding it to another view detaches it from the card.
    UIView *spare = [[UIView alloc] initWithFrame:CGRectMake(0, 0, 10, 10)];
    [spare addGestureRecognizer:_single];
    check([_single view] == spare);
    check([[_card gestureRecognizers] count] == 1);
    check([[spare gestureRecognizers] count] == 1);
    [_card addGestureRecognizer:_single];
    check([_single view] == _card);
    check([[_card gestureRecognizers] count] == 2);
    check([[spare gestureRecognizers] count] == 0);

    _pan = [[UIPanGestureRecognizer alloc]
        initWithTarget:self action:@selector(panFired:)];
    check([_pan minimumNumberOfTouches] == 1);
    check([_pan maximumNumberOfTouches] == 0);
    CGPoint translation = [_pan translationInView:_panPad];
    check(translation.x == 0 && translation.y == 0);
    [_panPad addGestureRecognizer:_pan];
    check([_pan view] == _panPad);
    check([[_panPad gestureRecognizers] count] == 1);

    UISwipeGestureRecognizer *swipeRight = [[UISwipeGestureRecognizer alloc]
        initWithTarget:self action:@selector(swipeRight:)];
    check([swipeRight direction] == UISwipeGestureRecognizerDirectionRight);
    check([swipeRight numberOfTouchesRequired] == 1);
    UISwipeGestureRecognizer *swipeLeft = [[UISwipeGestureRecognizer alloc]
        initWithTarget:self action:@selector(swipeLeft:)];
    [swipeLeft setDirection:UISwipeGestureRecognizerDirectionLeft];
    check([swipeLeft direction] == UISwipeGestureRecognizerDirectionLeft);
    [_swipeStrip addGestureRecognizer:swipeRight];
    [_swipeStrip addGestureRecognizer:swipeLeft];
    check([[_swipeStrip gestureRecognizers] count] == 2);

    // Defaults of the remaining family, not attached.
    UILongPressGestureRecognizer *press =
        [[UILongPressGestureRecognizer alloc]
            initWithTarget:self action:@selector(extraFired:)];
    check([press minimumPressDuration] == 0.5);
    check([press numberOfTouchesRequired] == 1);
    check([press allowableMovement] == 10);
    [press setMinimumPressDuration:0.25];
    check([press minimumPressDuration] == 0.25);
    UIPinchGestureRecognizer *pinch = [[UIPinchGestureRecognizer alloc]
        initWithTarget:self action:@selector(extraFired:)];
    check([pinch scale] == 1);
    UIRotationGestureRecognizer *rotation =
        [[UIRotationGestureRecognizer alloc]
            initWithTarget:self action:@selector(extraFired:)];
    check([rotation rotation] == 0);
    UIScreenEdgePanGestureRecognizer *edge =
        [[UIScreenEdgePanGestureRecognizer alloc]
            initWithTarget:self action:@selector(extraFired:)];
    check([edge edges] == UIRectEdgeNone);
    check([edge minimumNumberOfTouches] == 1);
    [edge setEdges:UIRectEdgeLeft];
    check([edge edges] == UIRectEdgeLeft);

    [self buttonWithTitle:@"Toggle" x:20
        action:@selector(toggleTapped:) inView:view];
    [self buttonWithTitle:@"Detach" x:140
        action:@selector(detachTapped:) inView:view];
    [self buttonWithTitle:@"Attach" x:260
        action:@selector(attachTapped:) inView:view];
    [self updateLabels];
}
- (void)singleFired:(UITapGestureRecognizer *)recognizer {
    check(recognizer == _single);
    check([recognizer state] == UIGestureRecognizerStateEnded);
    check([recognizer view] == _card);
    CGPoint inCard = [recognizer locationInView:_card];
    CGPoint inNil = [recognizer locationInView:nil];
    check(inCard.x == inNil.x && inCard.y == inNil.y);
    _singleCount++;
    [self updateLabels];
}
- (void)doubleFired:(UITapGestureRecognizer *)recognizer {
    check(recognizer == _doubleTap);
    check([recognizer state] == UIGestureRecognizerStateEnded);
    check(_extraCount == 0);
    _doubleCount++;
    _zoomed = !_zoomed;
    [_card setBackgroundColor:_zoomed ? [UIColor greenColor]
                                      : [UIColor blueColor]];
    [self updateLabels];
}
- (void)extraFired:(UITapGestureRecognizer *)recognizer {
    _extraCount++;
    check(NO);
    [self updateLabels];
}
- (void)panFired:(UIPanGestureRecognizer *)recognizer {
    check(recognizer == _pan);
    CGPoint translation = [recognizer translationInView:_panPad];
    [_panLabel setText:[NSString stringWithFormat:@"Pan: %ld,%ld",
        (long)translation.x, (long)translation.y]];
    [self updateLabels];
}
- (void)swipeRight:(UISwipeGestureRecognizer *)recognizer {
    check([recognizer direction] ==
          UISwipeGestureRecognizerDirectionRight);
    check([recognizer state] == UIGestureRecognizerStateEnded);
    [_swipeLabel setText:@"Swipe: right"];
    [self updateLabels];
}
- (void)swipeLeft:(UISwipeGestureRecognizer *)recognizer {
    check([recognizer direction] ==
          UISwipeGestureRecognizerDirectionLeft);
    check([recognizer state] == UIGestureRecognizerStateEnded);
    [_swipeLabel setText:@"Swipe: left"];
    [self updateLabels];
}
- (void)toggleTapped:(UIButton *)sender {
    BOOL enabled = ![_single isEnabled];
    [_single setEnabled:enabled];
    [_doubleTap setEnabled:enabled];
    check([_single isEnabled] == enabled);
    check([_doubleTap isEnabled] == enabled);
    [self updateLabels];
}
- (void)detachTapped:(UIButton *)sender {
    [_panPad removeGestureRecognizer:_pan];
    check([_pan view] == nil);
    check([[_panPad gestureRecognizers] count] == 0);
    [self updateLabels];
}
- (void)attachTapped:(UIButton *)sender {
    [_panPad addGestureRecognizer:_pan];
    check([_pan view] == _panPad);
    check([[_panPad gestureRecognizers] count] == 1);
    [self updateLabels];
}
@end

@interface GateGestureAppDelegate : NSObject {
    UIWindow *_window;
    GateGestureViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateGestureAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateGestureViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateGestureAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
