// App-gate fixture: Controls. Stepper drives a count
// label and a progress bar through valueChanged; an
// activity indicator spins beside them. The gate taps
// the stepper increment half twice, then the decrement
// half once, and expects the label to follow.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface GateControlsViewController : UIViewController {
    UIStepper *_stepper;
    UIProgressView *_progress;
    UIActivityIndicatorView *_spinner;
    UILabel *_countLabel;
}
- (void)stepperChanged:(UIStepper *)sender;
@end

@implementation GateControlsViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];

    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Controls"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];

    UILabel *quantityLabel = [[UILabel alloc] initWithFrame:CGRectMake(20, 130, 350, 24)];
    [quantityLabel setText:@"Quantity"];
    [quantityLabel setFont:[UIFont systemFontOfSize:16]];
    [view addSubview:quantityLabel];

    _stepper = [[UIStepper alloc] initWithFrame:CGRectMake(20, 170, 120, 36)];
    [_stepper setMinimumValue:0];
    [_stepper setMaximumValue:10];
    [_stepper setStepValue:1];
    [_stepper setValue:2];
    [_stepper addTarget:self action:@selector(stepperChanged:)
        forControlEvents:UIControlEventValueChanged];
    [view addSubview:_stepper];

    _countLabel = [[UILabel alloc] initWithFrame:CGRectMake(160, 170, 210, 36)];
    [_countLabel setText:@"Count: 2"];
    [_countLabel setFont:[UIFont systemFontOfSize:20]];
    [view addSubview:_countLabel];

    _progress = [[UIProgressView alloc] initWithFrame:CGRectMake(20, 240, 350, 10)];
    [_progress setProgress:0.2];
    [view addSubview:_progress];

    _spinner = [[UIActivityIndicatorView alloc]
        initWithFrame:CGRectMake(175, 300, 40, 40)];
    [_spinner startAnimating];
    [view addSubview:_spinner];

    check([_stepper value] == 2);
    check([_progress progress] > 0.19 && [_progress progress] < 0.21);
    check([_spinner isAnimating]);
}
- (void)stepperChanged:(UIStepper *)sender {
    long value = (long)[sender value];
    [_countLabel setText:[NSString stringWithFormat:@"Count: %ld", value]];
    [_progress setProgress:(float)value / 10.0];
    check([_progress progress] > (float)value / 10.0 - 0.01);
    check([_progress progress] < (float)value / 10.0 + 0.01);
}
@end

@interface GateControlsAppDelegate : NSObject {
    UIWindow *_window;
    GateControlsViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateControlsAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateControlsViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([GateControlsAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
