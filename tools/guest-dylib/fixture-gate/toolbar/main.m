// App-gate fixture: Toolbar. A standalone UIToolbar at
// 0,700,390,44 with a red bar tint and five items: Edit
// (title, width 80, center x 40), flexible space, Add
// (system item, width 60, center x 260), fixed space
// (width 20), Done (title, done style, width 80, center
// x 350). The gate taps Edit/Add/Done (each action flips
// the status label, sender is the item itself), disables
// Done through setEnabled: and taps it again (silent),
// re-enables it and taps (fires), then Swap replaces the
// items with Trash (system, width 80, center x 40),
// flexible space, Save (title, width 80, center x 350)
// through setItems:animated: and taps both. Guest side
// checks item order, titles, system items, style, width,
// enabled state, and translucent default.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateToolbarViewController : UIViewController {
    UIToolbar *_toolbar;
    UIBarButtonItem *_editItem;
    UIBarButtonItem *_addItem;
    UIBarButtonItem *_doneItem;
    UIBarButtonItem *_trashItem;
    UIBarButtonItem *_saveItem;
    UILabel *_statusLabel;
    UILabel *_eventsLabel;
    UILabel *_modeLabel;
    NSInteger _edits;
    NSInteger _adds;
    NSInteger _dones;
    NSInteger _trashes;
    NSInteger _saves;
    BOOL _swapped;
}
- (void)toggleDone:(UIButton *)sender;
- (void)swapItems:(UIButton *)sender;
@end

