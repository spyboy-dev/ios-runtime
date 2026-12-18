// App-gate fixture: Table. Two sections of three rows,
// no section headers, row height 44, table frame
// 0,110,390,264, so row centers sit at y 132/176/220 in
// section 0 and 264/308/352 in section 1. The gate taps
// rows: didSelectRowAtIndexPath flips the status label
// with the picked name and its section/row, the Locked
// row is vetoed by willSelectRowAtIndexPath returning
// nil (selection and status stay put, veto label
// counts), Clear deselects programmatically, and a
// later tap reselects. Guest side checks
// indexPathForSelectedRow and the cell selected state
// at each step.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateTableViewController : UIViewController <UITableViewDataSource, UITableViewDelegate> {
    UITableView *_table;
    UILabel *_statusLabel;
    UILabel *_vetoLabel;
    NSArray *_sections;
    NSInteger _vetoes;
}
- (void)clearSelection:(UIButton *)sender;
@end

@implementation GateTableViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Pick a row"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _sections = [NSArray arrayWithObjects:
        [NSArray arrayWithObjects:@"Alpha", @"Beta", @"Locked", nil],
        [NSArray arrayWithObjects:@"Gamma", @"Delta", @"Epsilon", nil],
        nil];

    _table = [[UITableView alloc] initWithFrame:CGRectMake(0, 110, 390, 264)
                                          style:UITableViewStylePlain];
    [_table setDataSource:self];
    [_table setDelegate:self];
    [view addSubview:_table];
    [_table reloadData];

    UIButton *clear = [UIButton buttonWithType:UIButtonTypeSystem];
    [clear setFrame:CGRectMake(95, 400, 200, 50)];
    [clear setTitle:@"Clear" forState:UIControlStateNormal];
    [clear setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [clear setBackgroundColor:[UIColor systemBlueColor]];
    [clear addTarget:self action:@selector(clearSelection:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:clear];

    _statusLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 480, 350, 30)];
    [_statusLabel setText:@"Picked: none"];
    [_statusLabel setFont:[UIFont systemFontOfSize:16]];
    [_statusLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_statusLabel];

    _vetoLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 520, 350, 30)];
    [_vetoLabel setText:@"Vetoes: 0"];
    [_vetoLabel setFont:[UIFont systemFontOfSize:16]];
    [_vetoLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_vetoLabel];

    check([_table indexPathForSelectedRow] == nil);
    check([_table numberOfSections] == 2);
    check([_table numberOfRowsInSection:1] == 3);
}
- (void)clearSelection:(UIButton *)sender {
    NSIndexPath *selected = [_table indexPathForSelectedRow];
    if (selected) {
        [_table deselectRowAtIndexPath:selected animated:NO];
    }
    check([_table indexPathForSelectedRow] == nil);
    [_statusLabel setText:@"Picked: none"];
}
- (NSInteger)numberOfSectionsInTableView:(UITableView *)tableView {
    return [_sections count];
}
- (NSInteger)tableView:(UITableView *)tableView numberOfRowsInSection:(NSInteger)section {
    return [[_sections objectAtIndex:section] count];
}
- (UITableViewCell *)tableView:(UITableView *)tableView
         cellForRowAtIndexPath:(NSIndexPath *)indexPath {
    UITableViewCell *cell = [tableView dequeueReusableCellWithIdentifier:@"row"];
    if (!cell) {
        cell = [[UITableViewCell alloc] initWithStyle:UITableViewCellStyleDefault
                                      reuseIdentifier:@"row"];
    }
    NSString *name = [[_sections objectAtIndex:[indexPath section]]
        objectAtIndex:[indexPath row]];
    [[cell textLabel] setText:name];
    [cell setAccessoryType:[name isEqualToString:@"Locked"]
        ? UITableViewCellAccessoryNone
        : UITableViewCellAccessoryDisclosureIndicator];
    return cell;
}
- (NSIndexPath *)tableView:(UITableView *)tableView
    willSelectRowAtIndexPath:(NSIndexPath *)indexPath {
    NSString *name = [[_sections objectAtIndex:[indexPath section]]
        objectAtIndex:[indexPath row]];
    if ([name isEqualToString:@"Locked"]) {
        _vetoes++;
        [_vetoLabel setText:[NSString stringWithFormat:@"Vetoes: %ld",
            (long)_vetoes]];
        return nil;
    }
    return indexPath;
}
- (void)tableView:(UITableView *)tableView didSelectRowAtIndexPath:(NSIndexPath *)indexPath {
    NSString *name = [[_sections objectAtIndex:[indexPath section]]
        objectAtIndex:[indexPath row]];
    NSIndexPath *selected = [tableView indexPathForSelectedRow];
    check(selected != nil);
    check([selected section] == [indexPath section]);
    check([selected row] == [indexPath row]);
    UITableViewCell *cell = [tableView cellForRowAtIndexPath:indexPath];
    check(cell != nil && [cell isSelected]);
    [_statusLabel setText:[NSString stringWithFormat:@"Picked: %@ s%ldr%ld",
        name, (long)[indexPath section], (long)[indexPath row]]];
}
@end

@interface GateTableAppDelegate : NSObject {
    UIWindow *_window;
    GateTableViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateTableAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateTableViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateTableAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
