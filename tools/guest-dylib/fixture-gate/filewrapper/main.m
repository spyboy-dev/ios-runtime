// App-gate fixture: NSFileWrapper edges. Regular file,
// directory and symbolic link kinds, uniquified child
// keys, key lookup and removal, synthesized and custom
// file attributes, serialized representation round-trip
// with garbage answering nil, deep copy, atomic write
// with name updating into the sandbox, read back,
// matchesContentsOfURL: drift, and a missing URL
// answering nil with NSCocoaErrorDomain 260. Labels plus
// swatch pixels (red ready, green run, blue edges).
// Fixed values.
#import "GuestUIKit.h"

@class UIApplication;
NSString *NSStringFromClass(Class aClass);

@interface NSURL : NSObject
+ (NSURL *)fileURLWithPath:(NSString *)path;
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

static NSData *gateData(NSString *text) {
    return [text dataUsingEncoding:4];
}

static NSString *gateText(NSData *data) {
    return [[NSString alloc] initWithData:data encoding:4];
}

@interface GateFileWrapperViewController : UIViewController {
    UIView *_swatch;
    UILabel *_stateLabel;
    NSFileWrapper *_dir;
}
- (void)runTapped:(UIButton *)sender;
- (void)edgesTapped:(UIButton *)sender;
@end

@implementation GateFileWrapperViewController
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
    [title setText:@"NSFileWrapper"];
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

    // Regular file kind, contents and synthesized
    // attributes; no children, no link destination.
    NSFileWrapper *file = [[NSFileWrapper alloc]
        initRegularFileWithContents:gateData(@"hello wrapper")];
    check(file != nil);
    check([file isKindOfClass:[NSFileWrapper class]]);
    check([file isKindOfClass:[NSObject class]]);
    check([file isRegularFile]);
    check(![file isDirectory]);
    check(![file isSymbolicLink]);
    check([gateText([file regularFileContents])
        isEqualToString:@"hello wrapper"]);
    check([file fileWrappers] == nil);
    check([file symbolicLinkDestination] == nil);
    NSDictionary *attrs = [file fileAttributes];
    check([[attrs objectForKey:@"NSFileType"]
        isEqualToString:@"NSFileTypeRegular"]);
    check([[attrs objectForKey:@"NSFileSize"]
        longLongValue] == 13);

    // Directory with uniquified child keys and a link.
    _dir = [[NSFileWrapper alloc] init];
    check([_dir isDirectory]);
    check([[_dir fileWrappers] count] == 0);
    NSString *key = [_dir
        addRegularFileWithContents:gateData(@"note")
        preferredFilename:@"note.txt"];
    check([key isEqualToString:@"note.txt"]);
    NSString *key2 = [_dir
        addRegularFileWithContents:gateData(@"second")
        preferredFilename:@"note.txt"];
    check([key2 isEqualToString:@"note 2.txt"]);
    NSString *linkKey = [_dir
        addSymbolicLinkWithDestination:@"/docs/note.txt"
        preferredFilename:@"link"];
    check([linkKey isEqualToString:@"link"]);
    check([[_dir fileWrappers] count] == 3);
    NSFileWrapper *link =
        [[_dir fileWrappers] objectForKey:@"link"];
    check([link isSymbolicLink]);
    check([[link symbolicLinkDestination]
        isEqualToString:@"/docs/note.txt"]);
    check([[[link symbolicLinkDestinationURL] absoluteString]
        isEqualToString:@"file:///docs/note.txt"]);
    check([[_dir keyForFileWrapper:link]
        isEqualToString:@"link"]);
    check([_dir keyForFileWrapper:file] == nil);
    NSFileWrapper *note =
        [[_dir fileWrappers] objectForKey:@"note.txt"];
    check([[note filename] isEqualToString:@"note.txt"]);
    check([gateText([note regularFileContents])
        isEqualToString:@"note"]);

    [_stateLabel setText:gateLabel(@"Wrapper Ready")];
}

