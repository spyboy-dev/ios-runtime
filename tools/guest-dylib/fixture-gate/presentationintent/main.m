// App-gate fixture:
// NSPresentationIntent edges.
// Kind, identity, parent and
// kind parameters held as real
// values in-process; plain init
// is a paragraph. Invalid values
// raise in the foundation unit
// test; the guest reaches valid
// values only. Labels plus
// swatch (red/green/blue).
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

@interface GatePresentationIntentViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSPresentationIntent *_intent;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GatePresentationIntentViewController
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
    [title setText:@"PresentationIntent"];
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

    // Plain init is a paragraph,
    // identity 0, no parent.
    _intent = [[NSPresentationIntent alloc] init];
    check(_intent != nil);
    check([_intent isKindOfClass:
        [NSPresentationIntent class]]);
    check([_intent intentKind] == 0);
    check([_intent identity] == 0);
    check([_intent parentIntent] == nil);
    check([_intent indentationLevel] == 0);
    check([_intent languageHint] == nil);

    [_stateLabel setText:
        gateLabel(@"PresentationIntent Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Header nested in a block
    // quote, list item, code block
    // hint and table alignments
    // held as real values.
    NSPresentationIntent *quote =
        [NSPresentationIntent
            blockQuoteIntentWithIdentity:10
            nestedInsideIntent:nil];
    NSPresentationIntent *header =
        [NSPresentationIntent
            headerIntentWithIdentity:11 level:2
            nestedInsideIntent:quote];
    check([header intentKind] == 1);
    check([header identity] == 11);
    check([header headerLevel] == 2);
    check([header parentIntent] == quote);
    check([header indentationLevel] == 1);
    NSPresentationIntent *item =
        [NSPresentationIntent
            listItemIntentWithIdentity:12 ordinal:3
            nestedInsideIntent:quote];
    check([item ordinal] == 3);
    NSPresentationIntent *code =
        [NSPresentationIntent
            codeBlockIntentWithIdentity:13
            languageHint:@"swift"
            nestedInsideIntent:nil];
    check([[code languageHint]
        isEqualToString:@"swift"]);
    NSArray *alignments = [NSArray arrayWithObjects:
        [NSNumber numberWithInt:0],
        [NSNumber numberWithInt:1],
        [NSNumber numberWithInt:2], nil];
    NSPresentationIntent *table =
        [NSPresentationIntent
            tableIntentWithIdentity:14 columnCount:3
            alignments:alignments
            nestedInsideIntent:nil];
    check([table columnCount] == 3);
    check([[table columnAlignments] count] == 3);
    check([[[table columnAlignments] objectAtIndex:1]
        intValue] == 1);
    _intent = header;
    check([[_intent description] length] > 0);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Equivalence ignores identity
    // and parent, copy is equal,
    // row and column held, re-init
    // back to a plain paragraph.
    NSPresentationIntent *other =
        [NSPresentationIntent
            headerIntentWithIdentity:99 level:2
            nestedInsideIntent:nil];
    check([_intent
        isEquivalentToPresentationIntent:other]);
    check(![_intent isEqual:other]);
    NSPresentationIntent *copy = [_intent copy];
    check(copy != nil && copy != _intent);
    check([_intent isEqual:copy]);
    check([_intent hash] == [copy hash]);
    NSPresentationIntent *row =
        [NSPresentationIntent
            tableRowIntentWithIdentity:21 row:4
            nestedInsideIntent:nil];
    check([row row] == 4);
    NSPresentationIntent *cell =
        [NSPresentationIntent
            tableCellIntentWithIdentity:22 column:1
            nestedInsideIntent:row];
    check([cell column] == 1);
    check([cell indentationLevel] == 1);
    [_intent init];
    check([_intent intentKind] == 0);
    check([_intent parentIntent] == nil);
    check(![_intent isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GatePresentationIntentAppDelegate : NSObject {
    UIWindow *_window;
    GatePresentationIntentViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GatePresentationIntentAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GatePresentationIntentViewController alloc] init];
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
                [GatePresentationIntentAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
