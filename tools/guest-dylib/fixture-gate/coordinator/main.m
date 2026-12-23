// App-gate fixture: NSFileCoordinator edges.
// Single guest process only, no cross-process arbitration
// exists here: presenter registration, purposeIdentifier,
// coordinated read/write/move/delete with the guest doing
// the file work inside the accessor, read+write two-item
// coordination, NSFileAccessIntent access on a queue,
// ForUploading snapshot copy, cancel failing the next
// coordination with NSUserCancelledError, and presenter
// didChange/didMove callbacks after the accessor runs.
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

@interface NSString (GateCoordinator)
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
- (BOOL)fileExistsAtPath:(NSString *)path;
- (BOOL)createFileAtPath:(NSString *)path
                contents:(NSData *)contents
              attributes:(NSDictionary *)attributes;
- (BOOL)createDirectoryAtPath:(NSString *)path
    withIntermediateDirectories:(BOOL)intermediates
                     attributes:(NSDictionary *)attributes
                          error:(id *)error;
- (BOOL)removeItemAtPath:(NSString *)path error:(id *)error;
- (BOOL)moveItemAtPath:(NSString *)src
                toPath:(NSString *)dst
                 error:(id *)error;
@end

static NSInteger g_failures = 0;
static NSInteger g_first_fail = 0;
static NSInteger g_fail_lines[8];
// Accessor results land in globals: __block captures do
// not link in this fixture toolchain.
static BOOL g_flag;
static BOOL g_flag2;
static NSString *g_text;
static NSString *g_text2;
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

static NSString *readFile(NSString *path) {
    return [NSString stringWithContentsOfFile:path
                                     encoding:4
                                        error:nil];
}

@interface GatePresenter : NSObject <NSFilePresenter> {
@public
    NSInteger _changes;
    NSInteger _moves;
    NSString *_lastMovePath;
    NSURL *_url;
}
@end

@implementation GatePresenter
- (NSURL *)presentedItemURL { return _url; }
- (NSOperationQueue *)presentedItemOperationQueue {
    return [NSOperationQueue mainQueue];
}
- (void)presentedItemDidChange { _changes++; }
- (void)presentedItemDidMoveToURL:(NSURL *)newURL {
    _moves++;
    _lastMovePath = [newURL path];
}
@end