- (void)runTapped:(UIButton *)sender {
    // Names and custom attributes, then the serialized
    // representation round-trips the whole tree.
    [_dir setPreferredFilename:@"bundle.pkg"];
    check([[_dir preferredFilename]
        isEqualToString:@"bundle.pkg"]);
    [_dir setFileAttributes:[NSDictionary
        dictionaryWithObject:@"kept" forKey:@"custom"]];
    NSData *serialized = [_dir serializedRepresentation];
    check(serialized != nil && [serialized length] > 0);
    NSFileWrapper *restored = [[NSFileWrapper alloc]
        initWithSerializedRepresentation:serialized];
    check(restored != nil);
    check([restored isDirectory]);
    check([[restored fileWrappers] count] == 3);
    check([[restored preferredFilename]
        isEqualToString:@"bundle.pkg"]);
    check([[[restored fileAttributes] objectForKey:@"custom"]
        isEqualToString:@"kept"]);
    NSFileWrapper *restoredNote =
        [[restored fileWrappers] objectForKey:@"note 2.txt"];
    check([gateText([restoredNote regularFileContents])
        isEqualToString:@"second"]);

    // Deep copy: removing from the copy keeps the
    // original whole.
    NSFileWrapper *copied = [_dir copy];
    check(copied != _dir);
    NSFileWrapper *copiedNote =
        [[copied fileWrappers] objectForKey:@"note.txt"];
    [copied removeFileWrapper:copiedNote];
    check([[copied fileWrappers] count] == 2);
    check([[_dir fileWrappers] count] == 3);

    [_swatch setBackgroundColor:[UIColor greenColor]];
    [_stateLabel setText:gateLabel(@"Run Done")];
}

- (void)edgesTapped:(UIButton *)sender {
    // Atomic write with name updating, read back, match.
    NSError *error = nil;
    NSURL *url = [NSURL fileURLWithPath:@"/docs/bundle.pkg"];
    check([_dir writeToURL:url
        options:NSFileWrapperWritingAtomic |
            NSFileWrapperWritingWithNameUpdating
        originalContentsURL:nil error:&error]);
    check(error == nil);
    check([[_dir filename] isEqualToString:@"bundle.pkg"]);
    check([_dir matchesContentsOfURL:url]);
    NSFileWrapper *reread = [[NSFileWrapper alloc]
        initWithURL:url options:0 error:&error];
    check(reread != nil);
    check(error == nil);
    check([reread isDirectory]);
    check([[reread fileWrappers] count] == 3);
    NSFileWrapper *rereadNote =
        [[reread fileWrappers] objectForKey:@"note.txt"];
    check([gateText([rereadNote regularFileContents])
        isEqualToString:@"note"]);
    check(![_dir needsToBeUpdatedFromPath:@"/docs/bundle.pkg"]);

    // Missing URL: nil plus NSCocoaErrorDomain 260.
    error = nil;
    NSFileWrapper *missing = [[NSFileWrapper alloc]
        initWithURL:[NSURL fileURLWithPath:@"/docs/absent.pkg"]
        options:0 error:&error];
    check(missing == nil);
    check(error != nil);
    check([[error domain] isEqualToString:@"NSCocoaErrorDomain"]);
    check([error code] == 260);
    check([[NSFileWrapper alloc]
        initWithPath:@"/docs/absent.pkg"] == nil);

    // Foreign serialized data answers nil; re-init
    // replaces the kind.
    check([[NSFileWrapper alloc]
        initWithSerializedRepresentation:
            gateData(@"not a wrapper")] == nil);
    NSFileWrapper *reused = [[NSFileWrapper alloc]
        initRegularFileWithContents:gateData(@"x")];
    reused = [reused init];
    check([reused isDirectory]);
    check([[reused fileWrappers] count] == 0);

    [_swatch setBackgroundColor:[UIColor blueColor]];
    [_stateLabel setText:gateLabel(@"Edges Done")];
}
@end

@interface GateFileWrapperAppDelegate : NSObject {
    UIWindow *_window;
    GateFileWrapperViewController *_root;
}
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions;
@end

@implementation GateFileWrapperAppDelegate
- (BOOL)application:(UIApplication *)application
    didFinishLaunchingWithOptions:(NSDictionary *)launchOptions {
    _window = [[UIWindow alloc]
        initWithFrame:[[UIScreen mainScreen] bounds]];
    _root = [[GateFileWrapperViewController alloc] init];
    [_window setRootViewController:_root];
    [_window makeKeyAndVisible];
    check([_window isKeyWindow]);
    return YES;
}
@end

int main(int argc, char **argv) {
    @autoreleasepool {
        UIApplicationMain(argc, argv, nil,
            NSStringFromClass([GateFileWrapperAppDelegate class]));
    }
    return g_failures == 0 ? 42 : 7;
}
