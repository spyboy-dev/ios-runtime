// App-gate fixture: Collection. UICollectionView with a
// flow layout (item 110x80, spacing 10, section inset 10,
// header 370x30), frame 0,110,390,360. Section 0 has six
// items in two rows (centers x 65/185/305, y 190/280),
// section 1 three items in one row (y 410); each section
// gets a supplementary header label. The gate taps items:
// didSelect flips the status label, the Locked item is
// vetoed by shouldSelect, switching selection in single
// mode fires didDeselect for the previous item, Clear
// deselects programmatically with no delegate calls, and
// Multi turns on allowsMultipleSelection so two items
// stay selected and tapping a selected item deselects
// it. Guest side checks sender identity,
// indexPathsForSelectedItems, cell selected state,
// layout attribute frames, and content size.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateCollectionCell : UICollectionViewCell {
    UILabel *_label;
}
- (void)setName:(NSString *)name;
@end

@implementation GateCollectionCell
- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    [self setBackgroundColor:[UIColor lightGrayColor]];
    UIView *selected = [[UIView alloc] initWithFrame:[self bounds]];
    [selected setBackgroundColor:[UIColor systemBlueColor]];
    [self setSelectedBackgroundView:selected];
    _label = [[UILabel alloc] initWithFrame:[self bounds]];
    [_label setFont:[UIFont systemFontOfSize:16]];
    [_label setTextAlignment:NSTextAlignmentCenter];
    [[self contentView] addSubview:_label];
    return self;
}
- (void)layoutSubviews {
    [super layoutSubviews];
    [_label setFrame:[self bounds]];
}
- (void)setName:(NSString *)name {
    [_label setText:name];
}
@end

@interface GateCollectionHeader : UICollectionReusableView {
    UILabel *_label;
}
- (void)setTitle:(NSString *)title;
@end

@implementation GateCollectionHeader
- (id)initWithFrame:(CGRect)frame {
    self = [super initWithFrame:frame];
    if (!self) {
        return nil;
    }
    _label = [[UILabel alloc] initWithFrame:[self bounds]];
    [_label setFont:[UIFont boldSystemFontOfSize:16]];
    [self addSubview:_label];
    return self;
}
- (void)layoutSubviews {
    [super layoutSubviews];
    [_label setFrame:[self bounds]];
}
- (void)setTitle:(NSString *)title {
    [_label setText:title];
}
@end

@interface GateCollectionViewController : UIViewController
    <UICollectionViewDataSource, UICollectionViewDelegate> {
    UICollectionView *_collection;
    UILabel *_statusLabel;
    UILabel *_eventsLabel;
    UILabel *_modeLabel;
    NSArray *_sections;
    NSInteger _selects;
    NSInteger _deselects;
    NSInteger _vetoes;
    NSInteger _willDisplay;
}
- (void)clearSelection:(UIButton *)sender;
- (void)toggleMulti:(UIButton *)sender;
@end

