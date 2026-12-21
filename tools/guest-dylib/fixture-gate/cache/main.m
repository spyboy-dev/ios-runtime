// App-gate fixture: Cache. The NSCache shape image and
// data apps use: defaults (empty name, no limits, evicts
// discarded content, no delegate), name copy semantics,
// set/get by equal-but-distinct keys, value identity,
// NSNull values, replacement, removal, independent caches,
// count-limit eviction in least-recently-used order (a hit
// refreshes recency), cost-limit eviction, replacement
// refreshing recency and cost, shrinking a limit evicting
// immediately, zero meaning no limit, and the delegate
// cache:willEvictObject: notice firing for limit eviction
// only, never for explicit removal or replacement. Host
// checks exact labels plus swatch pixels (red ready,
// green evict, blue cost). Every value is fixed.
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

@interface GateCacheRecorder : NSObject {
    NSInteger _evictions;
    id _lastEvicted;
    id _lastCache;
}
- (NSInteger)evictions;
- (id)lastEvicted;
- (id)lastCache;
- (void)reset;
- (void)cache:(NSCache *)cache willEvictObject:(id)object;
@end

@implementation GateCacheRecorder
- (NSInteger)evictions { return _evictions; }
- (id)lastEvicted { return _lastEvicted; }
- (id)lastCache { return _lastCache; }
- (void)reset {
    _evictions = 0;
    _lastEvicted = nil;
    _lastCache = nil;
}
- (void)cache:(NSCache *)cache willEvictObject:(id)object {
    _evictions++;
    _lastEvicted = object;
    _lastCache = cache;
}
@end

@interface GateCacheViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)evictTapped:(UIButton *)sender;
- (void)costTapped:(UIButton *)sender;
@end

@implementation GateCacheViewController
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
    [title setText:@"Cache"];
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

    [self buttonWithTitle:@"Evict" x:60
        action:@selector(evictTapped:) inView:view];
    [self buttonWithTitle:@"Cost" x:220
        action:@selector(costTapped:) inView:view];

    // Defaults: empty name, zero limits, evicts discarded
    // content, no delegate.
    NSCache *cache = [[NSCache alloc] init];
    check([cache name] != nil);
    check([[cache name] length] == 0);
    check([cache countLimit] == 0);
    check([cache totalCostLimit] == 0);
    check([cache evictsObjectsWithDiscardedContent] == YES);
    check([cache delegate] == nil);
    check([cache objectForKey:@"missing"] == nil);

    // The name is copied; mutating the source afterwards
    // does not rename the cache. Nil clears it.
    NSMutableString *mutableName =
        [NSMutableString stringWithString:@"images"];
    [cache setName:mutableName];
    [mutableName appendString:@"-mutated"];
    check([[cache name] isEqualToString:@"images"]);
    [cache setName:nil];
    check([cache name] == nil);
    [cache setName:@"images"];
    check([[cache name] isEqualToString:@"images"]);

    // The evicts flag round-trips both ways.
    [cache setEvictsObjectsWithDiscardedContent:NO];
    check([cache evictsObjectsWithDiscardedContent] == NO);
    [cache setEvictsObjectsWithDiscardedContent:YES];
    check([cache evictsObjectsWithDiscardedContent] == YES);

    // Set and get: an equal but distinct key finds the
    // value, and the stored object itself comes back.
    GateCacheRecorder *value = [[GateCacheRecorder alloc] init];
    [cache setObject:value forKey:@"hero"];
    check([cache objectForKey:
        [NSString stringWithFormat:@"her%@", @"o"]] == value);
    check([cache objectForKey:@"other"] == nil);
    [cache setObject:@"seven"
              forKey:[NSNumber numberWithInt:7]];
    check([[cache objectForKey:
        [NSNumber numberWithInteger:7]]
        isEqualToString:@"seven"]);

    // NSNull is a real stored value, not a miss.
    [cache setObject:[NSNull null] forKey:@"null"];
    check([cache objectForKey:@"null"] == [NSNull null]);

    // Replacement swaps the value under the same key.
    [cache setObject:@"new" forKey:@"hero"];
    check([[cache objectForKey:@"hero"]
        isEqualToString:@"new"]);

    // Removal drops one key, ignores missing keys, and
    // removeAllObjects empties the cache for reuse.
    [cache removeObjectForKey:@"hero"];
    check([cache objectForKey:@"hero"] == nil);
    [cache removeObjectForKey:@"hero"];
    check([cache objectForKey:@"null"] == [NSNull null]);
    [cache removeAllObjects];
    check([cache objectForKey:@"null"] == nil);
    check([cache objectForKey:
        [NSNumber numberWithInt:7]] == nil);
    [cache setObject:@"back" forKey:@"hero"];
    check([[cache objectForKey:@"hero"]
        isEqualToString:@"back"]);

    // Caches are independent and equal only to themselves.
    NSCache *other = [[NSCache alloc] init];
    check([other objectForKey:@"hero"] == nil);
    check([cache isEqual:cache]);
    check(![cache isEqual:other]);
    check([cache hash] == [cache hash]);

    // The delegate round-trips by identity and clears.
    GateCacheRecorder *delegate =
        [[GateCacheRecorder alloc] init];
    [cache setDelegate:delegate];
    check([cache delegate] == delegate);
    [cache setDelegate:nil];
    check([cache delegate] == nil);

    [_stateLabel setText:gateLabel(@"Cache Ready")];
}

