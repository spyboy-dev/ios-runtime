// App-gate fixture: Search scope/cancel. A UISearchBar
// with three scope buttons and a cancel button. Scope
// taps fire selectedScopeButtonIndexDidChange only on
// change, typing fires textDidChange, and the cancel tap
// fires searchBarCancelButtonClicked. Programmatic scope
// and text sets in viewDidLoad stay silent.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateSearchScopeViewController : UIViewController <UISearchBarDelegate> {
    UISearchBar *_searchBar;
    UILabel *_scopeLabel;
    UILabel *_cancelLabel;
    UILabel *_textLabel;
    NSInteger _scopeEvents;
    NSInteger _cancelEvents;
}
@end

@implementation GateSearchScopeViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Search Scope"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _searchBar = [[UISearchBar alloc] initWithFrame:CGRectMake(20, 120, 350, 88)];
    [_searchBar setPlaceholder:@"Search items"];
    [_searchBar setDelegate:self];
    [_searchBar setShowsCancelButton:YES];
    [_searchBar setShowsScopeBar:YES];
    [_searchBar setScopeButtonTitles:[NSArray arrayWithObjects:@"All", @"Fruit",
                                                               @"Veg", nil]];
    [view addSubview:_searchBar];

    _scopeLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 240, 350, 30)];
    [_scopeLabel setText:@"Scope: 0 Events: 0"];
    [_scopeLabel setFont:[UIFont systemFontOfSize:16]];
    [_scopeLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_scopeLabel];

    _cancelLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 280, 350, 30)];
    [_cancelLabel setText:@"Cancel: 0"];
    [_cancelLabel setFont:[UIFont systemFontOfSize:16]];
    [_cancelLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_cancelLabel];

    _textLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 320, 350, 30)];
    [_textLabel setText:@"Text: []"];
    [_textLabel setFont:[UIFont systemFontOfSize:16]];
    [_textLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_textLabel];

    // Programmatic sets round-trip and stay silent: no
    // delegate event may fire for either.
    [_searchBar setSelectedScopeButtonIndex:2];
    check([_searchBar selectedScopeButtonIndex] == 2);
    [_searchBar setSelectedScopeButtonIndex:0];
    check([_searchBar selectedScopeButtonIndex] == 0);
    [_searchBar setText:@"ga"];
    check([[_searchBar text] isEqualToString:@"ga"]);
    [_searchBar setText:@""];
    check([[_searchBar text] isEqualToString:@""]);
    check(_scopeEvents == 0);
    check(_cancelEvents == 0);
}
- (void)searchBar:(UISearchBar *)searchBar
    selectedScopeButtonIndexDidChange:(NSInteger)selectedScope {
    check(searchBar == _searchBar);
    check(selectedScope == [_searchBar selectedScopeButtonIndex]);
    check(selectedScope >= 0 && selectedScope < 3);
    _scopeEvents++;
    [_scopeLabel setText:[NSString stringWithFormat:@"Scope: %ld Events: %ld",
                                                    (long)selectedScope,
                                                    (long)_scopeEvents]];
}
- (void)searchBar:(UISearchBar *)searchBar textDidChange:(NSString *)searchText {
    check(searchBar == _searchBar);
    check([searchText isEqualToString:[_searchBar text]]);
    [_textLabel setText:[NSString stringWithFormat:@"Text: [%@]", searchText]];
}
- (void)searchBarCancelButtonClicked:(UISearchBar *)searchBar {
    check(searchBar == _searchBar);
    check([[_searchBar text] isEqualToString:@"ga"]);
    _cancelEvents++;
    [_cancelLabel setText:[NSString stringWithFormat:@"Cancel: %ld",
                                                     (long)_cancelEvents]];
    [_searchBar setText:@""];
    [_textLabel setText:@"Text: []"];
}
@end

@interface GateSearchScopeAppDelegate : NSObject {
    UIWindow *_window;
    GateSearchScopeViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateSearchScopeAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateSearchScopeViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateSearchScopeAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
