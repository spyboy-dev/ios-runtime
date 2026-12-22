// App-gate fixture: NSAffineTransform. The shape apps
// use: +transform identity, translate/rotate/scale
// conveniences prepending like AppKit context operations,
// appendTransform: after the receiver and
// prependTransform: before it, invert undoing scale and
// translation, transformPoint:/transformSize: mapping.
// Host checks exact labels plus swatch pixels (red
// ready, green run, blue edges). Every value is fixed.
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

static BOOL near(double a, double b) {
    double d = a - b;
    return d < 0.000001 && d > -0.000001;
}

@interface GateAffineViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateAffineViewController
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
    [title setText:@"NSAffineTransform"];
    [title setFont:[UIFont boldSystemFontOfSize:28]];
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

    // +transform is a fresh identity; transformStruct
    // reads it back and transformPoint: passes through.
    NSAffineTransform *identity = [NSAffineTransform transform];
    NSAffineTransform *other = [NSAffineTransform transform];
    check(identity != nil);
    check(identity != other);
    check([identity isEqual:other] == YES);
    check([identity hash] == [other hash]);
    NSAffineTransformStruct matrix = [identity transformStruct];
    check(matrix.m11 == 1 && matrix.m12 == 0);
    check(matrix.m21 == 0 && matrix.m22 == 1);
    check(matrix.tX == 0 && matrix.tY == 0);
    NSPoint point = [identity transformPoint:(NSPoint){3, -4}];
    check(point.x == 3 && point.y == -4);
    check([[identity description] length] > 0);

    [_stateLabel setText:gateLabel(@"Affine Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Conveniences prepend: translate then scale scales
    // points before the translation lands, so the
    // translation itself is not scaled.
    NSAffineTransform *transform = [NSAffineTransform transform];
    [transform translateXBy:10 yBy:20];
    [transform scaleBy:2];
    NSAffineTransformStruct matrix = [transform transformStruct];
    check(matrix.m11 == 2 && matrix.m22 == 2);
    check(matrix.tX == 10 && matrix.tY == 20);
    NSPoint point = [transform transformPoint:(NSPoint){1, 1}];
    check(point.x == 12 && point.y == 22);

    // Scale then translate scales the translation.
    NSAffineTransform *scaled = [NSAffineTransform transform];
    [scaled scaleXBy:2 yBy:3];
    [scaled translateXBy:10 yBy:20];
    point = [scaled transformPoint:(NSPoint){1, 1}];
    check(point.x == 22 && point.y == 63);

    // Rotation is counterclockwise: 90 degrees sends
    // (1, 0) to (0, 1); radians agree, -90 undoes.
    NSAffineTransform *rotated = [NSAffineTransform transform];
    [rotated rotateByDegrees:90];
    point = [rotated transformPoint:(NSPoint){1, 0}];
    check(near(point.x, 0) && near(point.y, 1));
    [rotated rotateByRadians:-1.5707963267948966];
    point = [rotated transformPoint:(NSPoint){5, 7}];
    check(near(point.x, 5) && near(point.y, 7));

    // Translate then rotate turns around the translated
    // origin; transformSize: ignores translation and
    // keeps the sign.
    NSAffineTransform *placed = [NSAffineTransform transform];
    [placed translateXBy:100 yBy:100];
    [placed rotateByDegrees:90];
    point = [placed transformPoint:(NSPoint){1, 0}];
    check(near(point.x, 100) && near(point.y, 101));
    NSSize size = [placed transformSize:(NSSize){2, 3}];
    check(near(size.width, -3) && near(size.height, 2));

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // appendTransform: applies the argument after the
    // receiver; prependTransform: before it.
    NSAffineTransform *shift = [NSAffineTransform transform];
    [shift setTransformStruct:
        (NSAffineTransformStruct){1, 0, 0, 1, 10, 0}];
    NSAffineTransform *grow = [NSAffineTransform transform];
    [grow scaleBy:2];
    NSAffineTransform *appended = [shift copy];
    check(appended != shift);
    [appended appendTransform:grow];
    NSPoint point = [appended transformPoint:(NSPoint){1, 0}];
    check(point.x == 22 && point.y == 0);
    NSAffineTransform *prepended = [shift copy];
    [prepended prependTransform:grow];
    point = [prepended transformPoint:(NSPoint){1, 0}];
    check(point.x == 12 && point.y == 0);
    // Copy is independent; nil append changes nothing.
    [appended scaleBy:10];
    point = [shift transformPoint:(NSPoint){1, 0}];
    check(point.x == 11 && point.y == 0);
    [shift appendTransform:nil];
    check([shift transformStruct].tX == 10);

    // invert undoes scale and translation; inverting
    // again restores. A singular matrix is unchanged.
    NSAffineTransform *inverse = [NSAffineTransform transform];
    [inverse setTransformStruct:
        (NSAffineTransformStruct){2, 0, 0, 4, 10, 20}];
    [inverse invert];
    NSAffineTransformStruct matrix = [inverse transformStruct];
    check(matrix.m11 == 0.5 && matrix.m22 == 0.25);
    check(matrix.tX == -5 && matrix.tY == -5);
    point = [inverse transformPoint:(NSPoint){12, 24}];
    check(point.x == 1 && point.y == 1);
    [inverse invert];
    check([inverse transformStruct].m11 == 2);
    NSAffineTransform *singular = [NSAffineTransform transform];
    [singular setTransformStruct:
        (NSAffineTransformStruct){1, 2, 2, 4, 5, 6}];
    [singular invert];
    matrix = [singular transformStruct];
    check(matrix.m11 == 1 && matrix.m22 == 4 && matrix.tX == 5);

    // initWithTransform: copies, independent after; nil
    // is identity. concat and set change nothing.
    NSAffineTransform *seeded = [[NSAffineTransform alloc]
        initWithTransform:inverse];
    check([seeded isEqual:inverse] == YES);
    [seeded scaleBy:3];
    check([inverse transformStruct].m11 == 2);
    NSAffineTransform *nilSeeded = [[NSAffineTransform alloc]
        initWithTransform:nil];
    check([nilSeeded transformStruct].m11 == 1);
    check([nilSeeded transformStruct].tX == 0);
    [inverse concat];
    [inverse set];
    check([inverse transformStruct].m11 == 2);
    check([inverse isEqual:nil] == NO);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateAffineAppDelegate : NSObject {
    UIWindow *_window;
    GateAffineViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateAffineAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateAffineViewController alloc] init];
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
                [GateAffineAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