@implementation GateToolbarViewController
- (void)refreshLabels {
    [_eventsLabel setText:[NSString stringWithFormat:
        @"Events: edit%ld add%ld done%ld trash%ld save%ld",
        (long)_edits, (long)_adds, (long)_dones,
        (long)_trashes, (long)_saves]];
    if (_swapped) {
        [_modeLabel setText:@"Mode: swapped"];
    } else if ([_doneItem isEnabled]) {
        [_modeLabel setText:@"Mode: main"];
    } else {
        [_modeLabel setText:@"Mode: done-off"];
    }
}
- (void)editTapped:(UIBarButtonItem *)sender {
    check(sender == _editItem);
    _edits++;
    [_statusLabel setText:@"Status: Edit tapped"];
    [self refreshLabels];
}
- (void)addTapped:(UIBarButtonItem *)sender {
    check(sender == _addItem);
    _adds++;
    [_statusLabel setText:@"Status: Add tapped"];
    [self refreshLabels];
}
- (void)doneTapped:(UIBarButtonItem *)sender {
    check(sender == _doneItem);
    _dones++;
    [_statusLabel setText:@"Status: Done tapped"];
    [self refreshLabels];
}
- (void)trashTapped:(UIBarButtonItem *)sender {
    check(sender == _trashItem);
    _trashes++;
    [_statusLabel setText:@"Status: Trash tapped"];
    [self refreshLabels];
}
- (void)saveTapped:(UIBarButtonItem *)sender {
    check(sender == _saveItem);
    _saves++;
    [_statusLabel setText:@"Status: Save tapped"];
    [self refreshLabels];
}
- (void)toggleDone:(UIButton *)sender {
    check(sender != nil);
    [_doneItem setEnabled:![_doneItem isEnabled]];
    [self refreshLabels];
}
- (void)swapItems:(UIButton *)sender {
    check(sender != nil);
    _trashItem = [[UIBarButtonItem alloc]
        initWithBarButtonSystemItem:16
                             target:self
                             action:@selector(trashTapped:)];
    [_trashItem setWidth:80];
    UIBarButtonItem *flex = [[UIBarButtonItem alloc]
        initWithBarButtonSystemItem:5 target:nil action:nil];
    _saveItem = [[UIBarButtonItem alloc] initWithTitle:@"Save"
                                                 style:0
                                                target:self
                                                action:@selector(saveTapped:)];
    [_saveItem setWidth:80];
    [_toolbar setItems:[NSArray arrayWithObjects:_trashItem, flex,
                                                  _saveItem, nil]
              animated:YES];
    _swapped = YES;
    check([[_toolbar items] count] == 3);
    check([[_toolbar items] objectAtIndex:0] == _trashItem);
    check([[_toolbar items] objectAtIndex:2] == _saveItem);
    [self refreshLabels];
}
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    _editItem = [[UIBarButtonItem alloc] initWithTitle:@"Edit"
                                                 style:0
                                                target:self
                                                action:@selector(editTapped:)];
    [_editItem setWidth:80];
    UIBarButtonItem *flex = [[UIBarButtonItem alloc]
        initWithBarButtonSystemItem:5 target:nil action:nil];
    _addItem = [[UIBarButtonItem alloc]
        initWithBarButtonSystemItem:4
                             target:self
                             action:@selector(addTapped:)];
    [_addItem setWidth:60];
    UIBarButtonItem *fixed = [[UIBarButtonItem alloc]
        initWithBarButtonSystemItem:6 target:nil action:nil];
    [fixed setWidth:20];
    _doneItem = [[UIBarButtonItem alloc] initWithTitle:@"Done"
                                                 style:2
                                                target:self
                                                action:@selector(doneTapped:)];
    [_doneItem setWidth:80];

    _toolbar = [[UIToolbar alloc]
        initWithFrame:CGRectMake(0, 700, 390, 44)];
    [_toolbar setBarTintColor:[UIColor systemRedColor]];
    [_toolbar setItems:[NSArray arrayWithObjects:_editItem, flex,
                                                  _addItem, fixed,
                                                  _doneItem, nil]];
    [view addSubview:_toolbar];

    UIButton *toggle = [UIButton buttonWithType:UIButtonTypeSystem];
    [toggle setFrame:CGRectMake(20, 120, 170, 50)];
    [toggle setTitle:@"Toggle" forState:UIControlStateNormal];
    [toggle setTitleColor:[UIColor whiteColor]
                 forState:UIControlStateNormal];
    [toggle setBackgroundColor:[UIColor systemBlueColor]];
    [toggle addTarget:self action:@selector(toggleDone:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:toggle];

    UIButton *swap = [UIButton buttonWithType:UIButtonTypeSystem];
    [swap setFrame:CGRectMake(200, 120, 170, 50)];
    [swap setTitle:@"Swap" forState:UIControlStateNormal];
    [swap setTitleColor:[UIColor whiteColor]
               forState:UIControlStateNormal];
    [swap setBackgroundColor:[UIColor systemBlueColor]];
    [swap addTarget:self action:@selector(swapItems:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:swap];

    _statusLabel = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 220, 350, 30)];
    [_statusLabel setFont:[UIFont systemFontOfSize:16]];
    [_statusLabel setTextAlignment:NSTextAlignmentCenter];
    [_statusLabel setText:@"Status: none"];
    [view addSubview:_statusLabel];

    _eventsLabel = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 260, 350, 30)];
    [_eventsLabel setFont:[UIFont systemFontOfSize:16]];
    [_eventsLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_eventsLabel];

    _modeLabel = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 300, 350, 30)];
    [_modeLabel setFont:[UIFont systemFontOfSize:16]];
    [_modeLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_modeLabel];

    [self refreshLabels];
    check([[_toolbar items] count] == 5);
    check([[_toolbar items] objectAtIndex:0] == _editItem);
    check([[_toolbar items] objectAtIndex:2] == _addItem);
    check([[_toolbar items] objectAtIndex:4] == _doneItem);
    check([[_editItem title] isEqualToString:@"Edit"]);
    check([[_doneItem title] isEqualToString:@"Done"]);
    check([_doneItem style] == 2);
    check([_editItem width] == 80);
    check([_addItem width] == 60);
    check([_editItem isEnabled] && [_doneItem isEnabled]);
    check([_toolbar isTranslucent]);
    check([_toolbar barTintColor] != nil);
}
@end

@interface GateToolbarAppDelegate : NSObject {
    UIWindow *_window;
    GateToolbarViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateToolbarAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateToolbarViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass(
                              [GateToolbarAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
