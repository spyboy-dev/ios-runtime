// App-gate fixture: Notify. The NSNotificationCenter shape
// nearly every real utility app uses for decoupled events:
// defaultCenter singleton, selector observer filtered by
// name and object, wildcard (nil name) observer, object
// mismatch stays silent, userInfo payload round-trips,
// NSNotification name/object/userInfo accessors, block
// observer with token removal, duplicate registration
// delivers twice, removeObserver:name:object: is
// selective, a private center is isolated from the default
// center, postNotification: with a built notification.
// Post button posts again, Remove drops the selector
// observer and proves later posts stay silent. Host side
// checks the exact label plus swatch pixels (red fresh,
// green after Post, blue after Remove). Delivery is
// synchronous on the posting thread, counts are exact.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSNotification : NSObject
+ (NSNotification *)notificationWithName:(NSString *)name
                                  object:(id)object
                                userInfo:(NSDictionary *)userInfo;
- (NSString *)name;
- (id)object;
- (NSDictionary *)userInfo;
@end

@interface NSNotificationCenter : NSObject
+ (NSNotificationCenter *)defaultCenter;
- (void)addObserver:(id)observer
           selector:(SEL)selector
               name:(NSString *)name
             object:(id)object;
- (id)addObserverForName:(NSString *)name
                  object:(id)object
                   queue:(id)queue
              usingBlock:(void (^)(NSNotification *note))block;
- (void)removeObserver:(id)observer;
- (void)removeObserver:(id)observer
                  name:(NSString *)name
                object:(id)object;
- (void)postNotification:(NSNotification *)notification;
- (void)postNotificationName:(NSString *)name object:(id)object;
- (void)postNotificationName:(NSString *)name
                      object:(id)object
                    userInfo:(NSDictionary *)userInfo;
@end

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_blocks = 0;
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
    UIButton *_removeButton;
    NSInteger _hits;
    NSInteger _wild;
    NSInteger _other;
    id _sender;
    id _token;
}
- (void)gateNote:(NSNotification *)note;
- (void)wildNote:(NSNotification *)note;
- (void)otherNote:(NSNotification *)note;
- (void)postTapped:(UIButton *)sender;
- (void)removeTapped:(UIButton *)sender;
- (void)updateLabel;
@end

