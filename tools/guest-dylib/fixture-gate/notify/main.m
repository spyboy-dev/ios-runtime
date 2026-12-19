// App-gate fixture: Notify. The NSNotificationCenter
// shape nearly every real utility app uses to decouple
// screens: a selector observer for one name, a second
// selector observer filtered to one sender object, a
// wildcard observer (nil name), a block observer whose
// token is kept for removal, and a self-removing
// one-shot observer. Post delivers to all matching
// registrations with the userInfo payload, Other posts
// from a different sender so the filtered observer stays
// silent, Once proves remove-inside-handler, Remove
// drops the name registrations plus the block token so
// only the wildcard still fires. Guest side also checks
// the defaultCenter singleton, an independent center's
// isolation, duplicate registration delivery, token
// removal, and NSNotification getters; the host checks
// the exact label plus swatch pixels (red idle, green
// own-sender post, blue other-sender post).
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

@interface GateNotifyViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_postButton;
    UIButton *_otherButton;
    UIButton *_onceButton;
    UIButton *_removeButton;
    id _sender;
    id _other;
    id _blockToken;
    NSInteger _posts;
    NSInteger _sel;
    NSInteger _filtered;
    NSInteger _wild;
    NSInteger _block;
    NSInteger _once;
    NSInteger _dup;
    NSInteger _indCount;
    NSInteger _last;
}
- (void)postTapped:(UIButton *)sender;
- (void)otherTapped:(UIButton *)sender;
- (void)onceTapped:(UIButton *)sender;
- (void)removeTapped:(UIButton *)sender;
- (void)updateLabel;
@end

