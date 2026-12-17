// Utility sample: unit Converter. Convert toggles the
// readout between kilometres and miles; the gate taps
// Convert and expects "6.2 mi" from the 10 km start.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

static NSInteger g_failures = 0;
static void check(BOOL condition) { if (!condition) g_failures++; }

@interface ConverterViewController : UIViewController {
    UILabel *_readout;
    BOOL _metric;
}
- (void)convert:(UIButton *)sender;
@end

@implementation ConverterViewController
- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    UILabel *title = [[UILabel alloc] initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"Converter"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];
    _metric = YES;
    _readout = [[UILabel alloc] initWithFrame:CGRectMake(20, 140, 350, 60)];
    [_readout setText:@"10.0 km"];
    [_readout setFont:[UIFont boldSystemFontOfSize:36]];
    [_readout setTextAlignment:NSTextAlignmentCenter];
    [_readout setTextColor:[UIColor systemBlueColor]];
    [view addSubview:_readout];
    UIButton *convert = [UIButton buttonWithType:UIButtonTypeSystem];
    [convert setFrame:CGRectMake(95, 240, 200, 50)];
    [convert setTitle:@"Convert" forState:UIControlStateNormal];
    [convert setTitleColor:[UIColor whiteColor] forState:UIControlStateNormal];
    [convert setBackgroundColor:[UIColor systemBlueColor]];
    [convert addTarget:self action:@selector(convert:)
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:convert];
    check([_readout superview] == view);
}
- (void)convert:(UIButton *)sender {
    _metric = !_metric;
    if (_metric) {
        [_readout setText:@"10.0 km"];
    } else {
        double miles = 10.0 * 0.621371;
        [_readout setText:[NSString stringWithFormat:@"%.1f mi", miles]];
    }
}
@end

@interface ConverterAppDelegate : NSObject {
    UIWindow *_window;
    ConverterViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation ConverterAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc] initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[ConverterViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
                          NSStringFromClass([ConverterAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