@interface GateCoordinatorViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    GatePresenter *_presenter;
    NSFileCoordinator *_coordinator;
    NSString *_root;
    NSString *_notePath;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateCoordinatorViewController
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
    [title setText:@"NSFileCoordinator"];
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
    _root = @"/tmp/gate-coordinator";
    [fm removeItemAtPath:_root error:nil];
    check([fm createDirectoryAtPath:_root
        withIntermediateDirectories:YES
                         attributes:nil
                              error:nil]);
    _notePath = [_root stringByAppendingString:@"/note.txt"];
    check([@"hello" writeToFile:_notePath
                     atomically:NO
                       encoding:4
                          error:nil]);

    // Presenter registration and purpose.
    _presenter = [[GatePresenter alloc] init];
    _presenter->_url = [NSURL fileURLWithPath:_notePath];
    [NSFileCoordinator addFilePresenter:_presenter];
    [NSFileCoordinator addFilePresenter:_presenter];
    check([[NSFileCoordinator filePresenters] count] == 1);
    check([[NSFileCoordinator filePresenters] objectAtIndex:0]
        == _presenter);
    _coordinator = [[NSFileCoordinator alloc]
        initWithFilePresenter:nil];
    check([_coordinator isKindOfClass:
        [NSFileCoordinator class]]);
    check([_coordinator isKindOfClass:[NSObject class]]);
    check([_coordinator purposeIdentifier] == nil);
    [_coordinator setPurposeIdentifier:@"gate-purpose"];
    check([[_coordinator purposeIdentifier]
        isEqualToString:@"gate-purpose"]);

    // Coordinated read: accessor sees the URL and the
    // file bytes; no presenter callback for a read.
    g_flag = NO;
    g_text = nil;
    id error = nil;
    [_coordinator
        coordinateReadingItemAtURL:
            [NSURL fileURLWithPath:_notePath]
        options:0
        error:&error
        byAccessor:^(NSURL *newURL) {
            g_flag = YES;
            check([[newURL path] isEqualToString:_notePath]);
            g_text = readFile([newURL path]);
        }];
    check(g_flag);
    check(error == nil);
    check([g_text isEqualToString:@"hello"]);
    check(_presenter->_changes == 0);

    // Intents carry URL and options.
    NSFileAccessIntent *readIntent =
        [NSFileAccessIntent
            readingIntentWithURL:
                [NSURL fileURLWithPath:_notePath]
            options:NSFileCoordinatorReadingWithoutChanges];
    check([[readIntent URL] isFileURL]);
    check([[[readIntent URL] path] isEqualToString:_notePath]);
    check([readIntent options]
        == NSFileCoordinatorReadingWithoutChanges);
    NSFileAccessIntent *writeIntent =
        [NSFileAccessIntent
            writingIntentWithURL:
                [NSURL fileURLWithPath:_notePath]
            options:NSFileCoordinatorWritingForReplacing];
    check([writeIntent options]
        == NSFileCoordinatorWritingForReplacing);

    [_stateLabel setText:gateLabel(@"Coord Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Coordinated write: guest writes inside the accessor,
    // presenter hears didChange after it.
    g_flag = NO;
    id error = nil;
    NSInteger changes = _presenter->_changes;
    [_coordinator
        coordinateWritingItemAtURL:
            [NSURL fileURLWithPath:_notePath]
        options:NSFileCoordinatorWritingForReplacing
        error:&error
        byAccessor:^(NSURL *newURL) {
            g_flag = YES;
            check([@"world" writeToFile:[newURL path]
                             atomically:NO
                               encoding:4
                                  error:nil]);
        }];
    check(g_flag);
    check(error == nil);
    check([readFile(_notePath) isEqualToString:@"world"]);
    check(_presenter->_changes == changes + 1);

    // Read+write two-item coordination copies note to a
    // second file inside one accessor.
    NSString *copyPath =
        [_root stringByAppendingString:@"/copy.txt"];
    g_flag = NO;
    [_coordinator
        coordinateReadingItemAtURL:
            [NSURL fileURLWithPath:_notePath]
        options:0
        writingItemAtURL:[NSURL fileURLWithPath:copyPath]
        options:0
        error:&error
        byAccessor:^(NSURL *newReadingURL,
                     NSURL *newWritingURL) {
            g_flag = YES;
            check([readFile([newReadingURL path])
                writeToFile:[newWritingURL path]
                 atomically:NO
                   encoding:4
                      error:nil]);
        }];
    check(g_flag);
    check(error == nil);
    check([readFile(copyPath) isEqualToString:@"world"]);

    // Intent access on a queue grants with a nil error.
    g_flag = NO;
    g_flag2 = NO;
    NSArray *intents = [NSArray arrayWithObjects:
        [NSFileAccessIntent
            readingIntentWithURL:
                [NSURL fileURLWithPath:_notePath]
            options:0],
        [NSFileAccessIntent
            writingIntentWithURL:
                [NSURL fileURLWithPath:copyPath]
            options:0],
        nil];
    changes = _presenter->_changes;
    [_coordinator coordinateAccessWithIntents:intents
        queue:[NSOperationQueue mainQueue]
        byAccessor:^(id accessError) {
            g_flag = YES;
            g_flag2 = accessError == nil;
        }];
    check(g_flag);
    check(g_flag2);
    check(_presenter->_changes == changes + 1);

    // Coordinated move with will/did notices.
    NSString *movedPath =
        [_root stringByAppendingString:@"/moved.txt"];
    NSURL *copyURL = [NSURL fileURLWithPath:copyPath];
    NSURL *movedURL = [NSURL fileURLWithPath:movedPath];
    [_coordinator itemAtURL:copyURL willMoveToURL:movedURL];
    check(_presenter->_moves == 0);
    g_flag = NO;
    [_coordinator
        coordinateWritingItemAtURL:copyURL
        options:NSFileCoordinatorWritingForMoving
        error:&error
        byAccessor:^(NSURL *newURL) {
            g_flag = YES;
            check([[NSFileManager defaultManager]
                moveItemAtPath:[newURL path]
                        toPath:movedPath
                         error:nil]);
        }];
    check(g_flag);
    check(error == nil);
    [_coordinator itemAtURL:copyURL didMoveToURL:movedURL];
    check(_presenter->_moves == 1);
    check([_presenter->_lastMovePath
        isEqualToString:movedPath]);
    check([readFile(movedPath) isEqualToString:@"world"]);
    check(![[NSFileManager defaultManager]
        fileExistsAtPath:copyPath]);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // ForUploading hands the accessor a snapshot copy
    // under tmp with the same bytes, not the original.
    g_text = nil;
    g_text2 = nil;
    id error = nil;
    [_coordinator
        coordinateReadingItemAtURL:
            [NSURL fileURLWithPath:_notePath]
        options:NSFileCoordinatorReadingForUploading
        error:&error
        byAccessor:^(NSURL *newURL) {
            g_text = [newURL path];
            g_text2 = readFile(g_text);
        }];
    check(error == nil);
    check([g_text hasPrefix:@"/tmp/coordinated-upload-"]);
    check(![g_text isEqualToString:_notePath]);
    check([g_text2 isEqualToString:@"world"]);
    check([readFile(_notePath) isEqualToString:@"world"]);

    // Cancel fails the next coordination: no accessor,
    // NSUserCancelledError in NSCocoaErrorDomain. The
    // coordinator then works again.
    [_coordinator cancel];
    g_flag = NO;
    error = nil;
    [_coordinator
        coordinateReadingItemAtURL:
            [NSURL fileURLWithPath:_notePath]
        options:0
        error:&error
        byAccessor:^(NSURL *newURL) {
            g_flag = YES;
        }];
    check(!g_flag);
    check(error != nil);
    check([[error domain]
        isEqualToString:@"NSCocoaErrorDomain"]);
    check([error code] == 3072);
    g_flag = NO;
    error = nil;
    [_coordinator
        coordinateReadingItemAtURL:
            [NSURL fileURLWithPath:_notePath]
        options:0
        error:&error
        byAccessor:^(NSURL *newURL) {
            g_flag = YES;
        }];
    check(g_flag);
    check(error == nil);

    // Coordinated delete removes inside the accessor and
    // notifies the presenter.
    NSString *movedPath =
        [_root stringByAppendingString:@"/moved.txt"];
    NSInteger changes = _presenter->_changes;
    g_flag = NO;
    [_coordinator
        coordinateWritingItemAtURL:
            [NSURL fileURLWithPath:movedPath]
        options:NSFileCoordinatorWritingForDeleting
        error:&error
        byAccessor:^(NSURL *newURL) {
            g_flag = YES;
            check([[NSFileManager defaultManager]
                removeItemAtPath:[newURL path] error:nil]);
        }];
    check(g_flag);
    check(error == nil);
    check(![[NSFileManager defaultManager]
        fileExistsAtPath:movedPath]);
    check(_presenter->_changes == changes + 1);

    // Removing the presenter stops its callbacks.
    [NSFileCoordinator removeFilePresenter:_presenter];
    check([[NSFileCoordinator filePresenters] count] == 0);
    [_coordinator
        itemAtURL:[NSURL fileURLWithPath:_notePath]
        didMoveToURL:[NSURL fileURLWithPath:movedPath]];
    check(_presenter->_moves == 1);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateCoordinatorAppDelegate : NSObject {
    UIWindow *_window;
    GateCoordinatorViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateCoordinatorAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateCoordinatorViewController alloc] init];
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
                [GateCoordinatorAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
