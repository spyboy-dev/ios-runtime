// App-gate fixture:
// NSPortCoder edges. Receive port, send
// port, components and encoded port
// objects held as real values in-process;
// dispatch clears components and encoded
// ports and no port message is sent or
// received. Invalid values raise in the
// foundation unit test; the guest reaches
// valid values only.
// Labels plus swatch (red/green/blue).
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

@interface GatePortCoderViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSPortCoder *_coder;
    NSPort *_receive;
    NSPort *_send;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GatePortCoderViewController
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
    [title setText:@"PortCoder"];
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

    // Plain init: no ports, no components,
    // no connection, nothing to decode.
    _coder = [[NSPortCoder alloc] init];
    check(_coder != nil);
    check([_coder isKindOfClass:
        [NSPortCoder class]]);
    check([_coder connection] == nil);
    check(![_coder isBycopy]);
    check(![_coder isByref]);
    check([_coder decodePortObject] == nil);
    check([[_coder description]
        containsString:@"NSPortCoder"]);
    check([[_coder description]
        containsString:@"receivePort: none"]);
    check([[_coder description]
        containsString:@"components: 0"]);

    [_stateLabel setText:
        gateLabel(@"PortCoder Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Init holds the validated ports and a
    // copy of the components; encoded ports
    // come back FIFO.
    _receive = [NSPort port];
    _send = [NSMessagePort port];
    check(_receive != nil && _send != nil);
    check(_receive != _send);
    unsigned char raw[3] = {1, 2, 3};
    NSData *data = [NSData dataWithBytes:raw length:3];
    NSArray *components = [NSArray
        arrayWithObjects:data, _receive, nil];
    _coder = [[NSPortCoder alloc]
        initWithReceivePort:_receive
        sendPort:_send components:components];
    check(_coder != nil);
    check([_coder connection] == nil);
    check(![_coder isBycopy]);
    check(![_coder isByref]);
    check([[_coder description]
        containsString:@"receivePort: held"]);
    check([[_coder description]
        containsString:@"sendPort: held"]);
    check([[_coder description]
        containsString:@"components: 2"]);
    [_coder encodePortObject:_receive];
    [_coder encodePortObject:_send];
    check([[_coder description]
        containsString:@"encodedPorts: 2"]);
    check([_coder decodePortObject] == _receive);
    check([_coder decodePortObject] == _send);
    check([_coder decodePortObject] == nil);
    check([_coder isEqual:_coder]);
    check(![_coder isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Factory holds its values; dispatch
    // clears components and encoded ports.
    NSPortCoder *other = [NSPortCoder
        portCoderWithReceivePort:_send
        sendPort:_receive components:nil];
    check(other != nil && other != _coder);
    check([other connection] == nil);
    check([[other description]
        containsString:@"components: 0"]);
    [_coder encodePortObject:_send];
    check([[_coder description]
        containsString:@"encodedPorts: 1"]);
    [_coder dispatch];
    check([[_coder description]
        containsString:@"components: 0"]);
    check([[_coder description]
        containsString:@"encodedPorts: 0"]);
    check([_coder decodePortObject] == nil);
    check(![_coder isEqual:other]);
    check([_coder hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GatePortCoderAppDelegate : NSObject {
    UIWindow *_window;
    GatePortCoderViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GatePortCoderAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GatePortCoderViewController alloc] init];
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
                [GatePortCoderAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
