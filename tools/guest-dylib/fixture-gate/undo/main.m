// App-gate fixture: Undo. The NSUndoManager shape
// editors use: selector actions registering their
// inverse so undo/redo round-trip with the action name
// carried across, nested groups folding into one undo,
// undoNestedGroup running only the innermost group,
// handler blocks receiving their target, the
// prepareWithInvocationTarget: proxy, levelsOfUndo
// trimming, nested disableUndoRegistration, discardable
// flags, removeAllActionsWithTarget:, and will/did
// change notifications. Host checks exact labels plus
// swatch pixels (red ready, green groups, blue edges).
// Every value is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static id g_handler_target = nil;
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

@interface GateDoc : NSObject {
    NSInteger _value;
    NSUndoManager *_manager;
}
- (NSInteger)value;
- (void)setRaw:(NSInteger)value;
- (void)setManager:(NSUndoManager *)manager;
- (void)setValue:(NSNumber *)value;
- (void)setValueViaProxy:(NSNumber *)value;
@end

@implementation GateDoc
- (NSInteger)value { return _value; }
- (void)setRaw:(NSInteger)value { _value = value; }
- (void)setManager:(NSUndoManager *)manager {
    _manager = manager;
}
- (void)setValue:(NSNumber *)value {
    [_manager registerUndoWithTarget:self
        selector:@selector(setValue:)
        object:[NSNumber numberWithInteger:_value]];
    _value = [value integerValue];
}
- (void)setValueViaProxy:(NSNumber *)value {
    [[_manager prepareWithInvocationTarget:self]
        setValueViaProxy:
            [NSNumber numberWithInteger:_value]];
    _value = [value integerValue];
}
@end

@interface GateUndoViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSInteger _willUndo;
    NSInteger _didUndo;
    NSInteger _willRedo;
    NSInteger _didRedo;
    NSInteger _opened;
    NSInteger _closed;
}
- (void)groupsTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateUndoViewController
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

- (void)willUndo:(NSNotification *)note { _willUndo++; }
- (void)didUndo:(NSNotification *)note { _didUndo++; }
- (void)willRedo:(NSNotification *)note { _willRedo++; }
- (void)didRedo:(NSNotification *)note { _didRedo++; }
- (void)opened:(NSNotification *)note { _opened++; }
- (void)closed:(NSNotification *)note { _closed++; }

- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Undo"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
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

    [self buttonWithTitle:@"Groups" x:60
        action:@selector(groupsTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    NSNotificationCenter *center =
        [NSNotificationCenter defaultCenter];
    [center addObserver:self selector:@selector(willUndo:)
        name:@"NSUndoManagerWillUndoChangeNotification"
        object:nil];
    [center addObserver:self selector:@selector(didUndo:)
        name:@"NSUndoManagerDidUndoChangeNotification"
        object:nil];
    [center addObserver:self selector:@selector(willRedo:)
        name:@"NSUndoManagerWillRedoChangeNotification"
        object:nil];
    [center addObserver:self selector:@selector(didRedo:)
        name:@"NSUndoManagerDidRedoChangeNotification"
        object:nil];
    [center addObserver:self selector:@selector(opened:)
        name:@"NSUndoManagerDidOpenUndoGroupNotification"
        object:nil];
    [center addObserver:self selector:@selector(closed:)
        name:@"NSUndoManagerDidCloseUndoGroupNotification"
        object:nil];

    // Defaults on a fresh manager.
    NSUndoManager *manager = [[NSUndoManager alloc] init];
    GateDoc *doc = [[GateDoc alloc] init];
    [doc setManager:manager];
    check([manager canUndo] == NO);
    check([manager canRedo] == NO);
    check([manager groupingLevel] == 0);
    check([manager levelsOfUndo] == 0);
    check([manager groupsByEvent] == YES);
    check([manager isUndoRegistrationEnabled] == YES);
    check([manager undoRegistrationEnabled] == YES);
    check([manager isUndoing] == NO);
    check([manager undoing] == NO);
    check([manager isRedoing] == NO);
    check([manager redoing] == NO);
    check([[manager undoActionName] isEqualToString:@""]);
    check([[manager redoActionName] isEqualToString:@""]);
    check([[manager undoMenuItemTitle]
        isEqualToString:@"Undo"]);
    check([[manager redoMenuItemTitle]
        isEqualToString:@"Redo"]);
    check([[manager undoMenuTitleForUndoActionName:@"Typing"]
        isEqualToString:@"Undo Typing"]);
    check([[manager redoMenuTitleForUndoActionName:@""]
        isEqualToString:@"Redo"]);
    check([[manager undoMenuTitleForUndoActionName:nil]
        isEqualToString:@"Undo"]);
    check([manager undoActionIsDiscardable] == NO);
    check([manager redoActionIsDiscardable] == NO);
    check([[manager runLoopModes] count] == 0);

    // A selector action round-trips; the name set after
    // registering rides to redo and back.
    [doc setValue:[NSNumber numberWithInteger:5]];
    [manager setActionName:@"Typing"];
    check([doc value] == 5);
    check([manager canUndo] == YES);
    check([[manager undoActionName]
        isEqualToString:@"Typing"]);
    check([[manager undoMenuItemTitle]
        isEqualToString:@"Undo Typing"]);
    [manager undo];
    check([doc value] == 0);
    check([manager canUndo] == NO);
    check([manager canRedo] == YES);
    check([manager undoing] == NO);
    check([[manager redoActionName]
        isEqualToString:@"Typing"]);
    check([[manager redoMenuItemTitle]
        isEqualToString:@"Redo Typing"]);
    [manager redo];
    check([doc value] == 5);
    check([manager canUndo] == YES);
    check([[manager undoActionName]
        isEqualToString:@"Typing"]);
    [manager undo];
    check([doc value] == 0);
    check(_willUndo == 2);
    check(_didUndo == 2);
    check(_willRedo == 1);
    check(_didRedo == 1);

    // A fresh registration clears the redo stack.
    [doc setValue:[NSNumber numberWithInteger:7]];
    check([manager canRedo] == NO);
    [manager undo];
    check([doc value] == 0);

    [_stateLabel setText:gateLabel(@"Undo Ready")];
}

- (void)groupsTapped:(UIButton *)sender {
    NSUndoManager *manager = [[NSUndoManager alloc] init];
    GateDoc *doc = [[GateDoc alloc] init];
    [doc setManager:manager];

    // Nested groups fold into one undo step, actions in
    // reverse order; the inner name survives the fold.
    [manager beginUndoGrouping];
    check([manager groupingLevel] == 1);
    [doc setValue:[NSNumber numberWithInteger:10]];
    [manager beginUndoGrouping];
    check([manager groupingLevel] == 2);
    [doc setValue:[NSNumber numberWithInteger:20]];
    [manager setActionName:@"Inner"];
    [manager endUndoGrouping];
    check([manager groupingLevel] == 1);
    check([manager canUndo] == YES);
    [doc setValue:[NSNumber numberWithInteger:30]];
    [manager endUndoGrouping];
    check([manager groupingLevel] == 0);
    check([[manager undoActionName]
        isEqualToString:@"Inner"]);
    [manager undo];
    check([doc value] == 0);
    check([manager canUndo] == NO);
    [manager redo];
    check([doc value] == 30);
    check(_opened >= 2);
    check(_closed >= 2);

    // undoNestedGroup runs only the innermost group.
    [manager beginUndoGrouping];
    [doc setValue:[NSNumber numberWithInteger:40]];
    [manager beginUndoGrouping];
    [doc setValue:[NSNumber numberWithInteger:50]];
    [manager undoNestedGroup];
    check([doc value] == 40);
    check([manager groupingLevel] == 1);
    [manager endUndoGrouping];
    [manager undo];
    check([doc value] == 30);

    // Undo with a group still open closes it first.
    [manager beginUndoGrouping];
    [doc setValue:[NSNumber numberWithInteger:60]];
    [doc setValue:[NSNumber numberWithInteger:70]];
    [manager undo];
    check([doc value] == 30);
    check([manager groupingLevel] == 0);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Groups Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Handler blocks receive their target; registering
    // inside the handler builds the redo group.
    NSUndoManager *manager = [[NSUndoManager alloc] init];
    GateDoc *doc = [[GateDoc alloc] init];
    [doc setManager:manager];
    [manager registerUndoWithTarget:doc
        handler:^(id target) {
            g_handler_target = target;
            [(GateDoc *)target setValue:[NSNumber numberWithInteger:0]];
        }];
    [doc setRaw:8];
    [manager undo];
    check(g_handler_target == doc);
    check([doc value] == 0);
    check([manager canRedo] == YES);
    [manager redo];
    check([doc value] == 8);

    // The invocation proxy registers the message it
    // receives instead of running it.
    NSUndoManager *proxyManager =
        [[NSUndoManager alloc] init];
    GateDoc *proxyDoc = [[GateDoc alloc] init];
    [proxyDoc setManager:proxyManager];
    [proxyDoc setValueViaProxy:
        [NSNumber numberWithInteger:3]];
    check([proxyDoc value] == 3);
    [proxyManager undo];
    check([proxyDoc value] == 0);
    check([proxyManager canRedo] == YES);
    [proxyManager redo];
    check([proxyDoc value] == 3);

    // levelsOfUndo keeps only the newest groups, and
    // setting it trims what is already there.
    NSUndoManager *levels = [[NSUndoManager alloc] init];
    GateDoc *levelDoc = [[GateDoc alloc] init];
    [levelDoc setManager:levels];
    [levels setLevelsOfUndo:2];
    [levelDoc setValue:[NSNumber numberWithInteger:1]];
    [levelDoc setValue:[NSNumber numberWithInteger:2]];
    [levelDoc setValue:[NSNumber numberWithInteger:3]];
    [levels undo];
    check([levelDoc value] == 2);
    [levels undo];
    check([levelDoc value] == 1);
    check([levels canUndo] == NO);
    [levels setLevelsOfUndo:0];
    [levelDoc setValue:[NSNumber numberWithInteger:4]];
    [levelDoc setValue:[NSNumber numberWithInteger:5]];
    [levels setLevelsOfUndo:1];
    [levels undo];
    check([levelDoc value] == 4);
    check([levels canUndo] == NO);

    // Disabling nests: two disables need two enables.
    NSUndoManager *gated = [[NSUndoManager alloc] init];
    GateDoc *gatedDoc = [[GateDoc alloc] init];
    [gatedDoc setManager:gated];
    [gated disableUndoRegistration];
    [gated disableUndoRegistration];
    [gatedDoc setValue:[NSNumber numberWithInteger:1]];
    [gated enableUndoRegistration];
    check([gated isUndoRegistrationEnabled] == NO);
    [gatedDoc setValue:[NSNumber numberWithInteger:2]];
    check([gated canUndo] == NO);
    [gated enableUndoRegistration];
    check([gated undoRegistrationEnabled] == YES);
    [gatedDoc setValue:[NSNumber numberWithInteger:3]];
    check([gated canUndo] == YES);
    [gated undo];
    check([gatedDoc value] == 2);

    // Discardable rides from the open group to redo.
    NSUndoManager *discard = [[NSUndoManager alloc] init];
    GateDoc *discardDoc = [[GateDoc alloc] init];
    [discardDoc setManager:discard];
    [discard beginUndoGrouping];
    [discardDoc setValue:[NSNumber numberWithInteger:9]];
    [discard setActionIsDiscardable:YES];
    check([discard undoActionIsDiscardable] == YES);
    [discard endUndoGrouping];
    check([discard undoActionIsDiscardable] == YES);
    [discard undo];
    check([discard redoActionIsDiscardable] == YES);
    check([discard undoActionIsDiscardable] == NO);

    // removeAllActionsWithTarget: drops only that
    // target, open groups included; removeAllActions
    // clears everything.
    NSUndoManager *prune = [[NSUndoManager alloc] init];
    GateDoc *keep = [[GateDoc alloc] init];
    GateDoc *drop = [[GateDoc alloc] init];
    [keep setManager:prune];
    [drop setManager:prune];
    [keep setValue:[NSNumber numberWithInteger:1]];
    [drop setValue:[NSNumber numberWithInteger:2]];
    [prune removeAllActionsWithTarget:drop];
    [prune undo];
    check([keep value] == 0);
    check([drop value] == 2);
    check([prune canUndo] == NO);
    [prune beginUndoGrouping];
    [keep setValue:[NSNumber numberWithInteger:5]];
    [prune removeAllActions];
    check([prune groupingLevel] == 0);
    check([prune canUndo] == NO);
    check([prune canRedo] == NO);

    // runLoopModes and groupsByEvent round-trip; nil
    // modes clear back to empty.
    [prune setGroupsByEvent:NO];
    check([prune groupsByEvent] == NO);
    [prune setRunLoopModes:
        [NSArray arrayWithObject:@"NSDefaultRunLoopMode"]];
    check([[prune runLoopModes] count] == 1);
    check([[[prune runLoopModes] objectAtIndex:0]
        isEqualToString:@"NSDefaultRunLoopMode"]);
    [prune setRunLoopModes:nil];
    check([[prune runLoopModes] count] == 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateUndoAppDelegate : NSObject {
    UIWindow *_window;
    GateUndoViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateUndoAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateUndoViewController alloc] init];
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
                [GateUndoAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
