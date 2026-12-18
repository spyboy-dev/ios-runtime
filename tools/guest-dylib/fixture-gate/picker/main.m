// App-gate fixture: Picker. The wheel shape real utility
// apps use for settings (color, size, unit, interval): a
// two-component UIPickerView whose data source and delegate
// are the home controller. Tapping a row below the center
// of the color wheel selects the next color, tapping below
// the size wheel selects Large, tapping above the color
// wheel selects back; each tap must reach
// pickerView:didSelectRow:inComponent: with the right row
// and component and flip the result label. The Reset
// button selects row 0 in both components programmatically
// (selectRow:inComponent:animated: must not fire the
// delegate, matching UIKit) and restores the label. Guest
// side also checks component/row counts, selected rows,
// row size, and showsSelectionIndicator at each step, so a
// picker that only records data source/delegate without
// materializing rows, or a tap that never becomes a
// selection, fails.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

static NSArray *g_colors = nil;
static NSArray *g_sizes = nil;
static NSInteger g_did_select_calls = 0;

@interface GatePickerViewController
    : UIViewController <UIPickerViewDataSource, UIPickerViewDelegate> {
    UIPickerView *_picker;
    UILabel *_pickedLabel;
}
- (void)reset:(UIButton *)sender;
- (void)refreshLabel;
@end

@implementation GatePickerViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    [self setTitle:@"Picker"];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 120, 350, 40)];
    [title setText:@"Picker Home"];
    [title setFont:[UIFont boldSystemFontOfSize:24]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _pickedLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 170, 350, 40)];
    [_pickedLabel setText:@"Picked: Red Small"];
    [_pickedLabel setFont:[UIFont boldSystemFontOfSize:24]];
    [_pickedLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_pickedLabel];

    _picker = [[UIPickerView alloc] initWithFrame:CGRectMake(20, 260, 350, 216)];
    [_picker setDataSource:self];
    [_picker setDelegate:self];
    [_picker setShowsSelectionIndicator:YES];
    check([_picker showsSelectionIndicator]);
    check([_picker dataSource] == self);
    check([_picker delegate] == self);
    check([_picker numberOfComponents] == 2);
    check([_picker numberOfRowsInComponent:0] == 4);
    check([_picker numberOfRowsInComponent:1] == 2);
    check([_picker selectedRowInComponent:0] == 0);
    check([_picker selectedRowInComponent:1] == 0);
    check([_picker rowSizeForComponent:0].height == 44);
    [view addSubview:_picker];

    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(95, 520, 200, 50)];
    [button setTitle:@"Reset" forState:UIControlStateNormal];
    [button setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [button setBackgroundColor:[UIColor systemBlueColor]];
    [button addTarget:self action:@selector(reset:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:button];
}
- (void)refreshLabel {
    NSString *color =
        [g_colors objectAtIndex:(NSUInteger)[_picker selectedRowInComponent:0]];
    NSString *size =
        [g_sizes objectAtIndex:(NSUInteger)[_picker selectedRowInComponent:1]];
    [_pickedLabel setText:[NSString stringWithFormat:@"Picked: %@ %@", color, size]];
}
- (void)reset:(UIButton *)sender {
    NSInteger calls = g_did_select_calls;
    [_picker selectRow:0 inComponent:0 animated:YES];
    [_picker selectRow:0 inComponent:1 animated:YES];
    check(g_did_select_calls == calls);
    check([_picker selectedRowInComponent:0] == 0);
    check([_picker selectedRowInComponent:1] == 0);
    [self refreshLabel];
}
- (NSInteger)numberOfComponentsInPickerView:(UIPickerView *)pickerView {
    check(pickerView == _picker);
    return 2;
}
- (NSInteger)pickerView:(UIPickerView *)pickerView
    numberOfRowsInComponent:(NSInteger)component {
    return component == 0 ? (NSInteger)[g_colors count]
                          : (NSInteger)[g_sizes count];
}
- (NSString *)pickerView:(UIPickerView *)pickerView
             titleForRow:(NSInteger)row
            forComponent:(NSInteger)component {
    return component == 0 ? [g_colors objectAtIndex:(NSUInteger)row]
                          : [g_sizes objectAtIndex:(NSUInteger)row];
}
- (void)pickerView:(UIPickerView *)pickerView
      didSelectRow:(NSInteger)row
       inComponent:(NSInteger)component {
    g_did_select_calls++;
    check(pickerView == _picker);
    check([pickerView selectedRowInComponent:component] == row);
    [self refreshLabel];
}
@end

@interface GatePickerAppDelegate : NSObject {
    UIWindow *_window;
    GatePickerViewController *_home;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GatePickerAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _home = [[GatePickerViewController alloc] init];
    [_window setRootViewController:_home];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        g_colors = [NSArray arrayWithObjects:@"Red", @"Green", @"Blue",
                                            @"Amber", nil];
        g_sizes = [NSArray arrayWithObjects:@"Small", @"Large", nil];
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GatePickerAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
