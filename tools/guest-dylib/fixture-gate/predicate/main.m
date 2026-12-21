// App-gate fixture: Predicate. The NSPredicate,
// NSCompoundPredicate, NSComparisonPredicate and
// NSSortDescriptor shape real utility apps use to filter and
// sort model objects: format predicates with %@/%K
// arguments, [cd] options, IN/BETWEEN/ANY, $variable
// substitution, compound and comparison introspection,
// filteredArrayUsingPredicate:, and sort descriptors with a
// nil key, keyPath init, a custom selector, missing key
// values, reversal and value equality. Host checks exact
// labels plus swatch pixels (red ready, green sort, blue
// filter). Every value is fixed.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSArray (GatePredicate)
- (NSArray *)filteredArrayUsingPredicate:(id)predicate;
- (NSArray *)sortedArrayUsingDescriptors:(NSArray *)descriptors;
@end

@interface NSMutableArray (GatePredicate)
- (void)filterUsingPredicate:(id)predicate;
- (void)sortUsingDescriptors:(NSArray *)descriptors;
@end

@interface NSSet : NSObject
+ (NSSet *)setWithObjects:(id)firstObject, ...;
- (NSUInteger)count;
- (BOOL)containsObject:(id)object;
- (NSSet *)filteredSetUsingPredicate:(id)predicate;
- (NSArray *)sortedArrayUsingDescriptors:(NSArray *)descriptors;
@end

@interface NSPredicate : NSObject
+ (NSPredicate *)predicateWithFormat:(NSString *)format, ...;
+ (NSPredicate *)predicateWithFormat:(NSString *)format
                       argumentArray:(NSArray *)arguments;
+ (NSPredicate *)predicateWithValue:(BOOL)value;
- (id)initWithFormat:(NSString *)format
       argumentArray:(NSArray *)arguments;
- (id)initWithValue:(BOOL)value;
- (BOOL)evaluateWithObject:(id)object;
- (BOOL)evaluateWithObject:(id)object
     substitutionVariables:(NSDictionary *)variables;
- (NSString *)predicateFormat;
- (NSPredicate *)predicateWithSubstitutionVariables:
    (NSDictionary *)variables;
- (void)allowEvaluation;
@end

@interface NSCompoundPredicate : NSPredicate
+ (NSCompoundPredicate *)andPredicateWithSubpredicates:
    (NSArray *)subpredicates;
+ (NSCompoundPredicate *)orPredicateWithSubpredicates:
    (NSArray *)subpredicates;
+ (NSCompoundPredicate *)notPredicateWithSubpredicate:
    (NSPredicate *)predicate;
- (NSUInteger)compoundPredicateType;
- (NSArray *)subpredicates;
@end

@interface NSComparisonPredicate : NSPredicate
- (id)leftExpression;
- (id)rightExpression;
- (NSUInteger)comparisonPredicateModifier;
- (NSUInteger)predicateOperatorType;
- (NSUInteger)options;
@end

@interface NSExpression : NSObject
- (NSString *)keyPath;
- (id)constantValue;
@end

@interface NSSortDescriptor : NSObject
+ (NSSortDescriptor *)sortDescriptorWithKey:(NSString *)key
                                  ascending:(BOOL)ascending;
+ (NSSortDescriptor *)sortDescriptorWithKey:(NSString *)key
                                  ascending:(BOOL)ascending
                                   selector:(SEL)selector;
- (id)initWithKey:(NSString *)key ascending:(BOOL)ascending;
- (id)initWithKeyPath:(NSString *)keyPath
            ascending:(BOOL)ascending;
- (NSString *)key;
- (NSString *)keyPath;
- (BOOL)ascending;
- (SEL)selector;
- (id)reversedSortDescriptor;
- (NSInteger)compareObject:(id)object toObject:(id)other;
- (void)allowEvaluation;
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

static NSDictionary *gatePerson(NSString *name, NSInteger age,
                                NSArray *tags) {
    return [NSDictionary dictionaryWithObjectsAndKeys:
        name, @"name",
        [NSNumber numberWithInteger:age], @"age",
        tags, @"tags",
        nil];
}

static NSArray *gatePeople(void) {
    return [NSArray arrayWithObjects:
        gatePerson(@"Café Central", 34,
            [NSArray arrayWithObjects:@"food", @"wifi", nil]),
        gatePerson(@"bob", 17,
            [NSArray arrayWithObjects:@"school", nil]),
        gatePerson(@"Alice", 28,
            [NSArray arrayWithObjects:@"food", @"work", nil]),
        gatePerson(@"alice", 28,
            [NSArray arrayWithObjects:@"gym", nil]),
        nil];
}

@interface GatePredicateViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIButton *_sortButton;
    UIButton *_filterButton;
}
- (void)sortTapped:(UIButton *)sender;
- (void)filterTapped:(UIButton *)sender;
@end

