// App-gate fixture: NSClassDescription
// edges. Described class and registered
// description/class pair held as real
// values in-process; no scripting suite
// is loaded and no class is introspected.
// Invalid values raise in the foundation
// unit test; the guest reaches valid
// values only.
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

@interface GateClassDescriptionViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSClassDescription *_desc;
    NSObject *_described;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateClassDescriptionViewController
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
    [title setText:@"ClassDescription"];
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

    // Plain init: no described class, no
    // registration, empty key arrays.
    _desc = [[NSClassDescription alloc] init];
    _described = [[NSObject alloc] init];
    check(_desc != nil);
    check([_desc isKindOfClass:
        [NSClassDescription class]]);
    check([[_desc attributeKeys] count] == 0);
    check([[_desc toOneRelationshipKeys] count] == 0);
    check([[_desc toManyRelationshipKeys] count] == 0);
    check([_desc inverseForRelationshipKey:@"name"] == nil);
    check([[_desc description] containsString:
        @"NSClassDescription"]);
    check([[_desc description] containsString:
        @"described: none"]);
    check([[_desc description] containsString:
        @"registered: none"]);
    check([[_desc description] containsString:
        @"attributeKeys: 0"]);

    [_stateLabel setText:
        gateLabel(@"ClassDescription Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // initWithForClass: and register:for:
    // hold validated real values.
    [_desc initWithForClass:_described];
    check([[_desc description] containsString:
        @"described: held"]);
    NSClassDescription *other =
        [[NSClassDescription alloc] initWithFor:_described];
    check(other != nil && other != _desc);
    check([[other description] containsString:
        @"described: held"]);
    [_desc register:other for:_described];
    check([[_desc description] containsString:
        @"registered: held"]);
    check([[_desc description] containsString:
        @"registeredFor: held"]);
    check([[_desc attributeKeys] count] == 0);
    check([_desc inverseForRelationshipKey:@"owner"] == nil);
    check([_desc isEqual:_desc]);
    check(![_desc isEqual:nil]);
    check(![_desc isEqual:other]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Invalidate clears registration;
    // re-init clears described too.
    [_desc invalidateClassDescriptionCache];
    check([[_desc description] containsString:
        @"registered: none"]);
    check([[_desc description] containsString:
        @"described: held"]);
    NSClassDescription *other =
        [[NSClassDescription alloc] init];
    check(other != nil && other != _desc);
    [_desc init];
    check([[_desc description] containsString:
        @"described: none"]);
    check([[_desc description] containsString:
        @"registered: none"]);
    check([[_desc toManyRelationshipKeys] count] == 0);
    check(![_desc isEqual:other]);
    check([_desc hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateClassDescriptionAppDelegate : NSObject {
    UIWindow *_window;
    GateClassDescriptionViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateClassDescriptionAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateClassDescriptionViewController alloc] init];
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
                [GateClassDescriptionAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
