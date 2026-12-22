// App-gate fixture: ByteCount. The NSByteCountFormatter
// shape nearly every real app uses for file sizes: file
// style defaults with nonnumeric zero, memory/binary
// scaling and KiB labels, allowed-units caps with grouped
// counts, rounding promotion, actual byte count, copy
// independence, and nil answers. Host checks exact labels
// plus swatch pixels (red ready, green styles, blue
// edges). Every count is fixed.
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

@interface GateByteCountViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSByteCountFormatter *_formatter;
}
- (void)stylesTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateByteCountViewController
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
    [title setText:@"ByteCount"];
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

    [self buttonWithTitle:@"Styles" x:60
        action:@selector(stylesTapped:) inView:view];
    [self buttonWithTitle:@"Edges" x:220
        action:@selector(edgesTapped:) inView:view];

    _formatter = [[NSByteCountFormatter alloc] init];

    // Defaults: file style, UseDefault units, adaptive,
    // nonnumeric zero, count and unit included.
    check([_formatter countStyle] ==
        NSByteCountFormatterCountStyleFile);
    check([_formatter allowedUnits] ==
        NSByteCountFormatterUseDefault);
    check([_formatter isAdaptive]);
    check([_formatter allowsNonnumericFormatting]);
    check([_formatter includesCount]);
    check([_formatter includesUnit]);
    check(![_formatter includesActualByteCount]);
    check([[_formatter stringFromByteCount:0]
        isEqualToString:@"Zero bytes"]);
    check([[_formatter stringFromByteCount:1]
        isEqualToString:@"1 byte"]);
    check([[_formatter stringFromByteCount:500]
        isEqualToString:@"500 bytes"]);
    check([[_formatter stringFromByteCount:1500]
        isEqualToString:@"1.5 KB"]);
    check([[_formatter stringFromByteCount:12345]
        isEqualToString:@"12.3 KB"]);
    check([[_formatter stringFromByteCount:-12345]
        isEqualToString:@"-12.3 KB"]);
    check([[_formatter stringFromByteCount:1234567]
        isEqualToString:@"1.23 MB"]);

    // Rounding promotes; never "1,000 KB".
    check([[_formatter stringFromByteCount:999499]
        isEqualToString:@"999 KB"]);
    check([[_formatter stringFromByteCount:999950]
        isEqualToString:@"1 MB"]);

    [_stateLabel setText:gateLabel(@"ByteCount Ready")];
}

- (void)stylesTapped:(UIButton *)sender {
    // Class one-shot per style: memory scales by 1024
    // with KB labels, binary switches to KiB labels.
    check([[NSByteCountFormatter stringFromByteCount:1500
        countStyle:NSByteCountFormatterCountStyleFile]
        isEqualToString:@"1.5 KB"]);
    check([[NSByteCountFormatter stringFromByteCount:1536
        countStyle:NSByteCountFormatterCountStyleMemory]
        isEqualToString:@"1.5 KB"]);
    check([[NSByteCountFormatter stringFromByteCount:1536
        countStyle:NSByteCountFormatterCountStyleBinary]
        isEqualToString:@"1.5 KiB"]);
    check([[NSByteCountFormatter stringFromByteCount:1048576
        countStyle:NSByteCountFormatterCountStyleBinary]
        isEqualToString:@"1 MiB"]);
    check([[NSByteCountFormatter stringFromByteCount:1048575
        countStyle:NSByteCountFormatterCountStyleBinary]
        isEqualToString:@"1 MiB"]);
    check([[NSByteCountFormatter stringFromByteCount:2500000
        countStyle:NSByteCountFormatterCountStyleDecimal]
        isEqualToString:@"2.5 MB"]);

    // Instance style switch and back.
    [_formatter setCountStyle:
        NSByteCountFormatterCountStyleBinary];
    check([[_formatter stringFromByteCount:1536]
        isEqualToString:@"1.5 KiB"]);
    [_formatter setCountStyle:
        NSByteCountFormatterCountStyleFile];
    check([[_formatter stringFromByteCount:1500]
        isEqualToString:@"1.5 KB"]);

    // Allowed units cap scaling; counts group.
    [_formatter setAllowedUnits:NSByteCountFormatterUseKB];
    check([[_formatter stringFromByteCount:2000000]
        isEqualToString:@"2,000 KB"]);
    check([[_formatter stringFromByteCount:500]
        isEqualToString:@"0.5 KB"]);
    [_formatter setAllowedUnits:NSByteCountFormatterUseBytes];
    check([[_formatter stringFromByteCount:1234567]
        isEqualToString:@"1,234,567 bytes"]);
    [_formatter setAllowedUnits:NSByteCountFormatterUseDefault];

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Styles Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Actual byte count, grouped.
    [_formatter setIncludesActualByteCount:YES];
    check([[_formatter stringFromByteCount:1500000]
        isEqualToString:@"1.5 MB (1,500,000 bytes)"]);
    [_formatter setIncludesActualByteCount:NO];

    // Zero pads keep adaptive fraction digits.
    [_formatter setZeroPadsFractionDigits:YES];
    check([[_formatter stringFromByteCount:1000000]
        isEqualToString:@"1.00 MB"]);
    [_formatter setZeroPadsFractionDigits:NO];

    // Nonnumeric off renders a numeric zero.
    [_formatter setAllowsNonnumericFormatting:NO];
    check([[_formatter stringFromByteCount:0]
        isEqualToString:@"0 bytes"]);
    [_formatter setAllowsNonnumericFormatting:YES];

    // Count/unit inclusion switches.
    [_formatter setIncludesUnit:NO];
    check([[_formatter stringFromByteCount:1500]
        isEqualToString:@"1.5"]);
    [_formatter setIncludesUnit:YES];
    [_formatter setIncludesCount:NO];
    check([[_formatter stringFromByteCount:1500]
        isEqualToString:@"KB"]);
    [_formatter setIncludesCount:YES];

    // stringForObjectValue: a number renders; nil and a
    // non-number answer nil.
    check([[_formatter stringForObjectValue:
        [NSNumber numberWithLongLong:1500]]
        isEqualToString:@"1.5 KB"]);
    check([_formatter stringForObjectValue:nil] == nil);
    check([_formatter stringForObjectValue:@"1500"] == nil);

    // Copy is distinct and independent.
    NSByteCountFormatter *copy = [_formatter copy];
    check(copy != _formatter);
    [copy setCountStyle:NSByteCountFormatterCountStyleBinary];
    check([_formatter countStyle] ==
        NSByteCountFormatterCountStyleFile);
    check([[copy stringFromByteCount:1536]
        isEqualToString:@"1.5 KiB"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateByteCountAppDelegate : NSObject {
    UIWindow *_window;
    GateByteCountViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateByteCountAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateByteCountViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateByteCountAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
