// App-gate fixture: Search. Search bar filters a fixed
// item list through its delegate; typing "ga" matches
// gate-ok and grape. Reset clears the text
// programmatically and restores the full list.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateSearchViewController : UIViewController <UISearchBarDelegate> {
    UISearchBar *_searchBar;
    UILabel *_resultsLabel;
    NSArray *_items;
}
- (void)resetSearch:(UIButton *)sender;
- (void)updateResults:(NSString *)query;
@end

@implementation GateSearchViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Items"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _items = [NSArray arrayWithObjects:@"gate-ok", @"apple", @"grape",
                                        @"melon", nil];

    _searchBar = [[UISearchBar alloc] initWithFrame:CGRectMake(20, 120, 350, 44)];
    [_searchBar setPlaceholder:@"Search items"];
    [_searchBar setDelegate:self];
    [_searchBar setShowsCancelButton:YES];
    [_searchBar setShowsScopeBar:YES];
    [_searchBar setScopeButtonTitles:[NSArray arrayWithObjects:@"All", @"Fruit", nil]];
    [view addSubview:_searchBar];

    _resultsLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 200, 350, 30)];
    [_resultsLabel setText:@"Results: 4"];
    [_resultsLabel setFont:[UIFont systemFontOfSize:16]];
    [_resultsLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_resultsLabel];

    UIButton *reset = [UIButton buttonWithType:UIButtonTypeSystem];
    [reset setFrame:CGRectMake(95, 260, 200, 50)];
    [reset setTitle:@"Reset" forState:UIControlStateNormal];
    [reset setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [reset setBackgroundColor:[UIColor systemBlueColor]];
    [reset addTarget:self action:@selector(resetSearch:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:reset];

    // Programmatic set/get round-trips through the bridge;
    // delegate is not called for programmatic sets.
    [_searchBar setText:@"ga"];
    check([[_searchBar text] isEqualToString:@"ga"]);
    check([[_searchBar placeholder] isEqualToString:@"Search items"]);
    check([_searchBar showsCancelButton] == YES);
    check([_searchBar showsScopeBar] == YES);
    [_searchBar setText:@""];
    check([[_searchBar text] isEqualToString:@""]);
}
- (void)updateResults:(NSString *)query {
    NSInteger count = 0;
    NSUInteger total = [_items count];
    for (NSUInteger i = 0; i < total; i++) {
        NSString *item = [_items objectAtIndex:i];
        if (!query || [query length] == 0 ||
            [item rangeOfString:query].location != NSNotFound) {
            count++;
        }
    }
    [_resultsLabel setText:[NSString stringWithFormat:@"Results: %ld",
                                                     (long)count]];
}
- (void)searchBar:(UISearchBar *)searchBar textDidChange:(NSString *)searchText {
    [self updateResults:searchText];
}
- (void)searchBarCancelButtonClicked:(UISearchBar *)searchBar {
    [_searchBar setText:@""];
    [self updateResults:@""];
}
- (void)resetSearch:(UIButton *)sender {
    [_searchBar setText:@""];
    [self updateResults:@""];
}
@end

@interface GateSearchAppDelegate : NSObject {
    UIWindow *_window;
    GateSearchViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateSearchAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateSearchViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateSearchAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
