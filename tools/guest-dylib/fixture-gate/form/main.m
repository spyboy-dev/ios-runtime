// App-gate fixture: Form. Settings form with text field,
// switch, segmented control, slider; Save persists to
// NSUserDefaults and confirms.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSUserDefaults : NSObject
+ (NSUserDefaults *)standardUserDefaults;
- (id)objectForKey:(NSString *)key;
- (void)setObject:(id)object forKey:(NSString *)key;
- (void)setBool:(BOOL)value forKey:(NSString *)key;
- (BOOL)boolForKey:(NSString *)key;
- (BOOL)synchronize;
@end

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateFormViewController : UIViewController {
    UITextField *_nameField;
    UISwitch *_notifySwitch;
    UISegmentedControl *_themeControl;
    UISlider *_volumeSlider;
    UILabel *_statusLabel;
}
- (void)save:(UIButton *)sender;
@end

@implementation GateFormViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Settings"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    UILabel *nameLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 130, 350, 24)];
    [nameLabel setText:@"Display name"];
    [nameLabel setFont:[UIFont systemFontOfSize:16]];
    [view addSubview:nameLabel];

    _nameField = [[UITextField alloc] initWithFrame:CGRectMake(20, 160, 350, 44)];
    [_nameField setPlaceholder:@"Your name"];
    [_nameField setText:@"Spyboy"];
    [_nameField setBorderStyle:UITextBorderStyleRoundedRect];
    [view addSubview:_nameField];

    UILabel *notifyLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 230, 250, 30)];
    [notifyLabel setText:@"Notifications"];
    [notifyLabel setFont:[UIFont systemFontOfSize:16]];
    [view addSubview:notifyLabel];

    _notifySwitch = [[UISwitch alloc] initWithFrame:CGRectMake(300, 228, 60, 34)];
    [_notifySwitch setOn:YES];
    [view addSubview:_notifySwitch];

    _themeControl = [[UISegmentedControl alloc]
        initWithItems:[NSArray arrayWithObjects:@"Light", @"Dark", @"Auto", nil]];
    [_themeControl setFrame:CGRectMake(20, 290, 350, 36)];
    [_themeControl setSelectedSegmentIndex:1];
    [view addSubview:_themeControl];

    UILabel *volumeLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 350, 350, 24)];
    [volumeLabel setText:@"Volume"];
    [volumeLabel setFont:[UIFont systemFontOfSize:16]];
    [view addSubview:volumeLabel];

    _volumeSlider = [[UISlider alloc] initWithFrame:CGRectMake(20, 380, 350, 36)];
    [_volumeSlider setMinimumValue:0.0];
    [_volumeSlider setMaximumValue:1.0];
    [_volumeSlider setValue:0.7];
    [view addSubview:_volumeSlider];

    UIButton *save = [UIButton buttonWithType:UIButtonTypeSystem];
    [save setFrame:CGRectMake(95, 450, 200, 50)];
    [save setTitle:@"Save" forState:UIControlStateNormal];
    [save setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [save setBackgroundColor:[UIColor systemBlueColor]];
    [save addTarget:self action:@selector(save:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:save];

    _statusLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 520, 350, 30)];
    [_statusLabel setText:@"Not saved"];
    [_statusLabel setFont:[UIFont systemFontOfSize:16]];
    [_statusLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_statusLabel];

    check([_notifySwitch isOn]);
    check([_themeControl selectedSegmentIndex] == 1);
}
- (void)save:(UIButton *)sender {
    NSUserDefaults *defaults = [NSUserDefaults standardUserDefaults];
    [defaults setObject:[_nameField text] forKey:@"gate-name"];
    [defaults setBool:[_notifySwitch isOn] forKey:@"gate-notify"];
    [defaults synchronize];
    NSString *readBack = [defaults objectForKey:@"gate-name"];
    check([readBack isEqualToString:[_nameField text]]);
    check([defaults boolForKey:@"gate-notify"] == [_notifySwitch isOn]);
    [_statusLabel setText:@"Saved"];
}
@end

@interface GateFormAppDelegate : NSObject {
    UIWindow *_window;
    GateFormViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateFormAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateFormViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateFormAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
