// App-gate fixture: IndexPath. The NSIndexPath shape every
// table and collection app uses: row/item in section
// constructors, index-array and single-index constructors,
// empty path, adding and removing indexes without mutating
// the original, section/row/item, value equality and hash
// across constructors, copy, description in the iOS
// {length = N, path = a - b} shape, NSNotFound and
// NSUIntegerMax indexes, compare: ordering (prefix paths
// sort first), getIndexes: and getIndexes:range: with a
// clipped range, and use as a dictionary key and set
// member. Host checks exact labels plus swatch pixels
// (red ready, green compare, blue extract). Every value
// is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

enum {
    NSOrderedAscending = -1,
    NSOrderedSame = 0,
    NSOrderedDescending = 1,
};

@interface NSSet : NSObject
+ (NSSet *)setWithObjects:(id)firstObject, ...;
- (BOOL)containsObject:(id)object;
- (NSUInteger)count;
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

@interface GateIndexPathViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)compareTapped:(UIButton *)sender;
- (void)extractTapped:(UIButton *)sender;
@end

@implementation GateIndexPathViewController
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
    [title setText:@"IndexPath"];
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

    [self buttonWithTitle:@"Compare" x:60
        action:@selector(compareTapped:) inView:view];
    [self buttonWithTitle:@"Extract" x:220
        action:@selector(extractTapped:) inView:view];

    // Row/item in section: section is index 0, row and
    // item are index 1.
    NSIndexPath *path = [NSIndexPath indexPathForRow:3 inSection:1];
    check([path length] == 2);
    check([path section] == 1);
    check([path row] == 3);
    check([path item] == 3);
    check([path indexAtPosition:0] == 1);
    check([path indexAtPosition:1] == 3);
    check([[NSIndexPath indexPathForItem:3 inSection:1]
        isEqual:path]);

    // The same path from every constructor is equal, with
    // the same hash.
    NSUInteger indexes[2] = {1, 3};
    NSIndexPath *fromArray =
        [NSIndexPath indexPathWithIndexes:indexes length:2];
    NSIndexPath *fromInit =
        [[NSIndexPath alloc] initWithIndexes:indexes length:2];
    NSIndexPath *grown =
        [[NSIndexPath indexPathWithIndex:1]
            indexPathByAddingIndex:3];
    check([fromArray isEqual:path]);
    check([fromInit isEqual:path]);
    check([grown isEqual:path]);
    check([fromArray hash] == [path hash]);
    check([grown hash] == [path hash]);
    check(![path isEqual:[NSIndexPath indexPathForRow:4
                                            inSection:1]]);
    check(![path isEqual:[NSIndexPath indexPathWithIndex:1]]);
    check(![path isEqual:@"1-3"]);
    check(![path isEqual:nil]);

    // Single index and empty paths.
    NSIndexPath *single = [[NSIndexPath alloc] initWithIndex:7];
    check([single length] == 1);
    check([single indexAtPosition:0] == 7);
    check([single section] == 7);
    NSIndexPath *empty =
        [NSIndexPath indexPathWithIndexes:(NSUInteger *)0 length:0];
    check([empty length] == 0);
    check([[[NSIndexPath alloc] init] length] == 0);
    check([empty isEqual:[[NSIndexPath alloc] init]]);
    check([[empty indexPathByAddingIndex:5]
        isEqual:[NSIndexPath indexPathWithIndex:5]]);

    // Adding and removing never mutate the original.
    NSIndexPath *deep = [path indexPathByAddingIndex:9];
    check([deep length] == 3);
    check([deep indexAtPosition:2] == 9);
    check([path length] == 2);
    check([[deep indexPathByRemovingLastIndex] isEqual:path]);
    check([[[path indexPathByRemovingLastIndex]
        indexPathByRemovingLastIndex] isEqual:empty]);

    // Copy of an immutable path is the path itself.
    check([path copy] == path);
    check([[path copy] isEqual:path]);

    // Description carries the iOS length/path shape at
    // every length, empty included.
    check([[path description]
        containsString:@"{length = 2, path = 1 - 3}"]);
    check([[deep description]
        containsString:@"{length = 3, path = 1 - 3 - 9}"]);
    check([[single description]
        containsString:@"{length = 1, path = 7}"]);
    check([[empty description]
        containsString:@"{length = 0, path = }"]);

    [_stateLabel setText:gateLabel(@"IndexPath Ready")];
}