@implementation GateNotifyViewController
- (void)updateLabel {
    [_stateLabel setText:[NSString stringWithFormat:
        @"Sel:%ld Fil:%ld Wild:%ld Block:%ld Once:%ld Last:%ld F:%ld@%ld",
        (long)_sel, (long)_filtered, (long)_wild, (long)_block,
        (long)_once, (long)_last,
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
- (void)ping:(NSNotification *)note {
    check([[note name] isEqualToString:@"GatePing"]);
    check([note object] == _sender || [note object] == _other);
    _sel++;
    _last = [[[note userInfo] objectForKey:@"count"] integerValue];
    [_swatch setBackgroundColor:
        [note object] == _sender ? [UIColor greenColor]
                                 : [UIColor blueColor]];
    [self updateLabel];
}
- (void)filtered:(NSNotification *)note {
    check([[note name] isEqualToString:@"GatePing"]);
    check([note object] == _sender);
    _filtered++;
    [self updateLabel];
}
- (void)wild:(NSNotification *)note {
    check([note name] != nil);
    _wild++;
    [self updateLabel];
}
- (void)once:(NSNotification *)note {
    check([[note name] isEqualToString:@"GateOnce"]);
    _once++;
    [[NSNotificationCenter defaultCenter] removeObserver:self
                                                    name:@"GateOnce"
                                                  object:nil];
    [self updateLabel];
}
- (void)dup:(NSNotification *)note {
    check([[note name] isEqualToString:@"GateDup"]);
    _dup++;
}
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Notify"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _swatch = [[UIView alloc] initWithFrame:CGRectMake(20, 180, 350, 120)];
    [_swatch setBackgroundColor:[UIColor redColor]];
    [view addSubview:_swatch];

    _stateLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 330, 350, 40)];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];

    _sender = [[NSObject alloc] init];
    _other = [[NSObject alloc] init];

    NSNotificationCenter *center = [NSNotificationCenter defaultCenter];
    check(center != nil);
    check(center == [NSNotificationCenter defaultCenter]);

    // NSNotification getters, identity preserved.
    NSDictionary *info = [NSDictionary dictionaryWithObject:
        [NSNumber numberWithInteger:7] forKey:@"count"];
    NSNotification *note = [NSNotification
        notificationWithName:@"GatePing" object:_sender userInfo:info];
    check([[note name] isEqualToString:@"GatePing"]);
    check([note object] == _sender);
    check([note userInfo] == info);
    check([[[note userInfo] objectForKey:@"count"] integerValue] == 7);
    NSNotification *bare = [NSNotification
        notificationWithName:@"GateBare" object:nil];
    check([[bare name] isEqualToString:@"GateBare"]);
    check([bare object] == nil);
    check([bare userInfo] == nil);

    // Independent center: isolation from the default
    // center, block token removal, duplicate selector
    // registrations delivering once each.
    NSNotificationCenter *ind = [[NSNotificationCenter alloc] init];
    check(ind != nil && ind != center);
    id indToken = [ind addObserverForName:@"GatePing" object:nil
                                    queue:nil
                               usingBlock:^(NSNotification *n) {
        check([[n name] isEqualToString:@"GatePing"]);
        _indCount++;
    }];
    check(indToken != nil);
    [ind postNotificationName:@"GatePing" object:_sender];
    check(_indCount == 1);
    check(_sel == 0 && _wild == 0);
    [ind removeObserver:indToken];
    [ind postNotificationName:@"GatePing" object:_sender];
    check(_indCount == 1);
    [ind addObserver:self selector:@selector(dup:)
                name:@"GateDup" object:nil];
    [ind addObserver:self selector:@selector(dup:)
                name:@"GateDup" object:nil];
    [ind postNotificationName:@"GateDup" object:nil];
    check(_dup == 2);
    [ind removeObserver:self name:@"GateDup" object:nil];
    [ind postNotificationName:@"GateDup" object:nil];
    check(_dup == 2);
    [ind removeObserver:self];
    [ind postNotificationName:@"GateDup" object:nil];
    check(_dup == 2);

    // Default-center registrations the buttons drive.
    [center addObserver:self selector:@selector(ping:)
                   name:@"GatePing" object:nil];
    [center addObserver:self selector:@selector(filtered:)
                   name:@"GatePing" object:_sender];
    [center addObserver:self selector:@selector(wild:)
                   name:nil object:nil];
    [center addObserver:self selector:@selector(once:)
                   name:@"GateOnce" object:nil];
    _blockToken = [center addObserverForName:@"GatePing" object:nil
                                       queue:nil
                                  usingBlock:^(NSNotification *n) {
        check([[n name] isEqualToString:@"GatePing"]);
        check([n object] == _sender || [n object] == _other);
        check([[n userInfo] objectForKey:@"count"] != nil);
        _block++;
        [self updateLabel];
    }];
    check(_blockToken != nil);

    _postButton = [self buttonWithTitle:@"Post" x:20
                                 action:@selector(postTapped:) inView:view];
    _otherButton = [self buttonWithTitle:@"Other" x:110
                                  action:@selector(otherTapped:) inView:view];
    _onceButton = [self buttonWithTitle:@"Once" x:200
                                 action:@selector(onceTapped:) inView:view];
    _removeButton = [self buttonWithTitle:@"Remove" x:290
                                   action:@selector(removeTapped:) inView:view];
    [self updateLabel];
}
- (void)postTapped:(UIButton *)sender {
    check(sender == _postButton);
    _posts++;
    [[NSNotificationCenter defaultCenter]
        postNotificationName:@"GatePing" object:_sender
                    userInfo:[NSDictionary dictionaryWithObject:
                        [NSNumber numberWithInteger:_posts]
                        forKey:@"count"]];
    [self updateLabel];
}
- (void)otherTapped:(UIButton *)sender {
    check(sender == _otherButton);
    [[NSNotificationCenter defaultCenter]
        postNotificationName:@"GatePing" object:_other
                    userInfo:[NSDictionary dictionaryWithObject:
                        [NSNumber numberWithInteger:99]
                        forKey:@"count"]];
    [self updateLabel];
}
- (void)onceTapped:(UIButton *)sender {
    check(sender == _onceButton);
    [[NSNotificationCenter defaultCenter]
        postNotificationName:@"GateOnce" object:nil];
    [self updateLabel];
}
- (void)removeTapped:(UIButton *)sender {
    check(sender == _removeButton);
    NSNotificationCenter *center = [NSNotificationCenter defaultCenter];
    [center removeObserver:self name:@"GatePing" object:nil];
    [center removeObserver:_blockToken];
    [self updateLabel];
}
@end

@interface GateNotifyAppDelegate : NSObject {
    UIWindow *_window;
    GateNotifyViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateNotifyAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateNotifyViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateNotifyAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