@implementation GatePredicateViewController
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
    [title setText:@"Predicate"];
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

    _sortButton = [self buttonWithTitle:@"Sort" x:60
        action:@selector(sortTapped:) inView:view];
    _filterButton = [self buttonWithTitle:@"Filter" x:220
        action:@selector(filterTapped:) inView:view];

    NSArray *people = gatePeople();
    NSDictionary *cafe = [people objectAtIndex:0];
    NSDictionary *bob = [people objectAtIndex:1];

    // Format predicates: key comparison, [cd] with an
    // argument array through the initializer, %K key
    // substitution, IN and BETWEEN collections, ANY over a
    // to-many key.
    NSPredicate *adults = [NSPredicate
        predicateWithFormat:@"age >= 18"];
    check([adults evaluateWithObject:cafe]);
    check(![adults evaluateWithObject:bob]);
    check([[people filteredArrayUsingPredicate:adults] count] == 3);

    NSPredicate *cafePrefix = [[NSPredicate alloc]
        initWithFormat:@"name BEGINSWITH[cd] %@"
         argumentArray:[NSArray arrayWithObject:@"cafe"]];
    check([cafePrefix evaluateWithObject:cafe]);
    check(![cafePrefix evaluateWithObject:bob]);
    check([[cafePrefix predicateFormat]
        containsString:@"BEGINSWITH[cd]"]);
    check([[cafePrefix description]
        isEqualToString:[cafePrefix predicateFormat]]);
    [cafePrefix allowEvaluation];

    NSPredicate *byKey = [NSPredicate
        predicateWithFormat:@"%K == %@", @"name", @"bob"];
    check([byKey evaluateWithObject:bob]);
    check(![byKey evaluateWithObject:cafe]);

    NSPredicate *ages = [NSPredicate
        predicateWithFormat:@"age IN {17, 28}"];
    check([[people filteredArrayUsingPredicate:ages] count] == 3);
    NSPredicate *between = [NSPredicate
        predicateWithFormat:@"age BETWEEN {18, 30}"];
    check([[people filteredArrayUsingPredicate:between] count] == 2);
    NSPredicate *food = [NSPredicate
        predicateWithFormat:@"ANY tags == 'food'"];
    check([[people filteredArrayUsingPredicate:food] count] == 2);
    NSPredicate *selfCheck = [NSPredicate
        predicateWithFormat:@"SELF > 2"];
    check([selfCheck evaluateWithObject:
        [NSNumber numberWithInt:3]]);
    check(![selfCheck evaluateWithObject:
        [NSNumber numberWithInt:1]]);

    // Value predicate through both entry points.
    check([[[NSPredicate alloc] initWithValue:YES]
        evaluateWithObject:bob]);
    check(![[NSPredicate predicateWithValue:NO]
        evaluateWithObject:bob]);
    check([[[NSPredicate predicateWithValue:YES] predicateFormat]
        isEqualToString:@"TRUEPREDICATE"]);

    // Comparison introspection: left key path, operator
    // type (BEGINSWITH is 8), options ([cd] is 3).
    NSComparisonPredicate *comparison =
        (NSComparisonPredicate *)cafePrefix;
    check([comparison isKindOfClass:
        [NSComparisonPredicate class]]);
    check([[[comparison leftExpression] keyPath]
        isEqualToString:@"name"]);
    check([comparison predicateOperatorType] == 8);
    check([comparison options] == 3);
    check([comparison comparisonPredicateModifier] == 0);

    [_stateLabel setText:gateLabel(@"Predicate Ready")];
}

