// App-gate fixture: Value. UISegmentedControl, UISlider
// and UISwitch valueChanged target-actions, the settings
// shape nearly every real app has. gate-form sets all
// three programmatically and taps Save only, so touch
// driven valueChanged was unproven end to end. The gate
// taps segment Auto then Dark (frame 20,120,350,36),
// drags the continuous slider (frame 20,200,350,36,
// range 0-100) from 25 to 75 on touch down then 50 on
// move, and taps the switch (frame 300,280,60,34) on
// then off. Each handler checks sender identity and the
// synced value, and mirrors value plus event count into
// a label. Programmatic setup must stay silent: every
// count starts at 0.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateValueViewController : UIViewController {
    UISegmentedControl *_themeControl;
    UISlider *_volumeSlider;
    UISwitch *_notifySwitch;
    UILabel *_segmentLabel;
    UILabel *_volumeLabel;
    UILabel *_notifyLabel;
    NSInteger _segmentEvents;
    NSInteger _volumeEvents;
    NSInteger _notifyEvents;
}
- (void)segmentChanged:(UISegmentedControl *)sender;
- (void)volumeChanged:(UISlider *)sender;
- (void)notifyChanged:(UISwitch *)sender;
@end

@implementation GateValueViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Preferences"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    _themeControl = [[UISegmentedControl alloc]
        initWithItems:[NSArray arrayWithObjects:@"Light", @"Dark", @"Auto", nil]];
    [_themeControl setFrame:CGRectMake(20, 120, 350, 36)];
    [_themeControl setSelectedSegmentIndex:0];
    [_themeControl addTarget:self action:@selector(segmentChanged:)
        forControlEvents:UIControlEventValueChanged];
    [view addSubview:_themeControl];

    _segmentLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 164, 350, 28)];
    [_segmentLabel setText:@"Segment: 0 (0)"];
    [_segmentLabel setFont:[UIFont systemFontOfSize:16]];
    [_segmentLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_segmentLabel];

    _volumeSlider = [[UISlider alloc] initWithFrame:CGRectMake(20, 200, 350, 36)];
    [_volumeSlider setMinimumValue:0.0];
    [_volumeSlider setMaximumValue:100.0];
    [_volumeSlider setContinuous:YES];
    [_volumeSlider setValue:25.0];
    [_volumeSlider addTarget:self action:@selector(volumeChanged:)
        forControlEvents:UIControlEventValueChanged];
    [view addSubview:_volumeSlider];

    _volumeLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 244, 350, 28)];
    [_volumeLabel setText:@"Volume: 25 (0)"];
    [_volumeLabel setFont:[UIFont systemFontOfSize:16]];
    [_volumeLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_volumeLabel];

    UILabel *notifyTitle = [[UILabel alloc] initWithFrame:CGRectMake(20, 282, 250, 30)];
    [notifyTitle setText:@"Notifications"];
    [notifyTitle setFont:[UIFont systemFontOfSize:16]];
    [view addSubview:notifyTitle];

    _notifySwitch = [[UISwitch alloc] initWithFrame:CGRectMake(300, 280, 60, 34)];
    [_notifySwitch setOn:NO];
    [_notifySwitch addTarget:self action:@selector(notifyChanged:)
        forControlEvents:UIControlEventValueChanged];
    [view addSubview:_notifySwitch];

    _notifyLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 324, 350, 28)];
    [_notifyLabel setText:@"Notify: off (0)"];
    [_notifyLabel setFont:[UIFont systemFontOfSize:16]];
    [_notifyLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_notifyLabel];

    check([_themeControl numberOfSegments] == 3);
    check([_themeControl selectedSegmentIndex] == 0);
    check([[_themeControl titleForSegmentAtIndex:2] isEqualToString:@"Auto"]);
    check([_volumeSlider value] == 25.0);
    check([_volumeSlider isContinuous]);
    check(![_notifySwitch isOn]);
}
- (void)segmentChanged:(UISegmentedControl *)sender {
    check(sender == _themeControl);
    check([sender selectedSegmentIndex] >= 0);
    check([sender selectedSegmentIndex] < 3);
    _segmentEvents++;
    [_segmentLabel setText:[NSString stringWithFormat:@"Segment: %ld (%ld)",
        (long)[sender selectedSegmentIndex], (long)_segmentEvents]];
}
- (void)volumeChanged:(UISlider *)sender {
    check(sender == _volumeSlider);
    check([sender value] >= [sender minimumValue]);
    check([sender value] <= [sender maximumValue]);
    _volumeEvents++;
    [_volumeLabel setText:[NSString stringWithFormat:@"Volume: %.0f (%ld)",
        [sender value], (long)_volumeEvents]];
}
- (void)notifyChanged:(UISwitch *)sender {
    check(sender == _notifySwitch);
    _notifyEvents++;
    [_notifyLabel setText:[NSString stringWithFormat:@"Notify: %@ (%ld)",
        [sender isOn] ? @"on" : @"off", (long)_notifyEvents]];
}
@end

@interface GateValueAppDelegate : NSObject {
    UIWindow *_window;
    GateValueViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateValueAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateValueViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateValueAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
