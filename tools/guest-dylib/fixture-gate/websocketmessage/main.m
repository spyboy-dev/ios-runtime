// App-gate fixture: NSURLSessionWebSocketMessage
// edges. Type and payload held as real values,
// data kind 0 and string kind 1, other payload
// nil; plain init data type no payload. Invalid
// input raises on the host, proven in foundation
// unit test. Labels plus swatch (red/green/blue).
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

@interface GateWebSocketMessageViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSData *_data;
    NSURLSessionWebSocketMessage *_message;
    NSURLSessionWebSocketMessage *_copy;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateWebSocketMessageViewController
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
    [title setText:@"NSURLSessionWebSocketMessage"];
    [title setFont:[UIFont boldSystemFontOfSize:22]];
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

    _data = [NSData dataWithBytes:"hello" length:5];
    _message = [[NSURLSessionWebSocketMessage alloc]
        initWithData:_data];
    check(_message != nil);
    check([_message isKindOfClass:
        [NSURLSessionWebSocketMessage class]]);
    check([_message type] ==
        NSURLSessionWebSocketMessageTypeData);
    check([_message data] == _data);
    check([[_message data] length] == 5);
    check([_message string] == nil);

    [_stateLabel setText:gateLabel(@"WebSocketMessage Ready")];
}

- (void)runTapped:(UIButton *)sender {
    NSURLSessionWebSocketMessage *text =
        [[NSURLSessionWebSocketMessage alloc]
            initWithString:@"gate-102"];
    check([text type] ==
        NSURLSessionWebSocketMessageTypeString);
    check([text data] == nil);
    check([[text string] isEqualToString:@"gate-102"]);
    check(![_message isEqual:text]);
    _copy = [text copy];
    check(_copy != nil);
    check(_copy != text);
    check([text isEqual:_copy]);
    check([text hash] == [_copy hash]);
    check(![text isEqual:nil]);
    check([[text description]
        containsString:@"NSURLSessionWebSocketMessage"]);
    check([[text description] containsString:@"type: 1"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Same bytes in a fresh NSData are equal.
    NSData *again = [NSData dataWithBytes:"hello" length:5];
    NSURLSessionWebSocketMessage *same =
        [[NSURLSessionWebSocketMessage alloc]
            initWithData:again];
    check([_message isEqual:same]);
    check([_message hash] == [same hash]);
    check([[_message description] containsString:@"type: 0"]);
    // Empty payloads are held, not none.
    NSURLSessionWebSocketMessage *emptyData =
        [[NSURLSessionWebSocketMessage alloc]
            initWithData:[NSData data]];
    check([emptyData type] == 0);
    check([emptyData data] != nil);
    check([[emptyData data] length] == 0);
    NSURLSessionWebSocketMessage *emptyText =
        [[NSURLSessionWebSocketMessage alloc]
            initWithString:@""];
    check([emptyText type] == 1);
    check([[emptyText string] isEqualToString:@""]);
    // Plain init: data type, no payload.
    NSURLSessionWebSocketMessage *plain =
        [[NSURLSessionWebSocketMessage alloc] init];
    check([plain type] == 0);
    check([plain data] == nil);
    check([plain string] == nil);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateWebSocketMessageAppDelegate : NSObject {
    UIWindow *_window;
    GateWebSocketMessageViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateWebSocketMessageAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateWebSocketMessageViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass(
                [GateWebSocketMessageAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