- (void)sortTapped:(UIButton *)sender {
    NSArray *people = gatePeople();

    // Nil key compares the objects themselves; key and
    // keyPath are nil; reversed flips the order.
    NSSortDescriptor *nilKey = [NSSortDescriptor
        sortDescriptorWithKey:nil ascending:YES];
    check([nilKey key] == nil);
    check([nilKey keyPath] == nil);
    check([nilKey ascending]);
    [nilKey allowEvaluation];
    NSArray *words = [NSArray arrayWithObjects:
        @"pear", @"apple", @"kiwi", nil];
    NSArray *sorted = [words sortedArrayUsingDescriptors:
        [NSArray arrayWithObject:nilKey]];
    check([[sorted objectAtIndex:0] isEqualToString:@"apple"]);
    check([[sorted objectAtIndex:2] isEqualToString:@"pear"]);
    check([nilKey compareObject:@"apple" toObject:@"pear"] < 0);
    check([[nilKey reversedSortDescriptor] ascending] == NO);
    sorted = [words sortedArrayUsingDescriptors:
        [NSArray arrayWithObject:[nilKey reversedSortDescriptor]]];
    check([[sorted objectAtIndex:0] isEqualToString:@"pear"]);

    // Multi-key: age ascending, then name case-insensitive
    // through a custom selector. The two 28-year-olds order
    // Alice before alice only if the second descriptor runs.
    NSSortDescriptor *byAge = [[NSSortDescriptor alloc]
        initWithKeyPath:@"age" ascending:YES];
    check([[byAge keyPath] isEqualToString:@"age"]);
    check([[byAge key] isEqualToString:@"age"]);
    NSSortDescriptor *byName = [NSSortDescriptor
        sortDescriptorWithKey:@"name" ascending:YES
                     selector:@selector(caseInsensitiveCompare:)];
    sorted = [people sortedArrayUsingDescriptors:
        [NSArray arrayWithObjects:byAge, byName, nil]];
    check([[[sorted objectAtIndex:0] objectForKey:@"name"]
        isEqualToString:@"bob"]);
    check([[[sorted objectAtIndex:3] objectForKey:@"name"]
        isEqualToString:@"Café Central"]);

    // Value equality and hash: an explicit compare: equals
    // the default selector.
    NSSortDescriptor *plain = [NSSortDescriptor
        sortDescriptorWithKey:@"age" ascending:YES];
    NSSortDescriptor *explicit = [NSSortDescriptor
        sortDescriptorWithKey:@"age" ascending:YES
                     selector:@selector(compare:)];
    check([plain isEqual:explicit]);
    check([plain hash] == [explicit hash]);
    check(![plain isEqual:byName]);

    // A missing key value sorts first ascending.
    NSDictionary *unnamed = [NSDictionary
        dictionaryWithObject:[NSNumber numberWithInt:3]
                      forKey:@"age"];
    NSArray *mixed = [NSArray arrayWithObjects:
        [people objectAtIndex:1], unnamed, nil];
    sorted = [mixed sortedArrayUsingDescriptors:
        [NSArray arrayWithObject:
            [NSSortDescriptor sortDescriptorWithKey:@"name"
                                          ascending:YES]]];
    check([sorted objectAtIndex:0] == unnamed);

    // In-place mutable sort.
    NSMutableArray *mutable =
        [NSMutableArray arrayWithArray:words];
    [mutable sortUsingDescriptors:
        [NSArray arrayWithObject:nilKey]];
    check([[mutable objectAtIndex:0] isEqualToString:@"apple"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Sort Done")];
}

- (void)filterTapped:(UIButton *)sender {
    NSArray *people = gatePeople();
    NSDictionary *cafe = [people objectAtIndex:0];
    NSDictionary *bob = [people objectAtIndex:1];

    // Compound predicates and their introspection:
    // AND is type 1, OR is 2, NOT is 0.
    NSPredicate *adult = [NSPredicate
        predicateWithFormat:@"age >= 18"];
    NSPredicate *food = [NSPredicate
        predicateWithFormat:@"ANY tags == 'food'"];
    NSCompoundPredicate *both = [NSCompoundPredicate
        andPredicateWithSubpredicates:
            [NSArray arrayWithObjects:adult, food, nil]];
    check([both compoundPredicateType] == 1);
    check([[both subpredicates] count] == 2);
    check([[people filteredArrayUsingPredicate:both] count] == 2);
    NSCompoundPredicate *either = [NSCompoundPredicate
        orPredicateWithSubpredicates:
            [NSArray arrayWithObjects:
                [NSPredicate predicateWithFormat:@"age < 18"],
                food, nil]];
    check([either compoundPredicateType] == 2);
    check([[people filteredArrayUsingPredicate:either] count] == 3);
    NSCompoundPredicate *negated = [NSCompoundPredicate
        notPredicateWithSubpredicate:adult];
    check([negated compoundPredicateType] == 0);
    check([negated evaluateWithObject:bob]);
    check(![negated evaluateWithObject:cafe]);

    // $variable substitution, both at evaluation time and
    // baked into a new predicate.
    NSPredicate *template = [NSPredicate
        predicateWithFormat:@"age > $minimum"];
    NSDictionary *vars = [NSDictionary
        dictionaryWithObject:[NSNumber numberWithInt:30]
                      forKey:@"minimum"];
    check([template evaluateWithObject:cafe
                 substitutionVariables:vars]);
    check(![template evaluateWithObject:bob
                  substitutionVariables:vars]);
    NSPredicate *baked =
        [template predicateWithSubstitutionVariables:vars];
    check([baked evaluateWithObject:cafe]);
    check(![baked evaluateWithObject:bob]);

    // In-place mutable filter and set filtering.
    NSMutableArray *mutable =
        [NSMutableArray arrayWithArray:people];
    [mutable filterUsingPredicate:adult];
    check([mutable count] == 3);
    NSSet *set = [NSSet setWithObjects:
        [NSNumber numberWithInt:1],
        [NSNumber numberWithInt:5],
        [NSNumber numberWithInt:9], nil];
    NSSet *big = [set filteredSetUsingPredicate:
        [NSPredicate predicateWithFormat:@"SELF > 4"]];
    check([big count] == 2);
    check([big containsObject:[NSNumber numberWithInt:9]]);
    NSArray *setSorted = [set sortedArrayUsingDescriptors:
        [NSArray arrayWithObject:[NSSortDescriptor
            sortDescriptorWithKey:nil ascending:NO]]];
    check([[setSorted objectAtIndex:0] intValue] == 9);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Filter Done")];
}
@end

@interface GatePredicateAppDelegate : NSObject {
    UIWindow *_window;
    GatePredicateViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GatePredicateAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GatePredicateViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GatePredicateAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
