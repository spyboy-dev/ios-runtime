// App-gate fixture: OrderedSet. The NSOrderedSet,
// NSMutableOrderedSet and NSCountedSet shape real apps use
// for unique ordered collections: first-occurrence dedupe
// on every constructor, order-sensitive equality with
// count hash, subset/intersect against ordered sets and
// plain sets, reversed set and enumerators, block
// enumeration forward and reverse, mutable add/insert/set/
// replace/exchange/move/union/minus/intersect, comparator
// sort and predicate filter, and counted sets where count
// is the distinct-object count and countForObject: carries
// multiplicity through add/remove and every factory. Host
// checks exact labels plus swatch pixels (red ready,
// green mutate, blue counted). Every value is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSSet : NSObject
+ (NSSet *)setWithArray:(NSArray *)array;
+ (NSSet *)setWithObject:(id)object;
- (NSUInteger)count;
- (BOOL)containsObject:(id)object;
- (NSArray *)allObjects;
@end

@interface NSEnumerator : NSObject
- (id)nextObject;
- (NSArray *)allObjects;
@end

@interface NSIndexSet (GateOrderedSet)
+ (NSIndexSet *)indexSetWithIndexesInRange:(NSRange)range;
@end

@interface NSPredicate : NSObject
+ (NSPredicate *)predicateWithFormat:(NSString *)format, ...;
@end

@interface NSOrderedSet : NSObject
+ (NSOrderedSet *)orderedSet;
+ (NSOrderedSet *)orderedSetWithObject:(id)object;
+ (NSOrderedSet *)orderedSetWithObjects:(id)firstObject, ...;
+ (NSOrderedSet *)orderedSetWithArray:(NSArray *)array;
+ (NSOrderedSet *)orderedSetWithSet:(NSSet *)set;
+ (NSOrderedSet *)orderedSetWithOrderedSet:(NSOrderedSet *)set;
- (id)initWithArray:(NSArray *)array;
- (id)initWithArray:(NSArray *)array copyItems:(BOOL)copyItems;
- (id)initWithObjects:(const id *)objects count:(NSUInteger)count;
- (id)initWithOrderedSet:(NSOrderedSet *)set;
- (NSUInteger)count;
- (id)objectAtIndex:(NSUInteger)index;
- (id)objectAtIndexedSubscript:(NSUInteger)index;
- (id)firstObject;
- (id)lastObject;
- (NSUInteger)indexOfObject:(id)object;
- (NSUInteger)indexOfObject:(id)object inRange:(NSRange)range;
- (BOOL)containsObject:(id)object;
- (BOOL)isEqualToOrderedSet:(NSOrderedSet *)set;
- (BOOL)isSubsetOfOrderedSet:(NSOrderedSet *)set;
- (BOOL)isSubsetOfSet:(NSSet *)set;
- (BOOL)intersectsOrderedSet:(NSOrderedSet *)set;
- (BOOL)intersectsSet:(NSSet *)set;
- (NSArray *)array;
- (NSSet *)set;
- (NSOrderedSet *)reversedOrderedSet;
- (NSEnumerator *)objectEnumerator;
- (NSEnumerator *)reverseObjectEnumerator;
- (NSArray *)objectsAtIndexes:(NSIndexSet *)indexes;
- (NSArray *)subarrayWithRange:(NSRange)range;
- (NSOrderedSet *)orderedSetByAddingObject:(id)object;
- (NSOrderedSet *)orderedSetByAddingObjectsFromArray:(NSArray *)array;
- (void)enumerateObjectsUsingBlock:
    (void (^)(id object, NSUInteger index, BOOL *stop))block;
- (void)enumerateObjectsWithOptions:(NSUInteger)options
                         usingBlock:
    (void (^)(id object, NSUInteger index, BOOL *stop))block;
@end

@interface NSMutableOrderedSet : NSOrderedSet
+ (NSMutableOrderedSet *)orderedSetWithCapacity:(NSUInteger)capacity;
- (id)initWithCapacity:(NSUInteger)capacity;
- (void)addObject:(id)object;
- (void)addObjectsFromArray:(NSArray *)array;
- (void)insertObject:(id)object atIndex:(NSUInteger)index;
- (void)insertObjects:(NSArray *)objects atIndexes:(NSIndexSet *)indexes;
- (void)removeObjectAtIndex:(NSUInteger)index;
- (void)removeObjectsAtIndexes:(NSIndexSet *)indexes;
- (void)removeObject:(id)object;
- (void)removeAllObjects;
- (void)removeObjectsInRange:(NSRange)range;
- (void)replaceObjectAtIndex:(NSUInteger)index withObject:(id)object;
- (void)replaceObjectsAtIndexes:(NSIndexSet *)indexes
                     withObjects:(NSArray *)objects;
