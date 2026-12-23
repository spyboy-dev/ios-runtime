// App-gate fixture: NSMetadataItem edges.
// One file URL in this guest process only: attributes
// are read from the real file at access time (path,
// name, size, dates, content type). There is no
// Spotlight index or metadata daemon here and none is
// faked, so indexed attributes answer nil. Labels
// plus swatch pixels (red ready, green run, blue
// edges). Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)fileURLWithPath:(NSString *)path;
- (NSString *)path;
- (BOOL)isFileURL;
@end

@interface NSString (GateMetadataItem)
- (BOOL)writeToFile:(NSString *)path
         atomically:(BOOL)atomically
           encoding:(NSUInteger)encoding
              error:(id *)error;
@end

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_fail_lines[8];
static BOOL g_flag;
static id g_item;
static id g_error;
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

@interface GateMetadataItemViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSMetadataItem *_item;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateMetadataItemViewController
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
    [title setText:@"NSMetadataItem"];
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

    check([@"hello" writeToFile:@"/tmp/gate-note.txt"
        atomically:NO encoding:4 error:&g_error]);
    _item = [[NSMetadataItem alloc]
        initWithURL:[NSURL fileURLWithPath:@"/tmp/gate-note.txt"]];
    check([_item isKindOfClass:[NSMetadataItem class]]);
    check([_item isKindOfClass:[NSObject class]]);
    check([[_item valueForAttribute:kMDItemPath]
        isEqualToString:@"/tmp/gate-note.txt"]);
    check([[_item valueForAttribute:kMDItemFSName]
        isEqualToString:@"gate-note.txt"]);
    check([[_item valueForAttribute:kMDItemDisplayName]
        isEqualToString:@"gate-note.txt"]);
    check([[_item valueForAttribute:kMDItemFSSize]
        longLongValue] == 5);
    check([[_item valueForAttribute:kMDItemContentType]
        isEqualToString:@"public.plain-text"]);
    check([[_item attributes] count] >= 6);

    [_stateLabel setText:gateLabel(@"Item Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Real filesystem values; indexed attributes nil
    // because no Spotlight index exists here.
    check([[_item valueForAttribute:
        kMDItemContentTypeTree] count] == 4);
    check([_item valueForAttribute:
        kMDItemContentModificationDate] != nil);
    check([_item valueForAttribute:@"kMDItemAuthors"] == nil);
    check([_item valueForAttribute:@"bogus"] == nil);
    NSDictionary *values = [_item valuesForAttributes:
        @[kMDItemFSName, @"kMDItemAuthors"]];
    check([values count] == 1);
    check([[values objectForKey:kMDItemFSName]
        isEqualToString:@"gate-note.txt"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Missing file keeps path-derived values only;
    // plain init has no attributes; equality by path.
    NSMetadataItem *gone = [[NSMetadataItem alloc]
        initWithURL:[NSURL
            fileURLWithPath:@"/tmp/gate-gone.png"]];
    check([gone valueForAttribute:kMDItemFSSize] == nil);
    check([[gone valueForAttribute:kMDItemContentType]
        isEqualToString:@"public.png"]);
    NSMetadataItem *empty = [[NSMetadataItem alloc] init];
    check([[empty attributes] count] == 0);
    check([empty valueForAttribute:kMDItemPath] == nil);
    NSMetadataItem *twin = [[NSMetadataItem alloc]
        initWithURL:[NSURL
            fileURLWithPath:@"/tmp/gate-note.txt"]];
    check([_item isEqual:twin]);
    check([_item hash] == [twin hash]);
    check(![_item isEqual:gone]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateMetadataItemAppDelegate : NSObject {
    UIWindow *_window;
    GateMetadataItemViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateMetadataItemAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateMetadataItemViewController alloc] init];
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
                [GateMetadataItemAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
