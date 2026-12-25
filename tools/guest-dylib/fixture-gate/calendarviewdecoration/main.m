// App-gate fixture:
// CalendarViewDecoration edges.
// Values held real; nothing
// shown, run or faked.
// Labels plus swatch
// (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);


static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_fail_lines[8];
#define check(...) do { \
    if (!(__VA_ARGS__)) { \
        if (g_failures < 8) g_fail_lines[g_failures] = __LINE__; \
        g_failures++; \
        if (!g_first_fail) g_first_fail = __LINE__; \
    } \
} while (0)

static NSString *gateLabel(NSString *prefix) {
    NSString *label = [NSString stringWithFormat:
        @"%@ F:%ld@%ld", prefix,
        (long)g_failures, (long)g_first_fail];
    for (NSInteger i = 0; i < g_failures && i < 8; i++) {
        label = [label stringByAppendingFormat:
            @",%ld", (long)g_fail_lines[i]];
    }
    return label;
}

static BOOL doubleEq(double a, double b) {
    double d = a - b;
    if (d < 0) d = -d;
    return d < 0.001;
}



@interface GateCalendarViewDecorationViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UICalendarViewDecoration *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateCalendarViewDecorationViewController
- (UIButton *)buttonWithTitle:(NSString *)title x:(double)x
                       action:(SEL)action inView:(UIView *)view {
    UIButton *button = [UIButton buttonWithType:UIButtonTypeSystem];
    [button setFrame:CGRectMake(x, 550, 110, 50)];
    [button setTitle:title forState:UIControlStateNormal];
    [button addTarget:self action:action
        forControlEvents:UIControlEventTouchUpInside];
    [view addSubview:button];
    return button;
}

- (void)viewDidLoad {
    [super viewDidLoad];
    UIView *view = [self view];
    [view setBackgroundColor:[UIColor whiteColor]];
    UILabel *title = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 60, 350, 40)];
    [title setText:@"CalendarViewDecoration"];
    [title setFont:[UIFont boldSystemFontOfSize:22]];
    [title setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:title];
    _swatch = [[UIView alloc]
        initWithFrame:CGRectMake(20, 180, 350, 120)];
    [_swatch setBackgroundColor:[UIColor redColor]];
    [view addSubview:_swatch];
    _stateLabel = [[UILabel alloc]
        initWithFrame:CGRectMake(20, 330, 350, 40)];
    [_stateLabel setTextAlignment:NSTextAlignmentCenter];
    [view addSubview:_stateLabel];
    [self buttonWithTitle:@"Run" x:60
        action:@selector(runTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    // Plain init: kind none,
    // no handles, size small.
    _subject = [[UICalendarViewDecoration alloc] init];
    check(_subject != nil);
    check(_subject->_kind == 0);
    check(_subject->_color == nil);
    check(_subject->_image == nil);
    check(_subject->_size == 0);
    check(_subject->_customViewProvider == nil);


    [_stateLabel setText:
        gateLabel(@"CalendarViewDecoration Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Color, image and custom
    // view factories hold
    // their values exactly.
    UIColor *red = [UIColor redColor];
    UICalendarViewDecoration *colorDeco =
        [UICalendarViewDecoration
            decorationWithColor:red size:2];
    check(colorDeco != nil);
    check(colorDeco->_kind == 1);
    check(colorDeco->_color == red);
    check(colorDeco->_size == 2);
    check(colorDeco->_image == nil);
    NSString *image = @"decoration-image";
    UIColor *blue = [UIColor blueColor];
    UICalendarViewDecoration *imageDeco =
        [UICalendarViewDecoration
            decorationWithImage:image color:blue size:1];
    check(imageDeco != nil);
    check(imageDeco->_kind == 2);
    check(imageDeco->_image == image);
    check(imageDeco->_color == blue);
    check(imageDeco->_size == 1);
    UICalendarViewDecoration *imageOnly =
        [UICalendarViewDecoration
            decorationWithImage:image];
    check(imageOnly != nil);
    check(imageOnly->_kind == 2);
    check(imageOnly->_color == nil);
    check(imageOnly->_size == 1);
    NSString *provider = @"custom-provider";
    UICalendarViewDecoration *customDeco =
        [UICalendarViewDecoration
            decorationWithCustomViewProvider:provider];
    check(customDeco != nil);
    check(customDeco->_kind == 3);
    check(customDeco->_customViewProvider == provider);
    _subject = imageDeco;


    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Nil color, image or
    // provider and unknown
    // size refused; old values
    // stay; description names
    // class.
    check([UICalendarViewDecoration
        decorationWithColor:nil size:1] == nil);
    check([UICalendarViewDecoration
        decorationWithColor:[UIColor redColor]
                       size:3] == nil);
    check([UICalendarViewDecoration
        decorationWithColor:[UIColor redColor]
                       size:-1] == nil);
    check([UICalendarViewDecoration
        decorationWithImage:nil] == nil);
    check([UICalendarViewDecoration
        decorationWithCustomViewProvider:nil] == nil);
    check([[UICalendarViewDecoration alloc]
        initWithCustomViewProvider:nil] == nil);
    check(_subject->_kind == 2);
    check(_subject->_size == 1);
    check([[_subject description]
        containsString:@"UICalendarViewDecoration"]);


    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateCalendarViewDecorationAppDelegate : NSObject {
    UIWindow *_window;
    GateCalendarViewDecorationViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCalendarViewDecorationAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCalendarViewDecorationViewController alloc] init];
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
                [GateCalendarViewDecorationAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
