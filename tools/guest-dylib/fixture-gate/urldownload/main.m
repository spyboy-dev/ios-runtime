// App-gate fixture:
// NSURLDownload edges.
// Request, delegate, resume data, destination,
// allow-overwrite, deletes-file-upon-failure
// and cancel state held as real values
// in-process; no download happens.
// Invalid values raise in the foundation unit
// test; the guest reaches valid values only.
// Labels plus swatch (red/green/blue).
#import "GuestUIKit.h"

@class UIApplication;
@interface NSURL : NSObject
+ (NSURL *)URLWithString:(NSString *)string;
@end
@interface NSURLRequest : NSObject
+ (NSURLRequest *)requestWithURL:(NSURL *)url;
@end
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

@interface GateURLDownloadViewController
    : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSURLDownload *_dl;
    NSURLDownload *_other;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateURLDownloadViewController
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
    [title setText:@"URLDownload"];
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

    // Plain init holds no request, resume data
    // or destination; deletes file upon failure.
    _dl = [[NSURLDownload alloc] init];
    check(_dl != nil);
    check([_dl isKindOfClass:[NSURLDownload class]]);
    check([_dl request] == nil);
    check([_dl resumeData] == nil);
    check([_dl deletesFileUponFailure]);
    check([[_dl description]
        containsString:@"NSURLDownload"]);
    check([[_dl description]
        containsString:@"request: none"]);
    check([[_dl description]
        containsString:@"destination: none"]);
    check([[_dl description]
        containsString:@"cancelled: false"]);

    [_stateLabel setText:gateLabel(@"URLDownload Ready")];
}

- (void)runTapped:(UIButton *)sender {
    NSURLRequest *request = [NSURLRequest
        requestWithURL:[NSURL
            URLWithString:@"https://example.com/f.zip"]];
    // No decoded resume in-process.
    check(![NSURLDownload
        canResumeDownloadDecodedWithEncodingMIMEType:
            @"application/gzip"]);
    _dl = [[NSURLDownload alloc]
        initWithRequest:request delegate:self];
    check([_dl request] == request);
    check([_dl resumeData] == nil);
    check([[_dl description]
        containsString:@"request: set"]);
    [_dl setDestination:@"/tmp/f.zip"
        allowOverwrite:YES];
    check([[_dl description]
        containsString:@"destination: /tmp/f.zip"]);
    check([[_dl description]
        containsString:@"allowOverwrite: true"]);
    [_dl setDeletesFileUponFailure:NO];
    check(![_dl deletesFileUponFailure]);
    check([_dl isEqual:_dl]);
    check(![_dl isEqual:nil]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    NSData *data = [NSData dataWithBytes:"resume" length:6];
    // Resume init holds data and path, no request.
    _other = [[NSURLDownload alloc]
        initWithResumeData:data delegate:nil
        path:@"/tmp/g.zip"];
    check([_other resumeData] == data);
    check([_other request] == nil);
    check([[_other description]
        containsString:@"resumeData: set"]);
    check([[_other description]
        containsString:@"destination: /tmp/g.zip"]);
    [_other cancel];
    check([[_other description]
        containsString:@"cancelled: true"]);
    // A second download is not equal and
    // hashes differently.
    check(_other != _dl);
    check(![_dl isEqual:_other]);
    check([_dl hash] != [_other hash]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateURLDownloadAppDelegate : NSObject {
    UIWindow *_window;
    GateURLDownloadViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateURLDownloadAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateURLDownloadViewController alloc] init];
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
                [GateURLDownloadAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