@implementation GateNotifyViewController
- (void)updateLabel {
    [_stateLabel setText:[NSString stringWithFormat:
        @"Hits:%ld Wild:%ld Blocks:%ld Other:%ld F:%ld@%ld",
        (long)_hits, (long)_wild, (long)g_blocks, (long)_other,
        (long)g_failures, (long)g_first_fail]];
}
- (void)gateNote:(NSNotification *)note {
    check([[note name] isEqualToString:@"GateNote"]);
    check([note object] == _sender);
    check([[[note userInfo] objectForKey:@"n"] integerValue] == 7);
    _hits++;
}
- (void)wildNote:(NSNotification *)note {
    check(note != nil);
    _wild++;
}
- (void)otherNote:(NSNotification *)note {
    _other++;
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

    NSNotificationCenter *center = [NSNotificationCenter defaultCenter];
    check(center != nil);
    check(center == [NSNotificationCenter defaultCenter]);
    _sender = [[NSObject alloc] init];
    NSDictionary *info = [NSDictionary dictionaryWithObject:
        [NSNumber numberWithInteger:7] forKey:@"n"];

    // Selector observer filtered by name and object, plus a
    // wildcard observer and an observer for another name.
    [center addObserver:self selector:@selector(gateNote:)
                   name:@"GateNote" object:_sender];
    [center addObserver:self selector:@selector(wildNote:)
                   name:nil object:nil];
    [center addObserver:self selector:@selector(otherNote:)
                   name:@"OtherNote" object:nil];

    // Matching post: filtered and wildcard fire, other silent.
    [center postNotificationName:@"GateNote" object:_sender
                        userInfo:info];
    check(_hits == 1);
    check(_wild == 1);
    check(_other == 0);

    // Object mismatch: filtered observer silent, wildcard fires.
    [center postNotificationName:@"GateNote" object:self
                        userInfo:info];
    check(_hits == 1);
    check(_wild == 2);

    // Other name: only its observer and the wildcard fire.
    [center postNotificationName:@"OtherNote" object:nil];
    check(_other == 1);
    check(_wild == 3);
    check(_hits == 1);

    // Block observer: token returned, fires, token removal
    // stops it while selector observers keep firing.
    _token = [center addObserverForName:@"GateNote" object:nil
                                  queue:nil
                             usingBlock:^(NSNotification *note) {
                                 check([[note name]
                                     isEqualToString:@"GateNote"]);
                                 g_blocks++;
                             }];
    check(_token != nil);
    [center postNotificationName:@"GateNote" object:_sender
                        userInfo:info];
    check(g_blocks == 1);
    check(_hits == 2);
    check(_wild == 4);
    [center removeObserver:_token];
    [center postNotificationName:@"GateNote" object:_sender
                        userInfo:info];
    check(g_blocks == 1);
    check(_hits == 3);
    check(_wild == 5);

    // Duplicate registration delivers twice; selective
    // removal by name drops both copies, wildcard stays.
    [center addObserver:self selector:@selector(otherNote:)
                   name:@"DupNote" object:nil];
    [center addObserver:self selector:@selector(otherNote:)
                   name:@"DupNote" object:nil];
    [center postNotificationName:@"DupNote" object:nil];
    check(_other == 3);
    check(_wild == 6);
    [center removeObserver:self name:@"DupNote" object:nil];
    [center postNotificationName:@"DupNote" object:nil];
    check(_other == 3);
    check(_wild == 7);

    // Built notification posted as an object, accessors read
    // back before and inside the handler.
    NSNotification *note =
        [NSNotification notificationWithName:@"GateNote"
                                      object:_sender
                                    userInfo:info];
    check(note != nil);
    check([[note name] isEqualToString:@"GateNote"]);
    check([note object] == _sender);
    check([[[note userInfo] objectForKey:@"n"] integerValue] == 7);
    [center postNotification:note];
    check(_hits == 4);
    check(_wild == 8);

    // A private center is isolated: its post reaches only
    // its own observers, the default center hears nothing.
    NSNotificationCenter *private =
        [[NSNotificationCenter alloc] init];
    check(private != nil);
    check(private != center);
    [private addObserver:self selector:@selector(otherNote:)
                    name:@"GateNote" object:nil];
    [private postNotificationName:@"GateNote" object:_sender
                         userInfo:info];
    check(_other == 4);
    check(_hits == 4);
    check(_wild == 8);
    [private removeObserver:self];
    [private postNotificationName:@"GateNote" object:_sender
                         userInfo:info];
    check(_other == 4);

    _postButton = [self buttonWithTitle:@"Post" x:110
                                 action:@selector(postTapped:) inView:view];
    _removeButton = [self buttonWithTitle:@"Remove" x:200
                                   action:@selector(removeTapped:) inView:view];
    [self updateLabel];
}
- (void)postTapped:(UIButton *)sender {
    check(sender == _postButton);
    NSDictionary *info = [NSDictionary dictionaryWithObject:
        [NSNumber numberWithInteger:7] forKey:@"n"];
    [[NSNotificationCenter defaultCenter]
        postNotificationName:@"GateNote" object:_sender userInfo:info];
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [self updateLabel];
}
- (void)removeTapped:(UIButton *)sender {
    check(sender == _removeButton);
    NSNotificationCenter *center = [NSNotificationCenter defaultCenter];
    [center removeObserver:self name:@"GateNote" object:_sender];
    NSInteger hitsBefore = _hits;
    NSDictionary *info = [NSDictionary dictionaryWithObject:
        [NSNumber numberWithInteger:7] forKey:@"n"];
    [center postNotificationName:@"GateNote" object:_sender
                        userInfo:info];
    check(_hits == hitsBefore);
    [_swatch setBackgroundColor:[UIColor blueColor]];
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
