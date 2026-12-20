// App-gate fixture: IndexSet. The NSIndexSet and
// NSMutableIndexSet shape real apps use for section and
// item selection: range and single constructors, boundary
// queries with NSNotFound, contains/intersects/count in
// range, equality with range hash, description ranges,
// getIndexes:maxCount:inIndexRange: draining through the
// in/out range pointer, block enumeration forward/reverse/
// in-range with stop, ranges enumeration clipped to a
// range, passing-test queries, fast enumeration of
// NSNumber, mutable add/remove/shift (negative shift
// removes below the start), copy independence, and host
// interop: a guest set driving objectsAtIndexes: and
// insertObjects:atIndexes:, plus a host-created set from
// indexesOfObjectsPassingTest: answering the same surface.
// Host checks exact labels plus swatch pixels (red ready,
// green mutate, blue ranges). Every value is fixed.
#import "GuestUIKit.h"

#ifndef NSUIntegerMax
#define NSUIntegerMax ((NSUInteger)-1)
#endif

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSOrderedSet : NSObject
+ (NSOrderedSet *)orderedSetWithArray:(NSArray *)array;
- (NSArray *)objectsAtIndexes:(NSIndexSet *)indexes;
- (NSIndexSet *)indexesOfObjectsPassingTest:
    (BOOL (^)(id object, NSUInteger index, BOOL *stop))predicate;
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

static BOOL gateIndexes(NSIndexSet *set, NSUInteger *expected,
                        NSUInteger count) {
    if ([set count] != count) {
        return NO;
    }
    NSUInteger buffer[16];
    NSRange range = NSMakeRange(0, NSUIntegerMax);
    NSUInteger copied = [set getIndexes:buffer
                               maxCount:16
                           inIndexRange:&range];
    if (copied != count) {
        return NO;
    }
    for (NSUInteger i = 0; i < count; i++) {
        if (buffer[i] != expected[i]) {
            return NO;
        }
    }
    return YES;
}

@interface GateIndexSetViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_mutateButton;
    UIButton *_rangesButton;
}
- (void)mutateTapped:(UIButton *)sender;
- (void)rangesTapped:(UIButton *)sender;
@end

