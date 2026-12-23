// App-gate fixture: NSURLResponse edges.
// URL, MIMEType, expectedContentLength and
// textEncodingName are held as real values;
// suggestedFilename is the percent-decoded last path
// component with a MIME extension appended when it
// has none, else "Unknown". Equality, hash and copy
// are by held values. Invalid input raises on the
// host and is proven in the foundation unit test
// instead of here. Labels plus swatch pixels (red
// ready, green run, blue edges).
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
- (NSString *)absoluteString;
@end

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

@interface GateURLResponseViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLResponse *_response;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateURLResponseViewController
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
    [title setText:@"NSURLResponse"];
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

    NSURL *url = [NSURL URLWithString:
        @"https://example.com/files/report%20final"];
    _response = [[NSURLResponse alloc]
        initWithURL:url
        MIMEType:@"application/pdf"
        expectedContentLength:4096
        textEncodingName:@"utf-8"];
    check(_response != nil);
    check([_response isKindOfClass:[NSURLResponse class]]);
    check([_response isKindOfClass:[NSObject class]]);
    check([[[_response URL] absoluteString]
        isEqualToString:
            @"https://example.com/files/report%20final"]);
    check([[_response MIMEType]
        isEqualToString:@"application/pdf"]);
    check([_response expectedContentLength] == 4096);
    check([[_response textEncodingName]
        isEqualToString:@"utf-8"]);
    check([[_response suggestedFilename]
        isEqualToString:@"report final.pdf"]);

    [_stateLabel setText:gateLabel(@"URLResponse Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Twin with a distinct NSURL of the same string
    // is equal with the same hash; copy is distinct.
    NSURLResponse *twin = [[NSURLResponse alloc]
        initWithURL:[NSURL URLWithString:
            @"https://example.com/files/report%20final"]
        MIMEType:@"application/pdf"
        expectedContentLength:4096
        textEncodingName:@"utf-8"];
    check([_response isEqual:twin]);
    check([_response hash] == [twin hash]);
    NSURLResponse *copy = [_response copy];
    check(copy != nil);
    check(copy != _response);
    check([_response isEqual:copy]);
    check(![_response isEqual:nil]);
    check([[_response description]
        containsString:@"NSURLResponse"]);
    check([[_response description]
        containsString:@"application/pdf"]);
    // Nil MIME/encoding and unknown length are held;
    // a filename with an extension is left alone.
    NSURLResponse *named = [[NSURLResponse alloc]
        initWithURL:[NSURL URLWithString:
            @"https://example.com/a/archive.zip?dl=1"]
        MIMEType:nil
        expectedContentLength:NSURLResponseUnknownLength
        textEncodingName:nil];
    check([named MIMEType] == nil);
    check([named textEncodingName] == nil);
    check([named expectedContentLength] == -1);
    check([[named suggestedFilename]
        isEqualToString:@"archive.zip"]);
    check(![_response isEqual:named]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Plain init: nil values, unknown length, Unknown.
    NSURLResponse *plain = [[NSURLResponse alloc] init];
    check(plain != nil);
    check([plain URL] == nil);
    check([plain MIMEType] == nil);
    check([plain textEncodingName] == nil);
    check([plain expectedContentLength] == -1);
    check([[plain suggestedFilename]
        isEqualToString:@"Unknown"]);
    // Root URL has no last component: Unknown.
    NSURLResponse *root = [[NSURLResponse alloc]
        initWithURL:[NSURL URLWithString:
            @"https://example.com/"]
        MIMEType:@"text/html"
        expectedContentLength:0
        textEncodingName:nil];
    check([[root suggestedFilename]
        isEqualToString:@"Unknown"]);
    check([root expectedContentLength] == 0);
    // Extensionless component gains the MIME extension.
    NSURLResponse *page = [[NSURLResponse alloc]
        initWithURL:[NSURL URLWithString:
            @"https://example.com/download"]
        MIMEType:@"text/html"
        expectedContentLength:12
        textEncodingName:@"utf-8"];
    check([[page suggestedFilename]
        isEqualToString:@"download.html"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateURLResponseAppDelegate : NSObject {
    UIWindow *_window;
    GateURLResponseViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateURLResponseAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateURLResponseViewController alloc] init];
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
                [GateURLResponseAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