- (void)evictTapped:(UIButton *)sender {
    GateCacheRecorder *delegate =
        [[GateCacheRecorder alloc] init];
    NSCache *cache = [[NSCache alloc] init];
    [cache setDelegate:delegate];
    [cache setCountLimit:2];
    check([cache countLimit] == 2);

    GateCacheRecorder *a = [[GateCacheRecorder alloc] init];
    GateCacheRecorder *b = [[GateCacheRecorder alloc] init];
    GateCacheRecorder *c = [[GateCacheRecorder alloc] init];
    [cache setObject:a forKey:@"a"];
    [cache setObject:b forKey:@"b"];
    check([delegate evictions] == 0);

    // Touching a makes b least recently used; inserting c
    // over the count limit evicts b, not a, and the
    // delegate hears about exactly that object.
    check([cache objectForKey:@"a"] == a);
    [cache setObject:c forKey:@"c"];
    check([cache objectForKey:@"b"] == nil);
    check([cache objectForKey:@"a"] == a);
    check([cache objectForKey:@"c"] == c);
    check([delegate evictions] == 1);
    check([delegate lastEvicted] == b);
    check([delegate lastCache] == cache);

    // Replacement and explicit removal never notify.
    GateCacheRecorder *c2 = [[GateCacheRecorder alloc] init];
    [cache setObject:c2 forKey:@"c"];
    check([cache objectForKey:@"c"] == c2);
    check([delegate evictions] == 1);
    [cache removeObjectForKey:@"a"];
    check([delegate evictions] == 1);
    [cache removeAllObjects];
    check([delegate evictions] == 1);
    check([cache objectForKey:@"c"] == nil);

    // Shrinking the limit evicts the oldest entry at once.
    [cache setCountLimit:0];
    [cache setObject:a forKey:@"x"];
    [cache setObject:b forKey:@"y"];
    [cache setObject:c forKey:@"z"];
    check([delegate evictions] == 1);
    [cache setCountLimit:2];
    check([cache objectForKey:@"x"] == nil);
    check([cache objectForKey:@"y"] == b);
    check([cache objectForKey:@"z"] == c);
    check([delegate evictions] == 2);
    check([delegate lastEvicted] == a);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Evict Done")];
}

- (void)costTapped:(UIButton *)sender {
    GateCacheRecorder *delegate =
        [[GateCacheRecorder alloc] init];
    NSCache *cache = [[NSCache alloc] init];
    [cache setDelegate:delegate];
    [cache setTotalCostLimit:10];
    check([cache totalCostLimit] == 10);

    GateCacheRecorder *a = [[GateCacheRecorder alloc] init];
    GateCacheRecorder *b = [[GateCacheRecorder alloc] init];
    GateCacheRecorder *c = [[GateCacheRecorder alloc] init];
    [cache setObject:a forKey:@"a" cost:4];
    [cache setObject:b forKey:@"b" cost:4];
    check([delegate evictions] == 0);

    // Replacing a refreshes its recency, so c pushing the
    // total cost over the limit evicts b.
    GateCacheRecorder *a2 = [[GateCacheRecorder alloc] init];
    [cache setObject:a2 forKey:@"a" cost:4];
    check([delegate evictions] == 0);
    [cache setObject:c forKey:@"c" cost:4];
    check([cache objectForKey:@"b"] == nil);
    check([cache objectForKey:@"a"] == a2);
    check([cache objectForKey:@"c"] == c);
    check([delegate evictions] == 1);
    check([delegate lastEvicted] == b);

    // Zero total cost limit means no limit, however large
    // the individual costs are.
    [cache setTotalCostLimit:0];
    GateCacheRecorder *d = [[GateCacheRecorder alloc] init];
    GateCacheRecorder *e = [[GateCacheRecorder alloc] init];
    [cache setObject:d forKey:@"d" cost:1000];
    [cache setObject:e forKey:@"e" cost:1000];
    check([cache objectForKey:@"d"] == d);
    check([cache objectForKey:@"e"] == e);
    check([cache objectForKey:@"a"] == a2);
    check([delegate evictions] == 1);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Cost Done")];
}
@end

@interface GateCacheAppDelegate : NSObject {
    UIWindow *_window;
    GateCacheViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCacheAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCacheViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateCacheAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