@implementation GateCollectionViewController
- (NSString *)nameAtIndexPath:(NSIndexPath *)indexPath {
    return [[_sections objectAtIndex:[indexPath section]]
        objectAtIndex:[indexPath item]];
}
- (void)refreshLabels {
    NSArray *selected = [_collection indexPathsForSelectedItems];
    NSMutableArray *paths = [NSMutableArray arrayWithArray:selected];
    for (NSUInteger i = 0; i < [paths count]; i++) {
        for (NSUInteger j = i + 1; j < [paths count]; j++) {
            NSIndexPath *a = [paths objectAtIndex:i];
            NSIndexPath *b = [paths objectAtIndex:j];
            if ([b section] * 100 + [b item] <
                [a section] * 100 + [a item]) {
                [paths replaceObjectAtIndex:i withObject:b];
                [paths replaceObjectAtIndex:j withObject:a];
            }
        }
    }
    if ([paths count] == 0) {
        [_statusLabel setText:@"Picked: none"];
    } else {
        NSMutableString *text = [NSMutableString stringWithString:@"Picked: "];
        for (NSUInteger i = 0; i < [paths count]; i++) {
            NSIndexPath *path = [paths objectAtIndex:i];
            if (i > 0) {
                [text appendString:@"+"];
            }
            [text appendFormat:@"%@ s%ldi%ld",
                [self nameAtIndexPath:path],
                (long)[path section], (long)[path item]];
        }
        [_statusLabel setText:text];
    }
    [_eventsLabel setText:[NSString stringWithFormat:
        @"Events: sel%ld desel%ld veto%ld",
        (long)_selects, (long)_deselects, (long)_vetoes]];
    [_modeLabel setText:[_collection allowsMultipleSelection]
        ? @"Mode: multi" : @"Mode: single"];
}
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Pick a color"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _sections = [NSArray arrayWithObjects:
        [NSArray arrayWithObjects:@"Red", @"Orange", @"Yellow",
            @"Green", @"Blue", @"Locked", nil],
        [NSArray arrayWithObjects:@"Pink", @"Teal", @"Gray", nil],
        nil];

    UICollectionViewFlowLayout *layout =
        [[UICollectionViewFlowLayout alloc] init];
    [layout setItemSize:CGSizeMake(110, 80)];
    [layout setMinimumLineSpacing:10];
    [layout setMinimumInteritemSpacing:10];
    [layout setSectionInset:UIEdgeInsetsMake(10, 10, 10, 10)];
    [layout setHeaderReferenceSize:CGSizeMake(370, 30)];

    _collection = [[UICollectionView alloc]
        initWithFrame:CGRectMake(0, 110, 390, 360)
        collectionViewLayout:layout];
    [_collection setBackgroundColor:[UIColor whiteColor]];
    [_collection registerClass:[GateCollectionCell class]
        forCellWithReuseIdentifier:@"color"];
    [_collection registerClass:[GateCollectionHeader class]
        forSupplementaryViewOfKind:UICollectionElementKindSectionHeader
        withReuseIdentifier:@"header"];
    [_collection setDataSource:self];
    [_collection setDelegate:self];
    [view addSubview:_collection];
    [_collection reloadData];

    UIButton *clear = [UIButton buttonWithType:UIButtonTypeSystem];
    [clear setFrame:CGRectMake(20, 490, 170, 50)];
    [clear setTitle:@"Clear" forState:UIControlStateNormal];
    [clear setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [clear setBackgroundColor:[UIColor systemBlueColor]];
    [clear addTarget:self action:@selector(clearSelection:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:clear];

    UIButton *multi = [UIButton buttonWithType:UIButtonTypeSystem];
    [multi setFrame:CGRectMake(200, 490, 170, 50)];
    [multi setTitle:@"Multi" forState:UIControlStateNormal];
    [multi setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [multi setBackgroundColor:[UIColor systemBlueColor]];
    [multi addTarget:self action:@selector(toggleMulti:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:multi];

    _statusLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 560, 350, 30)];
    [_statusLabel setFont:[UIFont systemFontOfSize:16]];
    [_statusLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_statusLabel];

    _eventsLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 600, 350, 30)];
    [_eventsLabel setFont:[UIFont systemFontOfSize:16]];
    [_eventsLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_eventsLabel];

    _modeLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 640, 350, 30)];
    [_modeLabel setFont:[UIFont systemFontOfSize:16]];
    [_modeLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_modeLabel];

    [self refreshLabels];
    check([_collection numberOfSections] == 2);
    check([_collection numberOfItemsInSection:0] == 6);
    check([_collection numberOfItemsInSection:1] == 3);
    check([[_collection visibleCells] count] == 9);
    check([[_collection indexPathsForSelectedItems] count] == 0);
    check(_willDisplay >= 9);
    check([_collection contentSize].width == 390);
    check([_collection contentSize].height == 350);
    NSIndexPath *pink = [NSIndexPath indexPathForItem:0 inSection:1];
    UICollectionViewLayoutAttributes *attrs =
        [_collection layoutAttributesForItemAtIndexPath:pink];
    check(attrs != nil);
    check([attrs frame].origin.x == 10);
    check([attrs frame].origin.y == 260);
    check([attrs frame].size.width == 110);
    check([attrs frame].size.height == 80);
    UICollectionViewCell *cell = [_collection cellForItemAtIndexPath:pink];
    check(cell != nil);
    check([[cell reuseIdentifier] isEqualToString:@"color"]);
    NSIndexPath *roundTrip = [_collection indexPathForCell:cell];
    check([roundTrip section] == 1 && [roundTrip item] == 0);
}
- (void)clearSelection:(UIButton *)sender {
    check(sender != nil);
    NSInteger selects = _selects;
    NSInteger deselects = _deselects;
    NSArray *selected =
        [NSArray arrayWithArray:[_collection indexPathsForSelectedItems]];
    for (NSUInteger i = 0; i < [selected count]; i++) {
        [_collection deselectItemAtIndexPath:[selected objectAtIndex:i]
                                    animated:NO];
    }
    // Programmatic deselection is silent in UIKit.
    check(_selects == selects && _deselects == deselects);
    check([[_collection indexPathsForSelectedItems] count] == 0);
    [self refreshLabels];
}
- (void)toggleMulti:(UIButton *)sender {
    check(sender != nil);
    [_collection setAllowsMultipleSelection:
        ![_collection allowsMultipleSelection]];
    [self refreshLabels];
}
- (NSInteger)numberOfSectionsInCollectionView:(UICollectionView *)collectionView {
    check(collectionView == _collection);
    return [_sections count];
}
- (NSInteger)collectionView:(UICollectionView *)collectionView
     numberOfItemsInSection:(NSInteger)section {
    check(collectionView == _collection);
    return [[_sections objectAtIndex:section] count];
}
- (UICollectionViewCell *)collectionView:(UICollectionView *)collectionView
                  cellForItemAtIndexPath:(NSIndexPath *)indexPath {
    check(collectionView == _collection);
    GateCollectionCell *cell = (GateCollectionCell *)
        [collectionView dequeueReusableCellWithReuseIdentifier:@"color"
                                                  forIndexPath:indexPath];
    check(cell != nil);
    [cell setName:[self nameAtIndexPath:indexPath]];
    return cell;
}
- (UICollectionReusableView *)collectionView:(UICollectionView *)collectionView
    viewForSupplementaryElementOfKind:(NSString *)kind
                          atIndexPath:(NSIndexPath *)indexPath {
    check(collectionView == _collection);
    check([kind isEqualToString:UICollectionElementKindSectionHeader]);
    GateCollectionHeader *header = (GateCollectionHeader *)
        [collectionView
            dequeueReusableSupplementaryViewOfKind:kind
                               withReuseIdentifier:@"header"
                                      forIndexPath:indexPath];
    check(header != nil);
    [header setTitle:[NSString stringWithFormat:@"Section %ld",
        (long)[indexPath section]]];
    return header;
}
- (void)collectionView:(UICollectionView *)collectionView
       willDisplayCell:(UICollectionViewCell *)cell
    forItemAtIndexPath:(NSIndexPath *)indexPath {
    check(collectionView == _collection);
    check(cell != nil);
    _willDisplay++;
}
- (BOOL)collectionView:(UICollectionView *)collectionView
    shouldSelectItemAtIndexPath:(NSIndexPath *)indexPath {
    check(collectionView == _collection);
    if ([[self nameAtIndexPath:indexPath] isEqualToString:@"Locked"]) {
        _vetoes++;
        [self refreshLabels];
        return NO;
    }
    return YES;
}
- (void)collectionView:(UICollectionView *)collectionView
    didSelectItemAtIndexPath:(NSIndexPath *)indexPath {
    check(collectionView == _collection);
    _selects++;
    NSArray *selected = [collectionView indexPathsForSelectedItems];
    BOOL found = NO;
    for (NSUInteger i = 0; i < [selected count]; i++) {
        NSIndexPath *path = [selected objectAtIndex:i];
        if ([path section] == [indexPath section] &&
            [path item] == [indexPath item]) {
            found = YES;
        }
    }
    check(found);
    UICollectionViewCell *cell =
        [collectionView cellForItemAtIndexPath:indexPath];
    check(cell != nil && [cell isSelected]);
    [self refreshLabels];
}
- (void)collectionView:(UICollectionView *)collectionView
    didDeselectItemAtIndexPath:(NSIndexPath *)indexPath {
    check(collectionView == _collection);
    _deselects++;
    NSArray *selected = [collectionView indexPathsForSelectedItems];
    for (NSUInteger i = 0; i < [selected count]; i++) {
        NSIndexPath *path = [selected objectAtIndex:i];
        check(!([path section] == [indexPath section] &&
                [path item] == [indexPath item]));
    }
    UICollectionViewCell *cell =
        [collectionView cellForItemAtIndexPath:indexPath];
    check(cell != nil && ![cell isSelected]);
    [self refreshLabels];
}
@end

@interface GateCollectionAppDelegate : NSObject {
    UIWindow *_window;
    GateCollectionViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCollectionAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCollectionViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateCollectionAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
