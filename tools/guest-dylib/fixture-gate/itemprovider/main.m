// App-gate fixture: NSItemProvider edges.
// Single guest process only, no cross-process drag, drop,
// or pasteboard daemon exists here: object and file
// representations register and load in this process, UTI
// conformance lets plain-text load as text or data, file
// loads hand over a copy under tmp unless the
// representation is open-in-place, and block load
// handlers plus preview images answer
// NSItemProviderErrorDomain item-unavailable because the
// bridge cannot mint their completion blocks.
// Labels plus swatch pixels (red ready, green run, blue
// edges). Fixed values; cleans its own root first.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)fileURLWithPath:(NSString *)path;
- (NSString *)path;
- (BOOL)isFileURL;
@end

@interface NSString (GateItemProvider)
+ (NSString *)stringWithContentsOfFile:(NSString *)path
                              encoding:(NSUInteger)encoding
                                 error:(id *)error;
- (BOOL)writeToFile:(NSString *)path
         atomically:(BOOL)atomically
           encoding:(NSUInteger)encoding
              error:(id *)error;
@end

@interface NSFileManager : NSObject
+ (NSFileManager *)defaultManager;
- (BOOL)createDirectoryAtPath:(NSString *)path
    withIntermediateDirectories:(BOOL)intermediates
                     attributes:(NSDictionary *)attributes
                          error:(id *)error;
- (BOOL)removeItemAtPath:(NSString *)path error:(id *)error;
@end

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_fail_lines[8];
// Completion results land in globals: __block captures do
// not link in this fixture toolchain.
static BOOL g_flag;
static BOOL g_open;
static id g_item;
static id g_error;
static NSString *g_text;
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

static NSString *dataText(NSData *data) {
    return [[NSString alloc] initWithData:data encoding:4];
}

