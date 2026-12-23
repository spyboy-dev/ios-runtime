// App-gate fixture: NSHTTPURLResponse edges.
// Status code and header fields are held as real
// values; MIMEType, textEncodingName and
// expectedContentLength derive from the Content-Type
// and Content-Length headers. Header lookup is
// case-insensitive, allHeaderFields is fresh each
// call, localizedStringForStatusCode covers known
// and unknown codes. Invalid input raises on the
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

static NSDictionary *gateHeaders(void) {
    return [NSDictionary dictionaryWithObjectsAndKeys:
        @"application/pdf; charset=utf-8", @"Content-Type",
        @"4096", @"Content-Length",
        @"widen95", @"X-Gate",
        nil];
}

@interface GateHTTPResponseViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSHTTPURLResponse *_response;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateHTTPResponseViewController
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
    [title setText:@"NSHTTPURLResponse"];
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
    _response = [[NSHTTPURLResponse alloc]
        initWithURL:url
        statusCode:200
        HTTPVersion:@"HTTP/1.1"
        headerFields:gateHeaders()];
    check(_response != nil);
    check([_response isKindOfClass:[NSHTTPURLResponse class]]);
    check([_response isKindOfClass:[NSURLResponse class]]);
    check([[[_response URL] absoluteString]
        isEqualToString:
            @"https://example.com/files/report%20final"]);
    check([_response statusCode] == 200);
    check([[_response MIMEType]
        isEqualToString:@"application/pdf"]);
    check([[_response textEncodingName]
        isEqualToString:@"utf-8"]);
    check([_response expectedContentLength] == 4096);
    check([[_response suggestedFilename]
        isEqualToString:@"report final.pdf"]);
    check([[_response valueForHTTPHeaderField:@"x-gate"]
        isEqualToString:@"widen95"]);
    check([_response valueForHTTPHeaderField:@"X-Absent"] == nil);

    [_stateLabel setText:gateLabel(@"HTTPResponse Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // allHeaderFields is a fresh dictionary each call
    // holding the same entries.
    NSDictionary *all1 = [_response allHeaderFields];
    NSDictionary *all2 = [_response allHeaderFields];
    check(all1 != nil);
    check(all1 != all2);
    check([all1 count] == 3);
    check([[all1 objectForKey:@"X-Gate"]
        isEqualToString:@"widen95"]);
    check([[all1 objectForKey:@"Content-Length"]
        isEqualToString:@"4096"]);
    // Localized status text, unknown code included.
    check([[NSHTTPURLResponse
        localizedStringForStatusCode:200]
        isEqualToString:@"OK"]);
    check([[NSHTTPURLResponse
        localizedStringForStatusCode:404]
        isEqualToString:@"Not Found"]);
    check([[NSHTTPURLResponse
        localizedStringForStatusCode:599]
        isEqualToString:@"Unknown"]);
    // Copy is distinct and equal; description names
    // the class and MIME type.
    NSHTTPURLResponse *copy = [_response copy];
    check(copy != nil);
    check(copy != _response);
    check([_response isEqual:copy]);
    check([copy statusCode] == 200);
    check(![_response isEqual:nil]);
    check([[_response description]
        containsString:@"NSHTTPURLResponse"]);
    check([[_response description]
        containsString:@"application/pdf"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Bad Content-Length and no Content-Type: nil
    // MIME/encoding, unknown length, not equal.
    NSHTTPURLResponse *bare = [[NSHTTPURLResponse alloc]
        initWithURL:[NSURL URLWithString:
            @"https://example.com/files/report%20final"]
        statusCode:404
        HTTPVersion:nil
        headerFields:[NSDictionary
            dictionaryWithObject:@"soon"
            forKey:@"Content-Length"]];
    check([bare statusCode] == 404);
    check([bare MIMEType] == nil);
    check([bare textEncodingName] == nil);
    check([bare expectedContentLength] == -1);
    check([[bare allHeaderFields] count] == 1);
    check(![_response isEqual:bare]);
    // Nil headerFields: empty dictionary, nil lookup.
    NSHTTPURLResponse *empty = [[NSHTTPURLResponse alloc]
        initWithURL:[NSURL URLWithString:
            @"https://example.com/download"]
        statusCode:301
        HTTPVersion:@"HTTP/2"
        headerFields:nil];
    check([[empty allHeaderFields] count] == 0);
    check([empty valueForHTTPHeaderField:@"X-Gate"] == nil);
    check([empty expectedContentLength] == -1);
    check([[empty suggestedFilename]
        isEqualToString:@"download"]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateHTTPResponseAppDelegate : NSObject {
    UIWindow *_window;
    GateHTTPResponseViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateHTTPResponseAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateHTTPResponseViewController alloc] init];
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
                [GateHTTPResponseAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
