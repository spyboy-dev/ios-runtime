// App-gate fixture: NSMetadataQueryResultGroup and
// NSMetadataQueryAttributeValueTuple edges. Grouping
// bucket and value-list row in this guest process
// only: there is no Spotlight index or metadata
// daemon here and none is faked, so NSMetadataQuery
// never vends either. initWithAttribute:... is a
// runtime extension (Apple publishes no value
// initializer). Labels plus swatch pixels (red ready,
// green run, blue edges). Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)fileURLWithPath:(NSString *)path;
- (NSString *)path;
- (BOOL)isFileURL;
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

@interface GateMetadataGroupViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSMetadataQueryResultGroup *_group;
    NSMetadataQueryAttributeValueTuple *_tuple;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateMetadataGroupViewController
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
    [title setText:@"NSMetadataGroup"];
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

    NSMetadataItem *one = [[NSMetadataItem alloc]
        initWithURL:[NSURL fileURLWithPath:@"/tmp/a.txt"]];
    NSMetadataItem *two = [[NSMetadataItem alloc]
        initWithURL:[NSURL fileURLWithPath:@"/tmp/b.txt"]];
    _group = [[NSMetadataQueryResultGroup alloc]
        initWithAttribute:kMDItemContentType
                    value:@"public.plain-text"
                  results:@[one, two]
                subgroups:nil];
    check([_group isKindOfClass:
        [NSMetadataQueryResultGroup class]]);
    check([_group isKindOfClass:[NSObject class]]);
    check([[_group attribute]
        isEqualToString:kMDItemContentType]);
    check([[_group value]
        isEqualToString:@"public.plain-text"]);
    check([[_group results] count] == 2);
    check([[_group subgroups] count] == 0);
    check([_group resultCount] == 2);
    check([_group resultAtIndex:0] == one);
    _tuple = [[NSMetadataQueryAttributeValueTuple alloc]
        initWithAttribute:kMDItemContentType
                    value:@"public.plain-text"
                    count:2];
    check([_tuple isKindOfClass:
        [NSMetadataQueryAttributeValueTuple class]]);
    check([[_tuple attribute]
        isEqualToString:kMDItemContentType]);
    check([_tuple count] == 2);

    [_stateLabel setText:gateLabel(@"Group Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Nested subgroups: a group with no direct results
    // counts its subgroups' results.
    NSMetadataItem *three = [[NSMetadataItem alloc]
        initWithURL:[NSURL fileURLWithPath:@"/tmp/c.txt"]];
    NSMetadataQueryResultGroup *leaf =
        [[NSMetadataQueryResultGroup alloc]
            initWithAttribute:kMDItemFSName
                        value:@"c.txt"
                      results:@[three]
                    subgroups:nil];
    NSMetadataQueryResultGroup *parent =
        [[NSMetadataQueryResultGroup alloc]
            initWithAttribute:kMDItemContentType
                        value:@"public.plain-text"
                      results:nil
                    subgroups:@[leaf, _group]];
    check([[parent subgroups] count] == 2);
    check([[parent results] count] == 0);
    check([parent resultCount] == 3);
    check([[[parent subgroups] objectAtIndex:0]
        resultAtIndex:0] == three);
    check([[_tuple value]
        isEqualToString:@"public.plain-text"]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Plain init answers nil/empty/zero; equality and
    // copy carry the held values.
    NSMetadataQueryResultGroup *empty =
        [[NSMetadataQueryResultGroup alloc] init];
    check([empty attribute] == nil);
    check([empty value] == nil);
    check([[empty results] count] == 0);
    check([empty resultCount] == 0);
    NSMetadataQueryAttributeValueTuple *bare =
        [[NSMetadataQueryAttributeValueTuple alloc] init];
    check([bare attribute] == nil);
    check([bare count] == 0);
    NSMetadataQueryResultGroup *twin = [_group copy];
    check([_group isEqual:twin]);
    check([_group hash] == [twin hash]);
    check(![_group isEqual:empty]);
    NSMetadataQueryAttributeValueTuple *ttwin =
        [_tuple copy];
    check([_tuple isEqual:ttwin]);
    check([_tuple hash] == [ttwin hash]);
    check(![_tuple isEqual:bare]);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateMetadataGroupAppDelegate : NSObject {
    UIWindow *_window;
    GateMetadataGroupViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateMetadataGroupAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateMetadataGroupViewController alloc] init];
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
                [GateMetadataGroupAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
