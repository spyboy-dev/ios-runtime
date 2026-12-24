// App-gate fixture:
// NSPositionalSpecifier edges. Held
// insertion position, object
// specifier and insertion class
// description as real values
// in-process; insertion container,
// key and index derive from the
// held index specifier; no object
// graph evaluated, no Apple Event
// built or sent. Invalid values
// raise in the foundation unit
// test; the guest reaches valid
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

@interface GatePositionalSpecifierViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSPositionalSpecifier *_spec;
    NSScriptObjectSpecifier *_parent;
    NSIndexSpecifier *_indexSpec;
    id _classDesc;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GatePositionalSpecifierViewController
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
    [title setText:@"PositionalSpecifier"];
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

    // Plain init: position 0, no
    // specifier, index NSNotFound.
    _parent = [[NSScriptObjectSpecifier alloc] init];
    _classDesc = [[NSScriptClassDescription alloc] init];
    _indexSpec = [[NSIndexSpecifier alloc]
        initWithContainerClassDescription:_classDesc
        containerSpecifier:_parent
        key:@"paragraphs" index:3];
    _spec = [[NSPositionalSpecifier alloc] init];
    check(_spec != nil);
    check([_spec isKindOfClass:
        [NSPositionalSpecifier class]]);
    check([_spec position] == NSPositionBeginning);
    check([_spec objectSpecifier] == nil);
    check([_spec insertionIndex] == -1);
    check(![_spec insertionReplaces]);
    check([[_spec description] containsString:
        @"position: 0"]);

    [_stateLabel setText:
        gateLabel(@"PositionalSpecifier Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Before the index specifier:
    // insertion index 3, container
    // and key derived from it,
    // evaluate nil, no replacement.
    [_spec initWithPosition:NSPositionBefore
        objectSpecifier:_indexSpec];
    check([_spec position] == NSPositionBefore);
    check([_spec objectSpecifier] == _indexSpec);
    check([_spec insertionContainer] == _parent);
    check([_spec insertionKey] != nil);
    check([_spec insertionIndex] == 3);
    check(![_spec insertionReplaces]);
    check([_spec evaluate] == nil);
    [_spec setInsertionClassDescription:_classDesc];
    check([[_spec description] containsString:
        @"insertionClassDescription: held"]);
    check([_spec isEqual:_spec]);
    check(![_spec isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // After is index plus one,
    // replace replaces at the index,
    // end index is NSNotFound;
    // re-init clears; identity
    // equality and hash.
    [_spec initWithPosition:NSPositionAfter
        objectSpecifier:_indexSpec];
    check([_spec insertionIndex] == 4);
    [_spec initWithPosition:NSPositionReplace
        objectSpecifier:_indexSpec];
    check([_spec insertionIndex] == 3);
    check([_spec insertionReplaces]);
    [_spec initWithPosition:NSPositionEnd
        objectSpecifier:_indexSpec];
    check([_spec insertionIndex] == -1);
    NSPositionalSpecifier *other =
        [[NSPositionalSpecifier alloc] init];
    check(other != nil && other != _spec);
    [_spec init];
    check([_spec position] == NSPositionBeginning);
    check([_spec objectSpecifier] == nil);
    check(![_spec isEqual:other]);
    check([_spec hash] != [other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GatePositionalSpecifierAppDelegate : NSObject {
    UIWindow *_window;
    GatePositionalSpecifierViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GatePositionalSpecifierAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GatePositionalSpecifierViewController alloc] init];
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
                [GatePositionalSpecifierAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
