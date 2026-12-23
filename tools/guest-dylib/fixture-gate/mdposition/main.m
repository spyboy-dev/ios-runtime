// App-gate fixture: NSAttributedStringMarkdownSourcePosition
// edges. One-based line/column span held as real values;
// rangeInString: walks the given string and answers the
// span, or {NSNotFound, 0} outside it. No markdown parser
// service here, none faked. Labels plus swatch pixels
// (red ready, green run, blue edges). Fixed values.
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

@interface GateMDPositionViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSAttributedStringMarkdownSourcePosition *_pos;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateMDPositionViewController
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
    [title setText:@"MarkdownSourcePosition"];
    [title setFont:[UIFont boldSystemFontOfSize:24]];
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

    // Line 2 columns 1-6 of "ab\ncdef\ngh" is "cdef\n"
    // starting at offset 3, length 5.
    _pos = [[NSAttributedStringMarkdownSourcePosition alloc]
        initWithStartLine:2 startColumn:1
        endLine:3 endColumn:1];
    check(_pos != nil);
    check([_pos isKindOfClass:
        [NSAttributedStringMarkdownSourcePosition class]]);
    check([_pos isKindOfClass:[NSObject class]]);
    check([_pos startLine] == 2);
    check([_pos startColumn] == 1);
    check([_pos endLine] == 3);
    check([_pos endColumn] == 1);

    [_stateLabel setText:gateLabel(@"Position Ready")];
}

- (void)runTapped:(UIButton *)sender {
    NSString *text = @"ab\ncdef\ngh";
    NSRange r = [_pos rangeInString:text];
    check(r.location == 3);
    check(r.length == 5);
    check([[text substringWithRange:r]
        isEqualToString:@"cdef\n"]);
    // Same-line span: line 1 columns 2-3 is "b".
    NSAttributedStringMarkdownSourcePosition *one =
        [[NSAttributedStringMarkdownSourcePosition alloc]
            initWithStartLine:1 startColumn:2
            endLine:1 endColumn:3];
    NSRange r2 = [one rangeInString:text];
    check(r2.location == 1);
    check(r2.length == 1);
    check([[text substringWithRange:r2]
        isEqualToString:@"b"]);
    check(![one isEqual:_pos]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    NSString *text = @"ab\ncdef\ngh";
    // Copy and equality by held values.
    NSAttributedStringMarkdownSourcePosition *copy =
        [_pos copy];
    check([copy isEqual:_pos]);
    check([copy hash] == [_pos hash]);
    check([copy startLine] == 2);
    // Outside the string answers NSNotFound, length 0.
    NSAttributedStringMarkdownSourcePosition *far =
        [[NSAttributedStringMarkdownSourcePosition alloc]
            initWithStartLine:9 startColumn:1
            endLine:9 endColumn:2];
    NSRange r = [far rangeInString:text];
    check(r.location == NSNotFound);
    check(r.length == 0);
    // Column past its line is outside too.
    NSAttributedStringMarkdownSourcePosition *wide =
        [[NSAttributedStringMarkdownSourcePosition alloc]
            initWithStartLine:1 startColumn:9
            endLine:1 endColumn:10];
    check([wide rangeInString:text].location == NSNotFound);
    // Plain init is zeroes, outside any string.
    NSAttributedStringMarkdownSourcePosition *plain =
        [[NSAttributedStringMarkdownSourcePosition alloc] init];
    check([plain startLine] == 0);
    check([plain rangeInString:text].location == NSNotFound);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateMDPositionAppDelegate : NSObject {
    UIWindow *_window;
    GateMDPositionViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateMDPositionAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateMDPositionViewController alloc] init];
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
                [GateMDPositionAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
