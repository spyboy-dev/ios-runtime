// App-gate fixture:
// shape edges.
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



@interface GateViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    UIShape *_subject;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateViewController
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
    [title setText:@"Shape"];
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
_subject = [[UIShape alloc] init];
    check(_subject != nil);
    check([[_subject kind] isEqualToString:@"rect"]);
    check(doubleEq([_subject cornerRadius], 0));
    check([_subject maskedCorners] == 15);
    check([_subject description] != nil);
    [_stateLabel setText:gateLabel(@"Shape Ready")];
}

- (void)runTapped:(UIButton *)sender {
UIShape *capsule = [UIShape capsuleShape];
    check(capsule != nil && capsule != _subject);
    check([[capsule kind] isEqualToString:@"capsule"]);
    UIShape *rounded = [UIShape
        rectShapeWithCornerRadius:12
                      cornerCurve:1
                    maskedCorners:5];
    check(rounded != nil);
    check(doubleEq([rounded cornerRadius], 12));
    check([rounded cornerCurve] == 1);
    check([rounded maskedCorners] == 5);
    UIShape *fixed = [UIShape
        fixedRectShapeWithRect:CGRectMake(1, 2, 30, 40)
                  cornerRadius:4];
    check([[fixed kind] isEqualToString:@"fixedRect"]);
    check(doubleEq([fixed fixedRect].size.width, 30));
    id bezier = [NSArray arrayWithObject:@"path"];
    UIShape *pathShape = [UIShape shapeWithBezierPath:bezier];
    check([[pathShape kind] isEqualToString:@"bezierPath"]);
    check([pathShape bezierPath] == bezier);
    UIShape *inset = [rounded shapeByApplyingInset:3];
    check(inset != nil && inset != rounded);
    check(doubleEq([inset inset], 3));
    check(doubleEq([rounded inset], 0));
    UIShape *resolved = [rounded resolvedShapeInContext:nil];
    check(resolved != nil);
    check(doubleEq([resolved cornerRadius], 12));
    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
check([_subject isEqual:_subject]);
    check(![_subject isEqual:nil]);
    check([UIShape rectShapeWithCornerRadius:-2] == nil);
    check([UIShape shapeWithBezierPath:nil] == nil);
    check([UIShape shapeWithProvider:nil] == nil);
    UIShape *circle = [UIShape circleShape];
    check([[circle kind] isEqualToString:@"circle"]);
    [_subject init];
    check([[_subject kind] isEqualToString:@"rect"]);
    UIShape *fresh = [[UIShape alloc] initWithCoder:nil];
    check(fresh != nil);
    check([[fresh kind] isEqualToString:@"rect"]);
    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}

@end

@interface GateAppDelegate : NSObject {
    UIWindow *_window;
    GateViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateViewController alloc] init];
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
                [GateAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