- (void)setObject:(id)object atIndex:(NSUInteger)index;
- (void)exchangeObjectAtIndex:(NSUInteger)first
          withObjectAtIndex:(NSUInteger)second;
- (void)moveObjectsAtIndexes:(NSIndexSet *)indexes
                     toIndex:(NSUInteger)index;
- (void)sortUsingComparator:
    (NSInteger (^)(id first, id second))comparator;
- (void)filterUsingPredicate:(NSPredicate *)predicate;
- (void)unionOrderedSet:(NSOrderedSet *)set;
- (void)unionSet:(NSSet *)set;
- (void)minusOrderedSet:(NSOrderedSet *)set;
- (void)minusSet:(NSSet *)set;
- (void)intersectOrderedSet:(NSOrderedSet *)set;
- (void)intersectSet:(NSSet *)set;
@end

@interface NSCountedSet : NSObject
+ (NSCountedSet *)set;
+ (NSCountedSet *)setWithObject:(id)object;
+ (NSCountedSet *)setWithObjects:(id)firstObject, ...;
+ (NSCountedSet *)setWithArray:(NSArray *)array;
+ (NSCountedSet *)setWithSet:(NSSet *)set;
+ (NSCountedSet *)setWithCapacity:(NSUInteger)capacity;
- (id)initWithArray:(NSArray *)array;
- (id)initWithSet:(NSSet *)set;
- (id)initWithCapacity:(NSUInteger)capacity;
- (NSUInteger)count;
- (NSUInteger)countForObject:(id)object;
- (BOOL)containsObject:(id)object;
- (id)member:(id)object;
- (id)anyObject;
- (NSArray *)allObjects;
- (NSEnumerator *)objectEnumerator;
- (void)addObject:(id)object;
- (void)removeObject:(id)object;
@end

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_fail_lines[8];
static NSInteger g_diag_variadic = -1;
static NSInteger g_diag_copied = -1;
static NSString *g_diag_reverse = nil;
#define check(...) do { \
    if (!(__VA_ARGS__)) { \
        if (g_failures < 8) g_fail_lines[g_failures] = __LINE__; \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

// "Prefix F:0@0" on success; on failure the label also
// lists every failing check line so one gate run names
// all defects, not just the first.
static NSString *gateLabel(NSString *prefix) {
    NSString *label = [NSString stringWithFormat:
        @"%@ F:%ld@%ld", prefix,
        (long)g_failures, (long)g_first_fail];
    for (NSInteger i = 0; i < g_failures && i < 8; i++) {
        label = [label stringByAppendingFormat:
            @",%ld", (long)g_fail_lines[i]];
    }
    if (g_failures > 0) {
        label = [label stringByAppendingFormat:
            @" v=%ld c=%ld r=%@", (long)g_diag_variadic,
            (long)g_diag_copied,
            g_diag_reverse ? g_diag_reverse : @"(nil)"];
    }
    return label;
}

static BOOL gateOrder(NSOrderedSet *set, NSArray *expected) {
    if ([set count] != [expected count]) {
        return NO;
    }
    for (NSUInteger i = 0; i < [expected count]; i++) {
        if (![[set objectAtIndex:i]
                isEqual:[expected objectAtIndex:i]]) {
            return NO;
        }
    }
    return YES;
}

@interface GateOrderedSetViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_mutateButton;
    UIButton *_countedButton;
}
- (void)mutateTapped:(UIButton *)sender;
- (void)countedTapped:(UIButton *)sender;
@end

