// App-gate fixture: List. Table with sections, Add Row
// appends and reloads, row tap shows the picked row.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateListViewController : UIViewController <UITableViewDataSource, UITableViewDelegate> {
    UITableView *_table;
    UILabel *_pickedLabel;
    NSMutableArray *_rows;
}
- (void)addRow:(UIButton *)sender;
@end

@implementation GateListViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Shopping List"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _rows = [[NSMutableArray alloc] init];
    [_rows addObject:@"Milk"];
    [_rows addObject:@"Eggs"];
    [_rows addObject:@"Bread"];

    _table = [[UITableView alloc] initWithFrame:CGRectMake(0, 110, 390, 320)
                                          style:UITableViewStylePlain];
    [_table setDataSource:self];
    [_table setDelegate:self];
    [view addSubview:_table];
    [_table reloadData];

    UIButton *add = [UIButton buttonWithType:UIButtonTypeSystem];
    [add setFrame:CGRectMake(95, 450, 200, 50)];
    [add setTitle:@"Add Row" forState:UIControlStateNormal];
    [add setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [add setBackgroundColor:[UIColor systemBlueColor]];
    [add addTarget:self action:@selector(addRow:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:add];

    _pickedLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 520, 350, 30)];
    [_pickedLabel setText:@"Picked: none"];
    [_pickedLabel setFont:[UIFont systemFontOfSize:16]];
    [_pickedLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_pickedLabel];

    check([_rows count] == 3);
}
- (void)addRow:(UIButton *)sender {
    [_rows addObject:[NSString stringWithFormat:@"Item %ld", (long)[_rows count] + 1]];
    [_table reloadData];
    [_pickedLabel setText:[NSString stringWithFormat:@"Rows: %ld", (long)[_rows count]]];
}
- (NSInteger)numberOfSectionsInTableView:(UITableView *)tableView {
    return 1;
}
- (NSString *)tableView:(UITableView *)tableView titleForHeaderInSection:(NSInteger)section {
    return @"Groceries";
}
- (NSInteger)tableView:(UITableView *)tableView numberOfRowsInSection:(NSInteger)section {
    return [_rows count];
}
- (UITableViewCell *)tableView:(UITableView *)tableView
         cellForRowAtIndexPath:(NSIndexPath *)indexPath {
    UITableViewCell *cell = [tableView dequeueReusableCellWithIdentifier:@"row"];
    if (!cell) {
        cell = [[UITableViewCell alloc] initWithStyle:UITableViewCellStyleSubtitle
                                      reuseIdentifier:@"row"];
    }
    [[cell textLabel] setText:[_rows objectAtIndex:[indexPath row]]];
    [[cell detailTextLabel] setText:[NSString stringWithFormat:@"Row %ld", (long)[indexPath row] + 1]];
    return cell;
}
- (void)tableView:(UITableView *)tableView didSelectRowAtIndexPath:(NSIndexPath *)indexPath {
    [_pickedLabel setText:[NSString stringWithFormat:@"Picked: %@",
        [_rows objectAtIndex:[indexPath row]]]];
}
@end

@interface GateListAppDelegate : NSObject {
    UIWindow *_window;
    GateListViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateListAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateListViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateListAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