- (void)compareTapped:(UIButton *)sender {
    NSIndexPath *a = [NSIndexPath indexPathForRow:2 inSection:1];
    NSIndexPath *b = [NSIndexPath indexPathForRow:3 inSection:1];
    NSIndexPath *c = [NSIndexPath indexPathForRow:0 inSection:2];
    check([a compare:b] == NSOrderedAscending);
    check([b compare:a] == NSOrderedDescending);
    check([a compare:[NSIndexPath indexPathForItem:2
                                         inSection:1]]
        == NSOrderedSame);
    check([b compare:c] == NSOrderedAscending);
    // A prefix path sorts before its extensions.
    NSIndexPath *prefix = [NSIndexPath indexPathWithIndex:1];
    check([prefix compare:a] == NSOrderedAscending);
    check([a compare:prefix] == NSOrderedDescending);
    check([prefix compare:
        [NSIndexPath indexPathWithIndexes:(NSUInteger *)0 length:0]]
        == NSOrderedDescending);

    // NSNotFound is the no-row marker and round-trips.
    NSIndexPath *none =
        [NSIndexPath indexPathForRow:NSNotFound inSection:0];
    check([none row] == NSNotFound);
    check([none section] == 0);
    check([none indexAtPosition:1] == (NSUInteger)NSNotFound);
    check([a compare:none] == NSOrderedAscending);

    // The largest index value is a real index, not a clamp.
    NSIndexPath *max =
        [NSIndexPath indexPathWithIndex:(NSUInteger)-1];
    check([max indexAtPosition:0] == (NSUInteger)-1);
    check([max compare:a] == NSOrderedDescending);
    check(![max isEqual:[NSIndexPath indexPathWithIndex:0]]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Compare Done")];
}

- (void)extractTapped:(UIButton *)sender {
    NSUInteger indexes[3] = {4, 5, 6};
    NSIndexPath *path =
        [NSIndexPath indexPathWithIndexes:indexes length:3];

    // Plain extraction writes every index.
    NSUInteger buffer[4] = {99, 99, 99, 99};
    [path getIndexes:buffer];
    check(buffer[0] == 4 && buffer[1] == 5 && buffer[2] == 6);
    check(buffer[3] == 99);

    // A range past the end clips instead of overrunning.
    NSUInteger clipped[3] = {77, 77, 77};
    [path getIndexes:clipped range:NSMakeRange(1, 99)];
    check(clipped[0] == 5 && clipped[1] == 6);
    check(clipped[2] == 77);
    NSUInteger tail[2] = {55, 55};
    [path getIndexes:tail range:NSMakeRange(2, 1)];
    check(tail[0] == 6 && tail[1] == 55);

    // Equal paths find each other as dictionary keys and
    // set members, which is how selection state is kept.
    NSIndexPath *key = [NSIndexPath indexPathForRow:3 inSection:1];
    NSDictionary *byPath =
        [NSDictionary dictionaryWithObject:@"cell" forKey:key];
    check([[byPath objectForKey:
        [NSIndexPath indexPathForItem:3 inSection:1]]
        isEqualToString:@"cell"]);
    check([byPath objectForKey:
        [NSIndexPath indexPathForRow:4 inSection:1]] == nil);
    NSSet *selected = [NSSet setWithObjects:key,
        [NSIndexPath indexPathForRow:4 inSection:1], nil];
    check([selected count] == 2);
    check([selected containsObject:
        [NSIndexPath indexPathForItem:3 inSection:1]]);
    check(![selected containsObject:
        [NSIndexPath indexPathForRow:5 inSection:1]]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Extract Done")];
}
@end

@interface GateIndexPathAppDelegate : NSObject {
    UIWindow *_window;
    GateIndexPathViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateIndexPathAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateIndexPathViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateIndexPathAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
