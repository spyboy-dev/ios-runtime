// App-gate fixture:
// NSAppleEventDescriptor edges.
// Descriptor type, data bytes and
// list/record/event items held as
// real values in-process; no AEDesc
// built, no Apple Event sent.
// Invalid values raise in the
// foundation unit test; the guest
// reaches valid values only.
// Labels plus swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)fileURLWithPath:(NSString *)path;
@end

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

@interface GateAppleEventDescriptorViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSAppleEventDescriptor *_desc;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateAppleEventDescriptorViewController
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
    [title setText:@"AppleEventDescriptor"];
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

    // Plain init is the null descriptor.
    _desc = [[NSAppleEventDescriptor alloc] init];
    check(_desc != nil);
    check([_desc isKindOfClass:
        [NSAppleEventDescriptor class]]);
    check([_desc descriptorType] == 'null');
    check([_desc numberOfItems] == 0);
    check(![_desc isRecordDescriptor]);
    check([_desc aeDesc] == (const void *)0);
    check([[NSAppleEventDescriptor null]
        descriptorType] == 'null');

    [_stateLabel setText:
        gateLabel(@"AppleEventDescriptor Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // String, int, list, record and
    // event values held for real.
    [_desc initWithString:@"hello"];
    check([_desc descriptorType] == 'utxt');
    check([[_desc stringValue]
        isEqualToString:@"hello"]);
    check([[_desc data] length] == 10);
    NSAppleEventDescriptor *item =
        [[NSAppleEventDescriptor alloc]
            initWithInt32:-7];
    check([item int32Value] == -7);
    check([item booleanValue]);
    NSAppleEventDescriptor *list =
        [NSAppleEventDescriptor list];
    [list insert:_desc at:0];
    [list insert:item at:1];
    check([list numberOfItems] == 2);
    check([list atIndex:1] == item);
    check([list atIndex:2] == _desc);
    check([list atIndex:3] == nil);
    [list removeAt:1];
    check([list numberOfItems] == 1);
    NSAppleEventDescriptor *record =
        [NSAppleEventDescriptor record];
    check([record isRecordDescriptor]);
    [record setDescriptor:item forKeyword:'name'];
    check([record forKeyword:'name'] == item);
    check([record keywordForDescriptorAt:1] == 'name');
    NSAppleEventDescriptor *event =
        [NSAppleEventDescriptor
            appleEventWithEventClass:'core'
            eventID:'getd'
            targetDescriptor:
                [NSAppleEventDescriptor currentProcess]
            returnID:-1
            transactionID:0];
    check([event eventClass] == 'core');
    check([event eventID] == 'getd');
    check([event returnID] == -1);
    [event setParam:item forKeyword:'----'];
    check([event paramDescriptorForKeyword:'----']
        == item);
    check([event sendEventOptions:1 timeout:5.0] == nil);
    check([_desc isEqual:_desc]);
    check(![_desc isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Typed bytes, date, file URL,
    // coercion; re-init clears;
    // identity equality and hash.
    unsigned char raw[4] = {9, 8, 7, 6};
    [_desc initWithDescriptorType:'blob'
        bytes:raw length:3];
    check([_desc descriptorType] == 'blob');
    check([[_desc data] length] == 3);
    NSDate *date =
        [NSDate dateWithTimeIntervalSince1970:1700000000];
    [_desc initWithDate:date];
    check([_desc descriptorType] == 'ldt ');
    check([[_desc dateValue]
        timeIntervalSince1970] == 1700000000);
    [_desc initWithFileURL:
        [NSURL fileURLWithPath:@"/tmp/a.txt"]];
    check([_desc descriptorType] == 'furl');
    check([_desc fileURLValue] != nil);
    [_desc initWithInt32:42];
    NSAppleEventDescriptor *coerced =
        [_desc coerceToDescriptorType:'utxt'];
    check([[coerced stringValue]
        isEqualToString:@"42"]);
    check([_desc coerceToDescriptorType:'list'] == nil);
    NSAppleEventDescriptor *other =
        [[NSAppleEventDescriptor alloc] init];
    check(other != nil && other != _desc);
    [_desc init];
    check([_desc descriptorType] == 'null');
    check(![_desc isEqual:other]);
    check([_desc hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateAppleEventDescriptorAppDelegate : NSObject {
    UIWindow *_window;
    GateAppleEventDescriptorViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAppleEventDescriptorAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateAppleEventDescriptorViewController alloc] init];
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
                [GateAppleEventDescriptorAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