@implementation GateIndexSetViewController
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
    [title setText:@"IndexSet"];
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

    // Constructors and boundary queries. Set is {2,3,4,7}.
    NSMutableIndexSet *set = [NSMutableIndexSet
        indexSetWithIndexesInRange:NSMakeRange(2, 3)];
    [set addIndex:7];
    [set addIndex:7];
    check([set count] == 4);
    check([set firstIndex] == 2);
    check([set lastIndex] == 7);
    check([set containsIndex:3]);
    check(![set containsIndex:5]);
    check([set indexGreaterThanIndex:4] == 7);
    check([set indexGreaterThanIndex:7] == NSNotFound);
    check([set indexGreaterThanOrEqualToIndex:4] == 4);
    check([set indexGreaterThanOrEqualToIndex:5] == 7);
    check([set indexLessThanIndex:7] == 4);
    check([set indexLessThanIndex:2] == NSNotFound);
    check([set indexLessThanOrEqualToIndex:6] == 4);
    check([set indexLessThanOrEqualToIndex:2] == 2);
    check([[NSIndexSet indexSet] count] == 0);
    check([[NSIndexSet indexSet] firstIndex] == NSNotFound);
    check([[NSIndexSet indexSetWithIndex:9] lastIndex] == 9);
    check([[[NSIndexSet alloc] initWithIndexSet:set] count] == 4);

    // Range queries, including a range ending at the max.
    check([set containsIndexesInRange:NSMakeRange(2, 3)]);
    check(![set containsIndexesInRange:NSMakeRange(2, 4)]);
    check([set containsIndexes:
        [NSIndexSet indexSetWithIndexesInRange:NSMakeRange(3, 2)]]);
    check(![set containsIndexes:[NSIndexSet indexSetWithIndex:5]]);
    check([set intersectsIndexesInRange:NSMakeRange(5, 3)]);
    check(![set intersectsIndexesInRange:NSMakeRange(5, 2)]);
    check([set countOfIndexesInRange:NSMakeRange(3, 4)] == 2);
    check([set countOfIndexesInRange:
        NSMakeRange(0, NSUIntegerMax)] == 4);

    // Equality, hash, description ranges.
    NSMutableIndexSet *same = [NSMutableIndexSet
        indexSetWithIndexesInRange:NSMakeRange(2, 3)];
    [same addIndex:7];
    check([set isEqual:same]);
    check([set isEqualToIndexSet:same]);
    check([set hash] == [same hash]);
    check(![set isEqual:[NSIndexSet indexSetWithIndex:2]]);
    check(![set isEqual:@"2,3,4,7"]);
    NSString *description = [set description];
    check([description rangeOfString:
        @"number of indexes: 4 (in 2 ranges)"].location != NSNotFound);
    check([description rangeOfString:
        @"indexes: (2-4 7)"].location != NSNotFound);

    // getIndexes drains through the in/out range pointer.
    NSUInteger buffer[2];
    NSRange range = NSMakeRange(0, NSUIntegerMax);
    check([set getIndexes:buffer maxCount:2 inIndexRange:&range] == 2);
    check(buffer[0] == 2 && buffer[1] == 3);
    check(range.location == 4);
    check([set getIndexes:buffer maxCount:2 inIndexRange:&range] == 2);
    check(buffer[0] == 4 && buffer[1] == 7);
    check([set getIndexes:buffer maxCount:2 inIndexRange:&range] == 0);
    check(range.location == NSNotFound && range.length == 0);
    NSUInteger all[4];
    check([set getIndexes:all maxCount:4 inIndexRange:(NSRange *)0] == 4);
    check(all[3] == 7);
    NSRange bounded = NSMakeRange(3, 3);
    check([set getIndexes:all maxCount:4 inIndexRange:&bounded] == 2);
    check(all[0] == 3 && all[1] == 4);

    // Block enumeration: forward, reverse, in-range, stop.
    static NSMutableString *seen;
    seen = (NSMutableString *)[NSMutableString string];
    [set enumerateIndexesUsingBlock:^(NSUInteger index, BOOL *stop) {
        [seen appendFormat:@"%lu,", (unsigned long)index];
    }];
    check([seen isEqualToString:@"2,3,4,7,"]);
    static NSMutableString *seenReverse;
    seenReverse = (NSMutableString *)[NSMutableString string];
    [set enumerateIndexesWithOptions:2
                          usingBlock:^(NSUInteger index, BOOL *stop) {
        [seenReverse appendFormat:@"%lu,", (unsigned long)index];
    }];
    check([seenReverse isEqualToString:@"7,4,3,2,"]);
    static NSMutableString *seenRange;
    seenRange = (NSMutableString *)[NSMutableString string];
    [set enumerateIndexesInRange:NSMakeRange(3, 4)
                         options:2
                      usingBlock:^(NSUInteger index, BOOL *stop) {
        [seenRange appendFormat:@"%lu,", (unsigned long)index];
    }];
    check([seenRange isEqualToString:@"4,3,"]);
    static NSMutableString *seenStop;
    seenStop = (NSMutableString *)[NSMutableString string];
    [set enumerateIndexesUsingBlock:^(NSUInteger index, BOOL *stop) {
        [seenStop appendFormat:@"%lu,", (unsigned long)index];
        *stop = YES;
    }];
    check([seenStop isEqualToString:@"2,"]);

    // Passing-test queries, reverse and in-range forms.
    check([set indexPassingTest:
        ^BOOL(NSUInteger index, BOOL *stop) {
            return index > 3;
        }] == 4);
    check([set indexPassingTest:
        ^BOOL(NSUInteger index, BOOL *stop) {
            return index > 100;
        }] == NSNotFound);
    check([set indexWithOptions:2
                    passingTest:^BOOL(NSUInteger index, BOOL *stop) {
                        return index < 7;
                    }] == 4);
    check([set indexInRange:NSMakeRange(0, 4)
                    options:0
                passingTest:^BOOL(NSUInteger index, BOOL *stop) {
                    return index > 3;
                }] == NSNotFound);
    NSUInteger evens[2] = {2, 4};
    check(gateIndexes([set indexesPassingTest:
        ^BOOL(NSUInteger index, BOOL *stop) {
            return index % 2 == 0;
        }], evens, 2));
    NSUInteger odds[2] = {3, 7};
    check(gateIndexes([set indexesWithOptions:2
                                  passingTest:
        ^BOOL(NSUInteger index, BOOL *stop) {
            return index % 2 == 1;
        }], odds, 2));
    NSUInteger inRange[2] = {3, 4};
    check(gateIndexes([set indexesInRange:NSMakeRange(3, 2)
                                   options:0
                               passingTest:
        ^BOOL(NSUInteger index, BOOL *stop) {
            return YES;
        }], inRange, 2));

    // Fast enumeration yields NSNumber in index order.
    static NSMutableString *seenFast;
    seenFast = (NSMutableString *)[NSMutableString string];
    for (NSNumber *number in set) {
        [seenFast appendFormat:@"%lu,",
            (unsigned long)[number unsignedIntegerValue]];
    }
    check([seenFast isEqualToString:@"2,3,4,7,"]);

    _mutateButton = [self buttonWithTitle:@"Mutate" x:65
        action:@selector(mutateTapped:) inView:view];
    _rangesButton = [self buttonWithTitle:@"Ranges" x:215
        action:@selector(rangesTapped:) inView:view];
    [_stateLabel setText:gateLabel(@"Index Ready")];
}
- (void)mutateTapped:(UIButton *)sender {
    check(sender == _mutateButton);
    NSMutableIndexSet *set = [NSMutableIndexSet indexSet];
    [set addIndexesInRange:NSMakeRange(1, 3)];
    [set addIndexes:[NSIndexSet indexSetWithIndex:10]];
    NSUInteger first[4] = {1, 2, 3, 10};
    check(gateIndexes(set, first, 4));
    [set removeIndex:2];
    [set removeIndexes:[NSIndexSet indexSetWithIndex:10]];
    NSUInteger second[2] = {1, 3};
    check(gateIndexes(set, second, 2));
    [set addIndexesInRange:NSMakeRange(5, 3)];
    [set removeIndexesInRange:NSMakeRange(6, 2)];
    NSUInteger third[3] = {1, 3, 5};
    check(gateIndexes(set, third, 3));

    // Positive shift merges; negative shift removes the
    // indexes that would land below the starting index.
    NSMutableIndexSet *shifted = [NSMutableIndexSet
        indexSetWithIndexesInRange:NSMakeRange(5, 3)];
    [shifted shiftIndexesStartingAtIndex:5 by:-2];
    NSUInteger shiftedExpected[1] = {5};
    check(gateIndexes(shifted, shiftedExpected, 1));
    NSMutableIndexSet *grown = [NSMutableIndexSet
        indexSetWithIndexesInRange:NSMakeRange(0, 3)];
    [grown shiftIndexesStartingAtIndex:1 by:2];
    NSUInteger grownExpected[3] = {0, 3, 4};
    check(gateIndexes(grown, grownExpected, 3));
    [grown removeAllIndexes];
    check([grown count] == 0);
    check([grown firstIndex] == NSNotFound);

    // Copy is immutable and independent; mutableCopy is not.
    NSIndexSet *copy = [set copy];
    check([copy isEqual:set]);
    NSMutableIndexSet *mutableCopy = [set mutableCopy];
    [mutableCopy addIndex:99];
    check([mutableCopy count] == 4);
    check([set count] == 3);
    check([copy count] == 3);

    // A guest set drives host consumers, and stays fresh
    // after mutation between host calls.
    NSArray *letters = [NSArray arrayWithObjects:
        @"a", @"b", @"c", @"d", nil];
    NSMutableIndexSet *pick = [NSMutableIndexSet indexSet];
    [pick addIndex:0];
    [pick addIndex:2];
    NSArray *picked = [letters objectsAtIndexes:pick];
    check([picked count] == 2);
    check([[picked objectAtIndex:0] isEqualToString:@"a"]);
    check([[picked objectAtIndex:1] isEqualToString:@"c"]);
    [pick addIndex:3];
    picked = [letters objectsAtIndexes:pick];
    check([picked count] == 3);
    check([[picked objectAtIndex:2] isEqualToString:@"d"]);
    NSMutableArray *inserted = (NSMutableArray *)[NSMutableArray arrayWithObjects:
        @"a", @"c", nil];
    NSMutableIndexSet *at = [NSMutableIndexSet indexSetWithIndex:1];
    [inserted insertObjects:[NSArray arrayWithObject:@"b"]
                  atIndexes:at];
    check([inserted count] == 3);
    check([[inserted objectAtIndex:1] isEqualToString:@"b"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Mutate Done")];
}
- (void)rangesTapped:(UIButton *)sender {
    check(sender == _rangesButton);
    NSMutableIndexSet *set = [NSMutableIndexSet
        indexSetWithIndexesInRange:NSMakeRange(2, 3)];
    [set addIndexesInRange:NSMakeRange(7, 2)];

    // Coalesced ranges, reverse, and clipped to a range.
    static NSMutableString *seen;
    seen = (NSMutableString *)[NSMutableString string];
    [set enumerateRangesUsingBlock:^(NSRange range, BOOL *stop) {
        [seen appendFormat:@"%lu+%lu,",
            (unsigned long)range.location,
            (unsigned long)range.length];
    }];
    check([seen isEqualToString:@"2+3,7+2,"]);
    static NSMutableString *seenReverse;
    seenReverse = (NSMutableString *)[NSMutableString string];
    [set enumerateRangesWithOptions:2
                         usingBlock:^(NSRange range, BOOL *stop) {
        [seenReverse appendFormat:@"%lu+%lu,",
            (unsigned long)range.location,
            (unsigned long)range.length];
    }];
    check([seenReverse isEqualToString:@"7+2,2+3,"]);
    static NSMutableString *seenClipped;
    seenClipped = (NSMutableString *)[NSMutableString string];
    [set enumerateRangesInRange:NSMakeRange(3, 5)
                        options:0
                     usingBlock:^(NSRange range, BOOL *stop) {
        [seenClipped appendFormat:@"%lu+%lu,",
            (unsigned long)range.location,
            (unsigned long)range.length];
    }];
    check([seenClipped isEqualToString:@"3+2,7+1,"]);

    // A host-created set answers the same surface: drain,
    // enumerate, ranges in range, fast enumeration, hash.
    NSOrderedSet *ordered = [NSOrderedSet orderedSetWithArray:
        [NSArray arrayWithObjects:
            @"a", @"b", @"c", @"d", @"e", @"f", @"g", @"h", nil]];
    NSIndexSet *host = [ordered indexesOfObjectsPassingTest:
        ^BOOL(id object, NSUInteger index, BOOL *stop) {
            return index == 2 || index == 3 || index == 4 ||
                   index == 7;
        }];
    check([host count] == 4);
    check([host firstIndex] == 2);
    check([host lastIndex] == 7);
    check([host containsIndex:4]);
    check(![host containsIndex:5]);
    NSUInteger expected[4] = {2, 3, 4, 7};
    check(gateIndexes(host, expected, 4));
    NSMutableIndexSet *guestSame = [NSMutableIndexSet
        indexSetWithIndexesInRange:NSMakeRange(2, 3)];
    [guestSame addIndex:7];
    check([host hash] == [guestSame hash]);
    check([host isEqual:guestSame]);
    static NSMutableString *seenHost;
    seenHost = (NSMutableString *)[NSMutableString string];
    [host enumerateIndexesInRange:NSMakeRange(3, 4)
                          options:2
                       usingBlock:^(NSUInteger index, BOOL *stop) {
        [seenHost appendFormat:@"%lu,", (unsigned long)index];
    }];
    check([seenHost isEqualToString:@"4,3,"]);
    static NSMutableString *seenHostRanges;
    seenHostRanges = (NSMutableString *)[NSMutableString string];
    [host enumerateRangesInRange:NSMakeRange(3, 5)
                         options:0
                      usingBlock:^(NSRange range, BOOL *stop) {
        [seenHostRanges appendFormat:@"%lu+%lu,",
            (unsigned long)range.location,
            (unsigned long)range.length];
    }];
    check([seenHostRanges isEqualToString:@"3+2,7+1,"]);
    check([host indexPassingTest:
        ^BOOL(NSUInteger index, BOOL *stop) {
            return index > 100;
        }] == NSNotFound);
    static NSMutableString *seenHostFast;
    seenHostFast = (NSMutableString *)[NSMutableString string];
    for (NSNumber *number in host) {
        [seenHostFast appendFormat:@"%lu,",
            (unsigned long)[number unsignedIntegerValue]];
    }
    check([seenHostFast isEqualToString:@"2,3,4,7,"]);
    NSString *hostDescription = [host description];
    check([hostDescription rangeOfString:
        @"number of indexes: 4 (in 2 ranges)"].location != NSNotFound);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Ranges Done")];
}
@end

@interface GateIndexSetAppDelegate : NSObject {
    UIWindow *_window;
    GateIndexSetViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateIndexSetAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateIndexSetViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateIndexSetAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