@interface GateItemProviderViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSItemProvider *_provider;
    NSString *_root;
    NSString *_notePath;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateItemProviderViewController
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
    [title setText:@"NSItemProvider"];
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

    NSFileManager *fm = [NSFileManager defaultManager];
    _root = @"/tmp/gate-itemprovider";
    [fm removeItemAtPath:_root error:nil];
    check([fm createDirectoryAtPath:_root
        withIntermediateDirectories:YES
                         attributes:nil
                              error:nil]);
    _notePath = [_root stringByAppendingString:@"/note.txt"];
    check([@"file bytes" writeToFile:_notePath
                          atomically:NO
                            encoding:4
                               error:nil]);

    // A string object registers as plain-text and
    // conforms up the UTI chain, never sideways.
    _provider = [[NSItemProvider alloc]
        initWithObject:@"hello provider"];
    check([_provider isKindOfClass:[NSItemProvider class]]);
    check([_provider isKindOfClass:[NSObject class]]);
    check([[NSItemProvider errorDomain]
        isEqualToString:@"NSItemProviderErrorDomain"]);
    check([[_provider registeredTypeIdentifiers] count] == 1);
    check([[[_provider registeredTypeIdentifiers]
        objectAtIndex:0] isEqualToString:@"public.plain-text"]);
    check([_provider
        hasItemConformingToTypeIdentifier:@"public.plain-text"]);
    check([_provider
        hasItemConformingToTypeIdentifier:@"public.text"]);
    check([_provider
        hasItemConformingToTypeIdentifier:@"public.data"]);
    check(![_provider
        hasItemConformingToTypeIdentifier:@"public.image"]);
    check([_provider canLoadObjectOfClass:[NSString class]]);
    check([_provider canLoadObjectOfClass:[NSData class]]);
    check(![_provider canLoadObjectOfClass:[NSURL class]]);
    check([_provider suggestedName] == nil);
    [_provider setSuggestedName:@"greeting.txt"];
    check([[_provider suggestedName]
        isEqualToString:@"greeting.txt"]);

    [_stateLabel setText:gateLabel(@"Provider Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Load the item itself.
    g_flag = NO;
    g_item = nil;
    g_error = nil;
    id progress = [_provider
        loadItemForTypeIdentifier:@"public.plain-text"
        options:nil
        completionHandler:^(id item, id error) {
            g_flag = YES;
            g_item = item;
            g_error = error;
        }];
    check(progress != nil);
    check(g_flag);
    check(g_error == nil);
    check([g_item isEqualToString:@"hello provider"]);

    // Plain-text loads as data through public.text.
    g_flag = NO;
    g_item = nil;
    g_error = nil;
    [_provider
        loadDataRepresentationForTypeIdentifier:@"public.text"
        completionHandler:^(NSData *data, id error) {
            g_flag = YES;
            g_item = data;
            g_error = error;
        }];
    check(g_flag);
    check(g_error == nil);
    check([dataText(g_item) isEqualToString:@"hello provider"]);

    // Load as a string object.
    g_flag = NO;
    g_item = nil;
    [_provider loadObjectOfClass:[NSString class]
        completionHandler:^(id object, id error) {
            g_flag = YES;
            g_item = object;
            g_error = error;
        }];
    check(g_flag);
    check(g_error == nil);
    check([g_item isEqualToString:@"hello provider"]);

    // File load hands over a copy under tmp, not in place,
    // named by suggestedName, with the same bytes.
    g_flag = NO;
    g_item = nil;
    g_open = YES;
    g_error = nil;
    [_provider
        loadFileRepresentationForTypeIdentifier:
            @"public.plain-text"
        completionHandler:^(NSURL *url, BOOL openInPlace,
                            id error) {
            g_flag = YES;
            g_item = url;
            g_open = openInPlace;
            g_error = error;
        }];
    check(g_flag);
    check(g_error == nil);
    check(!g_open);
    check([g_item isFileURL]);
    g_text = [NSString
        stringWithContentsOfFile:[g_item path]
                        encoding:4
                           error:nil];
    check([g_text isEqualToString:@"hello provider"]);
    check([[g_item path] rangeOfString:@"greeting.txt"]
        .location != NSNotFound);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // A file URL registers open-in-place with the type
    // from its extension and the name from its path.
    NSItemProvider *fileProvider = [[NSItemProvider alloc]
        initWithContentsOfURL:[NSURL fileURLWithPath:_notePath]];
    check([[fileProvider suggestedName]
        isEqualToString:@"note.txt"]);
    check([[fileProvider
        registeredTypeIdentifiersWithFileOptions:
            NSItemProviderFileOptionOpenInPlace] count] == 1);
    check([fileProvider
        hasRepresentationConformingToTypeIdentifier:@"public.text"
        fileOptions:NSItemProviderFileOptionOpenInPlace]);
    check([fileProvider canLoadObjectOfClass:[NSURL class]]);

    // In-place load is the original file, openInPlace YES.
    g_flag = NO;
    g_item = nil;
    g_open = NO;
    g_error = nil;
    [fileProvider
        loadInPlaceFileRepresentationForTypeIdentifier:
            @"public.plain-text"
        completionHandler:^(NSURL *url, BOOL openInPlace,
                            id error) {
            g_flag = YES;
            g_item = url;
            g_open = openInPlace;
            g_error = error;
        }];
    check(g_flag);
    check(g_error == nil);
    check(g_open);
    check([[g_item path] isEqualToString:_notePath]);

    // A block load handler registers and lists, but
    // loading it answers item-unavailable: its completion
    // block cannot be minted here.
    NSItemProvider *blockProvider =
        [[NSItemProvider alloc] init];
    check([[blockProvider registeredTypeIdentifiers]
        count] == 0);
    check(![blockProvider canLoadObjectOfClass:[NSString class]]);
    [blockProvider
        registerDataRepresentationForTypeIdentifier:
            @"com.example.blob"
        visibility:NSItemProviderRepresentationVisibilityAll
        loadHandler:^(void (^done)(NSData *, id)) {
            done(nil, nil);
        }];
    check([blockProvider
        hasItemConformingToTypeIdentifier:@"com.example.blob"]);
    g_flag = NO;
    g_item = nil;
    g_error = nil;
    [blockProvider
        loadDataRepresentationForTypeIdentifier:
            @"com.example.blob"
        completionHandler:^(NSData *data, id error) {
            g_flag = YES;
            g_item = data;
            g_error = error;
        }];
    check(g_flag);
    check(g_item == nil);
    check([[g_error domain]
        isEqualToString:@"NSItemProviderErrorDomain"]);
    check([g_error code] == -1000);

    // Missing type and preview image answer the same
    // honest error; the handler itself round-trips.
    g_flag = NO;
    g_error = nil;
    [_provider
        loadItemForTypeIdentifier:@"public.image"
        options:nil
        completionHandler:^(id item, id error) {
            g_flag = YES;
            g_error = error;
        }];
    check(g_flag);
    check([g_error code] == -1000);
    check([_provider previewImageHandler] == nil);
    [_provider setPreviewImageHandler:^(id done, Class cls,
                                        NSDictionary *options) {
    }];
    check([_provider previewImageHandler] != nil);
    g_flag = NO;
    g_error = nil;
    [_provider loadPreviewImageWithOptions:nil
        completionHandler:^(id image, id error) {
            g_flag = YES;
            g_error = error;
        }];
    check(g_flag);
    check([g_error code] == -1000);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateItemProviderAppDelegate : NSObject {
    UIWindow *_window;
    GateItemProviderViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateItemProviderAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateItemProviderViewController alloc] init];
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
                [GateItemProviderAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
