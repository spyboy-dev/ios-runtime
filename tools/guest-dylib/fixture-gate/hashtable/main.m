// App-gate fixture: NSHashTable, NSMapTable,
// NSPointerArray, NSPointerFunctions. Duplicate
// equal adds keep first instance, nil object
// removes map entry, (void *)0 pointer slots count and
// compact drops them. Labels plus swatch pixels
// (red ready, green run, blue edges). Fixed values.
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

@interface GateHashViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateHashViewController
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
    [title setText:@"NSHashTable"];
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
    [self buttonWithTitle:@"Run" x:60
        action:@selector(runTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    NSHashTable *hash = [NSHashTable weakObjects];
    check(hash != nil);
    check([hash isKindOfClass:[NSObject class]]);
    check([hash count] == 0);
    check([hash anyObject] == nil);
    [hash addObject:@"alpha"];
    [hash add:@"alpha"];
    [hash addObject:@"beta"];
    check([hash count] == 2);
    check([[hash member:@"alpha"] isEqualToString:@"alpha"]);
    check([hash contains:@"beta"] == YES);
    check([hash containsObject:@"gamma"] == NO);
    check([hash containsObject:nil] == NO);
    check([hash member:nil] == nil);
    check([[hash allObjects] count] == 2);
    check([[hash setRepresentation] count] == 2);
    NSPointerFunctions *pf = [hash pointerFunctions];
    check([pf memoryType] == 1);
    check([pf usesWeakReadAndWriteBarriers] == YES);

    NSMapTable *map = [NSMapTable weakToStrongObjects];
    check([map isKindOfClass:[NSObject class]]);
    check([[map keyPointerFunctions] memoryType] == 1);
    check([[map valuePointerFunctions] memoryType] == 0);
    check([[map valuePointerFunctions]
        usesStrongWriteBarrier] == YES);
    [map setObject:@"alpha" forKey:@"beta"];
    [map setObject:@"gamma" forKey:@"beta"];
    check([map count] == 1);
    check([[map objectForKey:@"beta"]
        isEqualToString:@"gamma"]);
    check([map objectForKey:@"alpha"] == nil);

    NSPointerArray *pa = [NSPointerArray weakObjects];
    check([pa isKindOfClass:[NSObject class]]);
    check([[pa pointerFunctions] memoryType] == 1);
    [pa addPointer:(void *)@"alpha"];
    [pa addPointer:(void *)0];
    check([pa count] == 2);
    check([pa pointerAtIndex:1] == (void *)0);
    check([[pa allObjects] count] == 1);

    [_stateLabel setText:gateLabel(@"Hash Ready")];
}

- (void)runTapped:(UIButton *)sender {
    NSHashTable *hash = [NSHashTable hashTableWithOptions:0];
    [hash addObject:@"alpha"];
    [hash addObject:@"beta"];
    NSHashTable *other = [NSHashTable hashTableWithOptions:0];
    [other addObject:@"beta"];
    [other addObject:@"gamma"];
    check([hash intersects:other] == YES);
    check([hash isSubsetOfHashTable:other] == NO);
    check([hash isEqualTo:nil] == NO);
    [hash unionHashTable:other];
    check([hash count] == 3);
    [hash minus:other];
    check([hash count] == 1);
    check([[hash anyObject] isEqualToString:@"alpha"]);
    [hash intersect:other];
    check([hash count] == 0);

    NSMapTable *map = [NSMapTable weakToStrongObjects];
    [map setObject:@"alpha" forKey:@"beta"];
    [map setObject:@"beta" forKey:@"gamma"];
    check([[map dictionaryRepresentation] count] == 2);
    check([[map keyEnumerator] nextObject] != nil);
    [map removeObjectForKey:@"alpha"];
    check([map count] == 2);
    [map setObject:nil forKey:@"beta"];
    check([map count] == 1);

    NSPointerArray *pa = [NSPointerArray weakObjects];
    [pa addPointer:(void *)@"alpha"];
    [pa addPointer:(void *)0];
    [pa insertPointer:(void *)@"beta" at:2];
    check([pa count] == 3);
    check([pa pointerAt:1] == (void *)0);
    [pa compact];
    check([pa count] == 2);
    [pa setCount:4];
    check([pa pointerAtIndex:3] == (void *)0);
    [pa replacePointerAt:0 withPointer:(void *)0];
    check([[pa allObjects] count] == 1);
    [pa setCount:1];
    check([pa count] == 1);
    [pa removePointerAtIndex:0];
    check([pa count] == 0);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    NSPointerFunctions *weakPf =
        [NSPointerFunctions pointerFunctionsWithOptions:
            (1 | (2 << 8))];
    check([weakPf personality] == 2);
    NSHashTable *hash = [NSHashTable weakObjects];
    [hash addObject:@"alpha"];
    hash = [hash initWithOptions:0];
    check([hash count] == 0);
    hash = [hash initWithPointerFunctions:weakPf capacity:4];
    check([[hash pointerFunctions] personality] == 2);

    NSMapTable *map = [NSMapTable weakToStrongObjects];
    [map setObject:@"alpha" forKey:@"beta"];
    map = [map initWithKeyOptions:0 valueOptions:1];
    check([map count] == 0);
    check([[map valuePointerFunctions] memoryType] == 1);
    map = [map initWithKeyPointerFunctions:weakPf
        valuePointerFunctions:weakPf capacity:2];
    check([[map keyPointerFunctions] personality] == 2);

    NSPointerArray *pa = [NSPointerArray weakObjects];
    pa = [pa initWithPointerFunctions:weakPf];
    check([[pa pointerFunctions] personality] == 2);
    check([pa count] == 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateHashAppDelegate : NSObject {
    UIWindow *_window;
    GateHashViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateHashAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateHashViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateHashAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