@implementation GateOrderedSetViewController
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
    [title setText:@"OrderedSet"];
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

    // Constructors dedupe, first occurrence wins.
    NSOrderedSet *set = [NSOrderedSet orderedSetWithArray:
        [NSArray arrayWithObjects:@"b", @"a", @"b", @"c", @"a", nil]];
    check([set count] == 3);
    check(gateOrder(set,
        [NSArray arrayWithObjects:@"b", @"a", @"c", nil]));
    check([[set firstObject] isEqualToString:@"b"]);
    check([[set lastObject] isEqualToString:@"c"]);
    check([set indexOfObject:@"a"] == 1);
    check([set indexOfObject:@"missing"] == NSNotFound);
    check([set indexOfObject:@"b"
        inRange:NSMakeRange(1, 2)] == NSNotFound);
    check([set containsObject:@"c"]);
    check(![set containsObject:@"missing"]);
    check([[set objectAtIndexedSubscript:2] isEqualToString:@"c"]);
    NSOrderedSet *variadic =
        [NSOrderedSet orderedSetWithObjects:@"x", @"y", @"x", nil];
    g_diag_variadic = [variadic count];
    check([variadic count] == 2);
    id raw[4] = {@"p", @"q", @"p", @"r"};
    NSOrderedSet *counted = [[NSOrderedSet alloc]
        initWithObjects:raw count:4];
    check(gateOrder(counted,
        [NSArray arrayWithObjects:@"p", @"q", @"r", nil]));
    NSOrderedSet *copiedItems = [[NSOrderedSet alloc]
        initWithArray:[NSArray arrayWithObjects:@"m", @"m", @"n", nil]
            copyItems:NO];
    g_diag_copied = [copiedItems count];
    check([copiedItems count] == 2);

    // Order-sensitive equality, count hash, subset/intersect.
    NSOrderedSet *same = [NSOrderedSet orderedSetWithArray:
        [NSArray arrayWithObjects:@"b", @"a", @"c", nil]];
    check([set isEqual:same]);
    check([set isEqualToOrderedSet:same]);
    check([set hash] == [same hash]);
    check(![set isEqual:[set reversedOrderedSet]]);
    check(gateOrder([set reversedOrderedSet],
        [NSArray arrayWithObjects:@"c", @"a", @"b", nil]));
    NSOrderedSet *subset =
        [NSOrderedSet orderedSetWithObjects:@"a", @"c", nil];
    check([subset isSubsetOfOrderedSet:set]);
    check(![set isSubsetOfOrderedSet:subset]);
    check([set intersectsOrderedSet:subset]);
    check(![set intersectsOrderedSet:
        [NSOrderedSet orderedSetWithObject:@"missing"]]);
    NSSet *plain = [NSSet setWithArray:
        [NSArray arrayWithObjects:@"a", @"b", @"c", @"d", nil]];
    check([set isSubsetOfSet:plain]);
    check([set intersectsSet:plain]);
    check([[set array] count] == 3);
    check([[set set] count] == 3);
    check([[set set] containsObject:@"a"]);

    // Indexes, subarray, enumerators, block enumeration.
    NSMutableIndexSet *indexes = [NSMutableIndexSet indexSet];
    [indexes addIndex:0];
    [indexes addIndex:2];
    NSArray *picked = [set objectsAtIndexes:indexes];
    check([picked count] == 2);
    check([[picked objectAtIndex:0] isEqualToString:@"b"]);
    check([[picked objectAtIndex:1] isEqualToString:@"c"]);
    NSArray *sub = [set subarrayWithRange:NSMakeRange(1, 2)];
    check([sub count] == 2);
    check([[sub objectAtIndex:0] isEqualToString:@"a"]);
    NSEnumerator *forward = [set objectEnumerator];
    check([[forward nextObject] isEqualToString:@"b"]);
    check([[forward nextObject] isEqualToString:@"a"]);
    check([[forward nextObject] isEqualToString:@"c"]);
    check([forward nextObject] == nil);
    NSEnumerator *reverse = [set reverseObjectEnumerator];
    check([[reverse nextObject] isEqualToString:@"c"]);
    static NSMutableString *seen;
    seen = (NSMutableString *)[NSMutableString string];
    [set enumerateObjectsUsingBlock:
        ^(id object, NSUInteger index, BOOL *stop) {
            [seen appendFormat:@"%lu%@", (unsigned long)index, object];
        }];
    check([seen isEqualToString:@"0b1a2c"]);
    static NSMutableString *seenReverse;
    seenReverse = (NSMutableString *)[NSMutableString string];
    [set enumerateObjectsWithOptions:2
                          usingBlock:
        ^(id object, NSUInteger index, BOOL *stop) {
            [seenReverse appendString:object];
        }];
    g_diag_reverse = seenReverse;
    check([seenReverse isEqualToString:@"cab"]);

    // Adding, description, copy independence.
    check([[set orderedSetByAddingObject:@"a"] count] == 3);
    check(gateOrder([set orderedSetByAddingObject:@"d"],
        [NSArray arrayWithObjects:@"b", @"a", @"c", @"d", nil]));
    check([[set orderedSetByAddingObjectsFromArray:
        [NSArray arrayWithObjects:@"c", @"d", @"d", nil]] count] == 4);
    check([[set description] hasPrefix:@"{("]);
    NSOrderedSet *copy = [set copy];
    check([copy isEqual:set]);
    NSMutableOrderedSet *mutableCopy = [set mutableCopy];
    [mutableCopy addObject:@"d"];
    check([mutableCopy count] == 4);
    check([set count] == 3);
    check([[NSOrderedSet orderedSet] count] == 0);
    check([[NSOrderedSet orderedSet] firstObject] == nil);

    _mutateButton = [self buttonWithTitle:@"Mutate" x:65
        action:@selector(mutateTapped:) inView:view];
    _countedButton = [self buttonWithTitle:@"Counted" x:215
        action:@selector(countedTapped:) inView:view];
    [_stateLabel setText:gateLabel(@"Ordered Ready")];
}
- (void)mutateTapped:(UIButton *)sender {
    check(sender == _mutateButton);
    NSMutableOrderedSet *set = (NSMutableOrderedSet *)[NSMutableOrderedSet
        orderedSetWithArray:
            [NSArray arrayWithObjects:@"b", @"a", @"b", nil]];
    check(gateOrder(set,
        [NSArray arrayWithObjects:@"b", @"a", nil]));
    [set addObject:@"a"];
    check([set count] == 2);
    [set addObject:@"c"];
    [set insertObject:@"z" atIndex:0];
    check(gateOrder(set,
        [NSArray arrayWithObjects:@"z", @"b", @"a", @"c", nil]));
    [set insertObject:@"d" atIndex:[set count]];
    check([[set lastObject] isEqualToString:@"d"]);
    [set setObject:@"y" atIndex:0];
    [set setObject:@"e" atIndex:[set count]];
    check(gateOrder(set, [NSArray arrayWithObjects:
        @"y", @"b", @"a", @"c", @"d", @"e", nil]));
    [set replaceObjectAtIndex:1 withObject:@"x"];
    [set exchangeObjectAtIndex:0 withObjectAtIndex:5];
    check(gateOrder(set, [NSArray arrayWithObjects:
        @"e", @"x", @"a", @"c", @"d", @"y", nil]));
    [set removeObject:@"x"];
    [set removeObjectAtIndex:0];
    check(gateOrder(set,
        [NSArray arrayWithObjects:@"a", @"c", @"d", @"y", nil]));
    NSMutableIndexSet *indexes = [NSMutableIndexSet indexSet];
    [indexes addIndex:1];
    [set insertObjects:[NSArray arrayWithObject:@"m"]
             atIndexes:indexes];
    check(gateOrder(set, [NSArray arrayWithObjects:
        @"a", @"m", @"c", @"d", @"y", nil]));
    [set replaceObjectsAtIndexes:indexes
                     withObjects:[NSArray arrayWithObject:@"n"]];
    check([[set objectAtIndex:1] isEqualToString:@"n"]);
    [set removeObjectsAtIndexes:indexes];
    [set removeObjectsInRange:NSMakeRange(2, 1)];
    check(gateOrder(set,
        [NSArray arrayWithObjects:@"a", @"c", @"y", nil]));

    // Move to the end, set algebra, sort, filter.
    NSMutableOrderedSet *move = (NSMutableOrderedSet *)[NSMutableOrderedSet
        orderedSetWithObjects:@"a", @"b", @"c", @"d", nil];
    check([move count] == 4);
    NSMutableIndexSet *firstTwo = [NSMutableIndexSet indexSet];
    [firstTwo addIndex:0];
    [firstTwo addIndex:1];
    [move moveObjectsAtIndexes:firstTwo toIndex:[move count]];
    check(gateOrder(move,
        [NSArray arrayWithObjects:@"c", @"d", @"a", @"b", nil]));
    [move unionOrderedSet:
        [NSOrderedSet orderedSetWithObjects:@"b", @"e", nil]];
    check(gateOrder(move, [NSArray arrayWithObjects:
        @"c", @"d", @"a", @"b", @"e", nil]));
    [move minusOrderedSet:
        [NSOrderedSet orderedSetWithObject:@"d"]];
    [move intersectOrderedSet:[NSOrderedSet
        orderedSetWithObjects:@"c", @"a", @"e", @"missing", nil]];
    check(gateOrder(move,
        [NSArray arrayWithObjects:@"c", @"a", @"e", nil]));
    [move unionSet:[NSSet setWithObject:@"f"]];
    check([move containsObject:@"f"]);
    [move minusSet:[NSSet setWithObject:@"f"]];
    [move intersectSet:[NSSet setWithArray:
        [NSArray arrayWithObjects:@"c", @"a", @"e", nil]]];
    check([move count] == 3);

    NSMutableOrderedSet *numbers = (NSMutableOrderedSet *)[NSMutableOrderedSet
        orderedSetWithArray:[NSArray arrayWithObjects:
            [NSNumber numberWithInt:3], [NSNumber numberWithInt:1],
            [NSNumber numberWithInt:2], [NSNumber numberWithInt:1],
            nil]];
    check([numbers count] == 3);
    [numbers sortUsingComparator:^NSInteger(id first, id second) {
        return [first compare:second];
    }];
    check([[numbers objectAtIndex:0] intValue] == 1);
    check([[numbers objectAtIndex:2] intValue] == 3);
    [numbers filterUsingPredicate:
        [NSPredicate predicateWithFormat:@"SELF > 1"]];
    check([numbers count] == 2);
    check([[numbers firstObject] intValue] == 2);
    [numbers removeAllObjects];
    check([numbers count] == 0);
    [numbers addObjectsFromArray:[NSArray arrayWithObjects:
        [NSNumber numberWithInt:7], [NSNumber numberWithInt:7], nil]];
    check([numbers count] == 1);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Mutate Done")];
}
- (void)countedTapped:(UIButton *)sender {
    check(sender == _countedButton);
    NSCountedSet *set = [[NSCountedSet alloc] initWithArray:
        [NSArray arrayWithObjects:
            @"a", @"a", @"b", @"a", @"c", @"b", nil]];
    // count is distinct objects; multiplicity is per object.
    check([set count] == 3);
    check([set countForObject:@"a"] == 3);
    check([set countForObject:@"b"] == 2);
    check([set countForObject:@"c"] == 1);
    check([set countForObject:@"missing"] == 0);
    check([set containsObject:@"b"]);
    check([[set member:@"a"] isEqualToString:@"a"]);
    check([set member:@"missing"] == nil);
    check([set anyObject] != nil);
    check([[set allObjects] count] == 3);
    check([[[set objectEnumerator] allObjects] count] == 3);
    check([[set description] hasPrefix:@"{("]);

    [set addObject:@"a"];
    check([set countForObject:@"a"] == 4);
    check([set count] == 3);
    [set addObject:@"d"];
    check([set count] == 4);
    [set removeObject:@"d"];
    check([set count] == 3);
    check(![set containsObject:@"d"]);
    [set removeObject:@"c"];
    check([set countForObject:@"c"] == 0);
    check([set count] == 2);

    // Factories carry multiplicity; equality compares counts.
    NSCountedSet *variadic =
        [NSCountedSet setWithObjects:@"x", @"x", @"y", nil];
    check([variadic count] == 2);
    check([variadic countForObject:@"x"] == 2);
    NSCountedSet *same = [NSCountedSet setWithArray:
        [NSArray arrayWithObjects:@"y", @"x", @"x", nil]];
    check([variadic isEqual:same]);
    check([variadic hash] == [same hash]);
    NSCountedSet *different = [NSCountedSet setWithArray:
        [NSArray arrayWithObjects:@"x", @"y", nil]];
    check(![variadic isEqual:different]);
    check([[NSCountedSet setWithObject:@"only"] count] == 1);
    check([[NSCountedSet set] count] == 0);
    NSCountedSet *fromSet = [NSCountedSet setWithSet:
        [NSSet setWithArray:
            [NSArray arrayWithObjects:@"p", @"q", nil]]];
    check([fromSet count] == 2);
    check([fromSet countForObject:@"p"] == 1);
    NSCountedSet *copy = [variadic copy];
    check([copy isEqual:variadic]);
    [copy addObject:@"x"];
    check([copy countForObject:@"x"] == 3);
    check([variadic countForObject:@"x"] == 2);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Counted Done")];
}
@end

@interface GateOrderedSetAppDelegate : NSObject {
    UIWindow *_window;
    GateOrderedSetViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateOrderedSetAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateOrderedSetViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateOrderedSetAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
